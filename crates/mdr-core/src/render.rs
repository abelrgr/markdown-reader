//! Markdown to safe HTML.
//!
//! Pipeline: comrak parses GitHub Flavored Markdown (tables, task lists,
//! footnotes, alerts, front matter, math, emoji shortcodes); the AST is
//! rewritten (math to MathML, `mermaid` blocks to diagram placeholders,
//! localized alert titles); comrak writes HTML with syntect highlighting; then
//! ammonia removes anything unsafe and rewrites image sources.

use crate::i18n::{Lang, T};
use crate::links::{WikiIndex, relative_href, split_target};
use crate::localurl;
use comrak::adapters::{
    CodefenceMeta, CodefenceRendererAdapter, SyntaxHighlightMeta, SyntaxHighlighterAdapter,
};
use comrak::nodes::{AlertType, AstNode, NodeHtmlBlock, NodeValue};
use comrak::options::Plugins;
use comrak::{Anchorizer, Arena, Options, format_html_with_plugins, parse_document};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// How to render a document.
#[derive(Clone, Debug)]
pub struct RenderOptions {
    /// Folder of the document, used to resolve relative images.
    pub base_dir: Option<PathBuf>,
    pub block_remote_images: bool,
    pub lang: Lang,
    /// URL prefix under which the app serves local files, without a trailing
    /// slash (for example `mdr://localhost/local`).
    pub local_url_prefix: String,
    /// Documents `[[wikilinks]]` can name. Without it they all show as missing.
    pub wiki: Option<Arc<WikiIndex>>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            base_dir: None,
            block_remote_images: false,
            lang: Lang::En,
            local_url_prefix: "mdr://localhost/local".into(),
            wiki: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TocEntry {
    pub level: u8,
    pub text: String,
    pub id: String,
    /// Words in the section, up to the next heading.
    pub words: usize,
}

/// What a note can be attached to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockKind {
    Heading,
    Paragraph,
    Item,
    Code,
    Math,
    Diagram,
    Table,
    Image,
}

impl BlockKind {
    fn key(self) -> &'static str {
        match self {
            Self::Heading => "heading",
            Self::Paragraph => "paragraph",
            Self::Item => "item",
            Self::Code => "code",
            Self::Math => "math",
            Self::Diagram => "diagram",
            Self::Table => "table",
            Self::Image => "image",
        }
    }
}

/// A block of the rendered document that notes can be attached to. Its element in the HTML
/// carries `data-sourcepos="<pos>"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub pos: String,
    pub kind: BlockKind,
    /// Fingerprint of the kind and text: equal fingerprints mean an unchanged block.
    pub hash: String,
    /// The block's text with runs of white space collapsed.
    pub text: String,
    /// Id of the heading the block is under (a heading's own id for a heading).
    pub section: Option<String>,
}

/// SHA-256 of a text, in hex.
pub fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Collapses runs of white space into one space and trims the ends.
pub fn normalize_space(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Debug, Default)]
pub struct Rendered {
    pub html: String,
    pub toc: Vec<TocEntry>,
    /// Front matter as display pairs, in source order.
    pub front_matter: Vec<(String, String)>,
    /// Front matter `title`, else the first level-1 heading.
    pub title: Option<String>,
    pub words: usize,
    pub has_mermaid: bool,
    pub has_math: bool,
    pub blocked_images: usize,
    /// Blocks notes can be attached to, in document order.
    pub blocks: Vec<Block>,
    /// SHA-256 of the Markdown source.
    pub sha: String,
}

impl Rendered {
    /// Reading time at 220 words per minute, at least one minute.
    pub fn reading_minutes(&self) -> usize {
        self.words.div_ceil(220).max(1)
    }
}

pub fn comrak_options() -> Options<'static> {
    let mut o = Options::default();
    let e = &mut o.extension;
    e.strikethrough = true;
    e.table = true;
    e.autolink = true;
    e.tasklist = true;
    e.superscript = false;
    e.footnotes = true;
    e.description_lists = true;
    e.front_matter_delimiter = Some("---".into());
    e.alerts = true;
    e.math_dollars = true;
    e.math_dollars_block = true;
    e.math_code = true;
    e.shortcodes = true;
    e.highlight = true;
    e.wikilinks_title_after_pipe = true;
    e.header_id_prefix = Some(String::new());
    o.render.r#unsafe = true; // raw HTML is kept here and sanitized by ammonia afterwards
    o.render.tasklist_classes = true;
    o.render.github_pre_lang = false;
    o.render.sourcepos = true; // block positions anchor notes
    o
}

pub fn render(markdown: &str, opts: &RenderOptions) -> Rendered {
    let arena = Arena::new();
    let options = comrak_options();
    let root = parse_document(&arena, markdown, &options);

    let mut out = Rendered {
        sha: sha256_hex(markdown),
        ..Default::default()
    };
    let mut words = 0usize;
    // Before the rewrites below, which turn math into HTML.
    let (mut blocks, heading_of) = collect_blocks(root);

    for node in root.descendants() {
        let mut data = node.data_mut();
        let sourcepos = data.sourcepos;
        match &mut data.value {
            NodeValue::FrontMatter(raw) => {
                out.front_matter = parse_front_matter(raw);
            }
            NodeValue::Text(t) => words += count_words(t),
            NodeValue::Code(c) => words += count_words(&c.literal),
            NodeValue::Math(m) => {
                out.has_math = true;
                words += 1;
                let html = latex_to_mathml(&m.literal, m.display_math);
                data.value = NodeValue::HtmlInline(html);
            }
            NodeValue::MathBlock(mb) => {
                out.has_math = true;
                let html = format!(
                    "<div class=\"math-block\" data-sourcepos=\"{}\">{}</div>\n",
                    sourcepos,
                    latex_to_mathml(&mb.literal, true)
                );
                data.value = NodeValue::HtmlBlock(NodeHtmlBlock::new(html));
            }
            NodeValue::CodeBlock(cb) => {
                let lang = cb
                    .info
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if lang == "math" {
                    out.has_math = true;
                    let html = format!(
                        "<div class=\"math-block\" data-sourcepos=\"{}\">{}</div>\n",
                        sourcepos,
                        latex_to_mathml(&cb.literal, true)
                    );
                    data.value = NodeValue::HtmlBlock(NodeHtmlBlock::new(html));
                } else if lang == "mermaid" {
                    out.has_mermaid = true;
                } else {
                    words += count_words(&cb.literal);
                }
            }
            NodeValue::WikiLink(link) => {
                link.url = wiki_href(&link.url, opts);
            }
            NodeValue::Alert(alert) if alert.title.is_none() => {
                alert.title = Some(alert_title(alert.alert_type, opts.lang).to_string());
            }
            _ => {}
        }
    }
    out.words = words;

    // Table of contents, with the same ids comrak writes.
    let mut anchorizer = Anchorizer::new();
    for node in root.descendants() {
        let level = match node.data().value {
            NodeValue::Heading(ref h) => h.level,
            _ => continue,
        };
        let text = node.collect_text();
        let id = anchorizer.anchorize(&text);
        if level == 1 && out.title.is_none() {
            out.title = Some(text.trim().to_string());
        }
        out.toc.push(TocEntry {
            level,
            text: text.trim().to_string(),
            id,
            words: 0,
        });
    }
    for (block, heading) in blocks.iter_mut().zip(&heading_of) {
        block.section = heading.and_then(|k| out.toc.get(k)).map(|e| e.id.clone());
        if let Some(e) = heading.and_then(|k| out.toc.get_mut(k)) {
            e.words += count_words(&block.text);
        }
    }
    out.blocks = blocks;
    if let Some((_, t)) = out
        .front_matter
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("title"))
    {
        out.title = Some(t.clone());
    }

    let highlighter = Highlighter { lang: opts.lang };
    let mermaid = MermaidRenderer { lang: opts.lang };
    let mut plugins = Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(&highlighter);
    plugins
        .render
        .codefence_renderers
        .insert("mermaid".into(), &mermaid);

    let mut raw = String::with_capacity(markdown.len() * 2);
    // Writing to a String cannot fail.
    let _ = format_html_with_plugins(root, &options, &mut raw, &plugins);

    // Links to notes that do not exist lose their address and say so.
    let raw = raw.replace(
        &format!("href=\"{MISSING}"),
        &format!(
            "class=\"wikilink-missing\" title=\"{}\" data-missing=\"",
            T::WikiMissing.get(opts.lang)
        ),
    );
    let blocked = Arc::new(AtomicUsize::new(0));
    out.html = sanitize(&raw, opts, blocked.clone());
    out.blocked_images = blocked.load(Ordering::Relaxed);
    out
}

/// Marks the address of a wikilink to a note that does not exist.
const MISSING: &str = "mdr-missing:";

/// The address a `[[wikilink]]` points to: the note's path relative to the document, and the
/// heading's id.
fn wiki_href(target: &str, opts: &RenderOptions) -> String {
    let (name, heading) = split_target(target);
    let anchor = heading
        .map(|h| format!("#{}", Anchorizer::new().anchorize(h)))
        .unwrap_or_default();
    if name.is_empty() {
        return anchor;
    }
    let dir = opts.base_dir.as_deref();
    match (opts.wiki.as_ref().and_then(|w| w.resolve(name, dir)), dir) {
        (Some(path), Some(dir)) => format!("{}{anchor}", relative_href(dir, path)),
        _ => format!("{MISSING}{name}"),
    }
}

/// A short part of a document for a link preview: the section under the heading `anchor`, or else
/// the start of the document.
pub fn excerpt(markdown: &str, anchor: Option<&str>) -> String {
    const MAX_CHARS: usize = 900;
    const MAX_LINES: usize = 40;
    let r = render(markdown, &RenderOptions::default());
    let line = |pos: &str, end: bool| -> usize {
        let part = if end {
            pos.split('-').nth(1)
        } else {
            pos.split('-').next()
        };
        part.and_then(|p| p.split(':').next())
            .and_then(|l| l.parse().ok())
            .unwrap_or(1)
    };
    let headings: Vec<&Block> = r
        .blocks
        .iter()
        .filter(|b| b.kind == BlockKind::Heading)
        .collect();
    let lines: Vec<&str> = markdown.lines().collect();
    let (start, mut end) = match anchor.and_then(|a| r.toc.iter().position(|e| e.id == a)) {
        Some(k) if k < headings.len() => {
            let level = r.toc[k].level;
            let next = r.toc[k + 1..]
                .iter()
                .position(|e| e.level <= level)
                .and_then(|d| headings.get(k + 1 + d));
            let end = next.map(|b| line(&b.pos, false) - 1).unwrap_or(lines.len());
            (line(&headings[k].pos, false), end)
        }
        _ => {
            let mut chars = 0;
            let mut end = lines.len();
            for b in &r.blocks {
                chars += b.text.len();
                if chars > MAX_CHARS {
                    end = line(&b.pos, true);
                    break;
                }
            }
            (
                r.blocks.first().map(|b| line(&b.pos, false)).unwrap_or(1),
                end,
            )
        }
    };
    end = end.min(start + MAX_LINES - 1).min(lines.len());
    if start == 0 || start > end {
        return String::new();
    }
    lines[start - 1..end].join("\n")
}

/// The blocks notes can be attached to, and for each the index (in the table of contents) of the
/// heading it is under.
fn collect_blocks<'a>(root: &'a AstNode<'a>) -> (Vec<Block>, Vec<Option<usize>>) {
    let mut blocks = Vec::new();
    let mut heading_of = Vec::new();
    let mut headings = 0usize;
    for node in root.descendants() {
        let parent_is_item = node
            .parent()
            .is_some_and(|p| matches!(p.data().value, NodeValue::Item(_) | NodeValue::TaskItem(_)));
        let data = node.data();
        let (kind, text) = match &data.value {
            NodeValue::Heading(_) => {
                headings += 1;
                (BlockKind::Heading, node.collect_text())
            }
            NodeValue::Paragraph if parent_is_item => continue,
            NodeValue::Paragraph => {
                let only_image = node.children().all(|c| match &c.data().value {
                    NodeValue::Image(_) => true,
                    NodeValue::Text(t) => t.trim().is_empty(),
                    NodeValue::SoftBreak | NodeValue::LineBreak => true,
                    _ => false,
                }) && node
                    .children()
                    .any(|c| matches!(c.data().value, NodeValue::Image(_)));
                if only_image {
                    let mut t = node.collect_text();
                    for c in node.children() {
                        if let NodeValue::Image(link) = &c.data().value {
                            t.push(' ');
                            t.push_str(&link.url);
                        }
                    }
                    (BlockKind::Image, t)
                } else {
                    (BlockKind::Paragraph, node.collect_text())
                }
            }
            NodeValue::Item(_) | NodeValue::TaskItem(_) => {
                // The item's own text, without nested lists.
                let mut t = String::new();
                for c in node.children() {
                    if matches!(c.data().value, NodeValue::Paragraph) {
                        t.push_str(&c.collect_text());
                        t.push(' ');
                    }
                }
                (BlockKind::Item, t)
            }
            NodeValue::CodeBlock(cb) => {
                let lang = cb.info.split_whitespace().next().unwrap_or("");
                let kind = match lang.to_ascii_lowercase().as_str() {
                    "math" => BlockKind::Math,
                    "mermaid" => BlockKind::Diagram,
                    _ => BlockKind::Code,
                };
                (kind, cb.literal.clone())
            }
            NodeValue::MathBlock(mb) => (BlockKind::Math, mb.literal.clone()),
            NodeValue::Table(_) => {
                // Cell by cell, or the cells' words run together.
                let cells: Vec<String> = node
                    .descendants()
                    .filter(|c| matches!(c.data().value, NodeValue::TableCell))
                    .map(|c| c.collect_text())
                    .collect();
                (BlockKind::Table, cells.join(" "))
            }
            _ => continue,
        };
        if data.sourcepos.start.line == 0 {
            continue;
        }
        let text = normalize_space(&text);
        let hash = sha256_hex(&format!("{}\n{text}", kind.key()))[..16].to_string();
        blocks.push(Block {
            pos: data.sourcepos.to_string(),
            kind,
            hash,
            text,
            section: None,
        });
        heading_of.push(headings.checked_sub(1));
    }
    (blocks, heading_of)
}

fn alert_title(t: AlertType, lang: Lang) -> &'static str {
    match t {
        AlertType::Note => T::AlertNote,
        AlertType::Tip => T::AlertTip,
        AlertType::Important => T::AlertImportant,
        AlertType::Warning => T::AlertWarning,
        AlertType::Caution => T::AlertCaution,
        _ => T::AlertNote,
    }
    .get(lang)
}

fn count_words(s: &str) -> usize {
    s.split_whitespace()
        .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
        .count()
}

/// LaTeX to MathML. Invalid input is shown as code instead of failing the document.
pub fn latex_to_mathml(latex: &str, display: bool) -> String {
    use pulldown_latex::config::DisplayMode;
    use pulldown_latex::{Parser, RenderConfig, Storage, push_mathml};
    let storage = Storage::new();
    let parser = Parser::new(latex.trim(), &storage);
    let config = RenderConfig {
        display_mode: if display {
            DisplayMode::Block
        } else {
            DisplayMode::Inline
        },
        error_color: (178, 38, 30),
        ..Default::default()
    };
    let mut out = String::new();
    match push_mathml(&mut out, parser, config) {
        Ok(()) => mark_accents(&out),
        Err(_) => format!(
            "<code class=\"math-error\">{}</code>",
            crate::escape_html(latex)
        ),
    }
}

/// pulldown-latex writes `\bar{x}`, `\hat{x}` and the like as a plain `<mi>` over the base, which the
/// webview draws as a full-size letter floating above it. Turning that script into an accent operator
/// lets the math font place it.
fn mark_accents(mathml: &str) -> String {
    const ACCENTS: &[char] = &['‾', '´', '˘', 'ˇ', '˙', '¨', '`', '^', '~', '→', '˚'];
    let accent_at = |rest: &str| -> Option<(char, usize)> {
        let inner = rest.strip_prefix("<mi>")?;
        let ch = inner.chars().next()?;
        let after = &inner[ch.len_utf8()..];
        (ACCENTS.contains(&ch) && after.starts_with("</mi></mover>"))
            .then(|| (ch, "<mi>".len() + ch.len_utf8() + "</mi>".len()))
    };
    let mut out = String::with_capacity(mathml.len() + 64);
    // Where to add attributes to each open <mover>. Inner ones have closed by the time an accent
    // ends its parent, so inserting at the top never moves another entry.
    let mut open: Vec<usize> = Vec::new();
    let mut rest = mathml;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if let Some(tail) = rest.strip_prefix("<mover") {
            out.push_str("<mover");
            open.push(out.len());
            rest = tail;
        } else if let Some(tail) = rest.strip_prefix("</mover>") {
            open.pop();
            out.push_str("</mover>");
            rest = tail;
        } else if let Some((ch, len)) = accent_at(rest) {
            if let Some(&at) = open.last() {
                out.insert_str(at, " accent=\"true\"");
            }
            // Bars stretch over their base (`\overline{AB}`); the others keep their natural width.
            // ASCII `^` and `~` and the full arrow are drawn as large symbols set apart from the
            // base, so they become the accent forms the math font places tightly.
            let glyph = match ch {
                '^' => 'ˆ',
                '~' => '˜',
                '→' => '\u{20D7}',
                other => other,
            };
            if ch == '‾' {
                out.push_str("<mo>‾</mo>");
            } else {
                out.push_str("<mo stretchy=\"false\">");
                out.push(glyph);
                out.push_str("</mo>");
            }
            rest = &rest[len..];
        } else {
            out.push('<');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

fn parse_front_matter(raw: &str) -> Vec<(String, String)> {
    use yaml_rust2::{Yaml, YamlLoader};
    let body: String = raw
        .lines()
        .filter(|l| l.trim_end() != "---")
        .collect::<Vec<_>>()
        .join("\n");
    let Ok(docs) = YamlLoader::load_from_str(&body) else {
        return Vec::new();
    };
    let Some(Yaml::Hash(map)) = docs.into_iter().next() else {
        return Vec::new();
    };
    fn show(v: &Yaml) -> String {
        match v {
            Yaml::String(s) | Yaml::Real(s) => s.clone(),
            Yaml::Integer(i) => i.to_string(),
            Yaml::Boolean(b) => b.to_string(),
            Yaml::Array(a) => a.iter().map(show).collect::<Vec<_>>().join(", "),
            Yaml::Hash(h) => h
                .iter()
                .map(|(k, v)| format!("{}: {}", show(k), show(v)))
                .collect::<Vec<_>>()
                .join("; "),
            _ => String::new(),
        }
    }
    map.iter()
        .map(|(k, v)| (show(k), show(v)))
        .filter(|(k, v)| !k.is_empty() && !v.is_empty())
        .collect()
}

struct Highlighter {
    lang: Lang,
}

impl SyntaxHighlighterAdapter for Highlighter {
    fn write_highlighted(
        &self,
        out: &mut dyn fmt::Write,
        meta: &SyntaxHighlightMeta<'_>,
    ) -> fmt::Result {
        out.write_str(&crate::highlight::highlight(meta.code, meta.lang))
    }

    fn write_pre_tag(
        &self,
        out: &mut dyn fmt::Write,
        meta: &SyntaxHighlightMeta<'_>,
        attributes: BTreeMap<&str, Cow<'_, str>>,
    ) -> fmt::Result {
        let lang = crate::escape_html(meta.lang);
        let pos = attributes
            .get("data-sourcepos")
            .map(|p| format!(" data-sourcepos=\"{}\"", crate::escape_html(p)))
            .unwrap_or_default();
        write!(
            out,
            "<pre class=\"code\" data-lang=\"{lang}\"{pos}><button type=\"button\" class=\"copy-code\" data-copied=\"{}\">{}</button>",
            T::Copied.get(self.lang),
            T::Copy.get(self.lang)
        )
    }

    fn write_code_tag(
        &self,
        out: &mut dyn fmt::Write,
        meta: &SyntaxHighlightMeta<'_>,
        _attributes: BTreeMap<&str, Cow<'_, str>>,
    ) -> fmt::Result {
        if meta.lang.is_empty() {
            out.write_str("<code>")
        } else {
            write!(
                out,
                "<code class=\"language-{}\">",
                crate::escape_html(meta.lang)
            )
        }
    }
}

struct MermaidRenderer {
    lang: Lang,
}

impl CodefenceRendererAdapter for MermaidRenderer {
    fn write(&self, out: &mut dyn fmt::Write, cf: &CodefenceMeta<'_>) -> fmt::Result {
        let src = crate::escape_html(cf.code);
        let pos = cf
            .sourcepos
            .map(|p| format!(" data-sourcepos=\"{p}\""))
            .unwrap_or_default();
        writeln!(
            out,
            "<figure class=\"diagram\" data-error=\"{err}\"{pos}><pre class=\"mermaid\">{src}</pre>\
             <figcaption>{label} · <details class=\"diagram-source\"><summary>{view}</summary><pre class=\"code\"><code>{src}</code></pre></details></figcaption></figure>",
            err = T::DiagramError.get(self.lang),
            label = T::MermaidDiagram.get(self.lang),
            view = T::ViewSource.get(self.lang),
        )
    }
}

const MATHML_TAGS: &[&str] = &[
    "math",
    "mi",
    "mn",
    "mo",
    "ms",
    "mtext",
    "mrow",
    "msup",
    "msub",
    "msubsup",
    "mfrac",
    "msqrt",
    "mroot",
    "mover",
    "munder",
    "munderover",
    "mtable",
    "mtr",
    "mtd",
    "mspace",
    "mstyle",
    "mpadded",
    "mphantom",
    "semantics",
    "annotation",
    "menclose",
    "merror",
    "mmultiscripts",
    "mprescripts",
    "none",
];

const MATHML_ATTRS: &[&str] = &[
    "display",
    "mathvariant",
    "stretchy",
    "fence",
    "separator",
    "lspace",
    "rspace",
    "accent",
    "accentunder",
    "columnalign",
    "rowspacing",
    "columnspacing",
    "columnlines",
    "rowlines",
    "frame",
    "linethickness",
    "displaystyle",
    "scriptlevel",
    "width",
    "height",
    "depth",
    "voffset",
    "encoding",
    "movablelimits",
    "largeop",
    "symmetric",
    "minsize",
    "maxsize",
    "notation",
    "mathcolor",
    "mathbackground",
    "mathsize",
    "form",
    "xmlns",
    "style",
];

/// A neutral picture shown in place of a blocked remote image.
const BLOCKED_IMAGE: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='48' height='48' viewBox='0 0 24 24' fill='none' stroke='%237A766F' stroke-width='1.5'%3E%3Crect x='3' y='3' width='18' height='18' rx='2'/%3E%3Cpath d='M3 3l18 18'/%3E%3C/svg%3E";

fn sanitize(html: &str, opts: &RenderOptions, blocked: Arc<AtomicUsize>) -> String {
    let mut b = ammonia::Builder::default();
    b.add_tags([
        "input",
        "section",
        "mark",
        "figure",
        "figcaption",
        "button",
        "details",
        "summary",
        "picture",
        "source",
        "video",
        "audio",
    ])
    .add_tags(MATHML_TAGS)
    .add_generic_attributes([
        "id",
        "class",
        "title",
        "lang",
        "dir",
        "align",
        "aria-hidden",
        "aria-label",
    ])
    .add_generic_attribute_prefixes(["data-"])
    .add_tag_attributes("input", ["type", "checked", "disabled"])
    .add_tag_attributes("img", ["src", "alt", "width", "height", "loading"])
    .add_tag_attributes("source", ["src", "srcset", "type", "media"])
    .add_tag_attributes("video", ["src", "controls", "width", "height", "poster"])
    .add_tag_attributes("audio", ["src", "controls"])
    .add_tag_attributes("button", ["type"])
    .add_tag_attributes("ol", ["start", "type", "reversed"])
    .add_tag_attributes("td", ["colspan", "rowspan", "style"])
    .add_tag_attributes("th", ["colspan", "rowspan", "style", "scope"])
    .add_tag_attributes("details", ["open"])
    .add_url_schemes(["mdr", "data"])
    .url_relative(ammonia::UrlRelative::PassThrough)
    .link_rel(Some("noopener noreferrer"));
    for t in MATHML_TAGS {
        b.add_tag_attributes(t, MATHML_ATTRS);
    }
    // The reader does not keep inline styles except text alignment in tables and math.
    b.rm_tag_attributes("td", ["style"])
        .rm_tag_attributes("th", ["style"]);

    let base_dir = opts.base_dir.clone();
    let prefix = opts.local_url_prefix.clone();
    let block_remote = opts.block_remote_images;
    let allowed_style = regex::Regex::new(r"^[\s;a-z0-9:.%#()\-,]*$").expect("valid regex");
    b.attribute_filter(move |element, attribute, value| {
        match (element, attribute) {
            ("img" | "source" | "video" | "audio", "src") | ("video", "poster") => Some(
                rewrite_media_src(value, base_dir.as_deref(), &prefix, block_remote, &blocked),
            ),
            ("source", "srcset") => None,
            (_, "style") => {
                // Only MathML keeps a style, and only harmless declarations.
                if MATHML_TAGS.contains(&element)
                    && allowed_style.is_match(value)
                    && !value.contains("url")
                {
                    Some(value.into())
                } else {
                    None
                }
            }
            (_, "href") if value.trim_start().to_ascii_lowercase().starts_with("data:") => None,
            _ => Some(value.into()),
        }
    });
    b.clean(html).to_string()
}

fn rewrite_media_src<'a>(
    value: &'a str,
    base_dir: Option<&Path>,
    prefix: &str,
    block_remote: bool,
    blocked: &AtomicUsize,
) -> Cow<'a, str> {
    let v = value.trim();
    let lower = v.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//") {
        if block_remote {
            blocked.fetch_add(1, Ordering::Relaxed);
            return Cow::Borrowed(BLOCKED_IMAGE);
        }
        return Cow::Borrowed(value);
    }
    if lower.starts_with("data:image/") {
        return Cow::Borrowed(value);
    }
    if lower.starts_with("data:") || (localurl::has_scheme(v) && !lower.starts_with("file:")) {
        return Cow::Borrowed("");
    }
    let resolved = match base_dir {
        Some(base) => localurl::resolve_relative(base, v),
        None => {
            let p = PathBuf::from(localurl::decode_component(v));
            p.is_absolute().then_some(p)
        }
    };
    match resolved {
        Some(path) => {
            let fragment = v.find('#').map(|i| &v[i..]).unwrap_or("");
            Cow::Owned(format!(
                "{prefix}{}{fragment}",
                localurl::encode_path(&path)
            ))
        }
        None => Cow::Borrowed(""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_become_accent_operators() {
        let m = latex_to_mathml(r"\bar{x} + \hat{\vec{v}}", false);
        assert!(
            m.contains(r#"<mover accent="true"><mrow><mi>x</mi></mrow><mo>‾</mo></mover>"#),
            "{m}"
        );
        assert!(m.contains("<mo stretchy=\"false\">\u{20D7}</mo>"), "{m}");
        assert!(m.contains(r#"<mo stretchy="false">ˆ</mo>"#), "{m}");
        assert_eq!(m.matches(r#"accent="true""#).count(), 3, "{m}");
        assert!(!m.contains("<mi>‾</mi>"), "{m}");
    }

    fn r(md: &str) -> Rendered {
        render(
            md,
            &RenderOptions {
                base_dir: Some("/docs".into()),
                ..Default::default()
            },
        )
    }

    #[test]
    fn blocks_carry_positions_into_the_html() {
        let md = "# Café\n\nA paragraph.\n\n- one\n- two\n\n$$\nE = mc^2\n$$\n\n```rust\nfn a() {}\n```\n\n```mermaid\ngraph TD; A-->B\n```\n\n![roast](img/r.svg)\n\n| a |\n|---|\n| 1 |\n\n## Other\n\nThe end.\n";
        let out = r(md);
        let kinds: Vec<BlockKind> = out.blocks.iter().map(|b| b.kind).collect();
        use BlockKind::*;
        assert_eq!(
            kinds,
            vec![
                Heading, Paragraph, Item, Item, Math, Code, Diagram, Image, Table, Heading,
                Paragraph
            ]
        );
        for b in &out.blocks {
            let attr = format!("data-sourcepos=\"{}\"", b.pos);
            assert!(
                out.html.contains(&attr),
                "{} missing in {}",
                b.pos,
                out.html
            );
        }
        assert_eq!(out.blocks[1].text, "A paragraph.");
        assert_eq!(out.blocks[4].text, "E = mc^2");
        assert_eq!(out.blocks[1].section.as_deref(), Some("café"));
        assert_eq!(out.blocks[10].section.as_deref(), Some("other"));
        assert_eq!(out.sha, sha256_hex(md));
    }

    #[test]
    fn block_fingerprints_follow_content_not_position() {
        let a = r("Intro.\n\nThe roast takes ten minutes.\n");
        let b = r("A new line.\n\nIntro.\n\nThe roast   takes\nten minutes.\n");
        assert_eq!(
            a.blocks[1].hash, b.blocks[2].hash,
            "same text, moved and rewrapped"
        );
        assert_ne!(a.blocks[0].pos, b.blocks[1].pos);
        assert_ne!(a.sha, b.sha);
        let c = r("Intro.\n\nThe roast takes eleven minutes.\n");
        assert_ne!(a.blocks[1].hash, c.blocks[1].hash);
    }

    #[test]
    fn renders_gfm_and_builds_toc() {
        let out = r(
            "# Résumé\n\nHello world.\n\n## Section two\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n- [x] done\n- [ ] pending\n",
        );
        assert!(out.html.contains("<h1 id=\"résumé\""), "{}", out.html);
        assert!(out.html.contains("<table"));
        assert!(out.html.contains("type=\"checkbox\""));
        assert_eq!(out.toc.len(), 2);
        assert_eq!(
            out.toc[1],
            TocEntry {
                level: 2,
                text: "Section two".into(),
                id: "section-two".into(),
                words: 8,
            }
        );
        assert_eq!(out.title.as_deref(), Some("Résumé"));
    }

    #[test]
    fn resolves_wikilinks() {
        let d = tempfile::tempdir().unwrap();
        let other = d.path().join("sub/brewing-methods.md");
        let opts = RenderOptions {
            base_dir: Some(d.path().to_path_buf()),
            wiki: Some(Arc::new(WikiIndex::new(std::slice::from_ref(&other)))),
            ..Default::default()
        };
        let out = render(
            "See [[Brewing Methods#Pour over|pour-over]] and [[Decaf]].\n",
            &opts,
        );
        assert!(
            out.html
                .contains("href=\"sub/brewing-methods.md#pour-over\" data-wikilink=\"true\""),
            "{}",
            out.html
        );
        assert!(out.html.contains("data-missing=\"Decaf\""), "{}", out.html);
        assert!(out.html.contains("class=\"wikilink-missing\""));
    }

    #[test]
    fn excerpts_a_section_or_the_start() {
        let md = "# Title\n\nIntro.\n\n## One\n\nFirst.\n\n### Deeper\n\nStill one.\n\n## Two\n\nSecond.\n";
        assert_eq!(
            excerpt(md, Some("one")),
            "## One\n\nFirst.\n\n### Deeper\n\nStill one.\n"
        );
        assert_eq!(excerpt(md, Some("two")), "## Two\n\nSecond.");
        assert!(excerpt(md, None).starts_with("# Title"));
    }

    #[test]
    fn duplicate_headings_get_unique_ids_matching_html() {
        let out = r("## A\n\n## A\n");
        assert_eq!(out.toc[0].id, "a");
        assert_eq!(out.toc[1].id, "a-1");
        assert!(out.html.contains("id=\"a-1\""));
    }

    #[test]
    fn strips_scripts_and_event_handlers() {
        let out = r(
            "<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\n[x](javascript:alert(1))\n\n<a href=\"data:text/html,hi\">d</a>",
        );
        assert!(!out.html.contains("<script"), "{}", out.html);
        assert!(!out.html.contains("onerror"));
        assert!(!out.html.contains("javascript:"));
        assert!(!out.html.contains("data:text/html"));
    }

    #[test]
    fn rewrites_local_images_and_blocks_remote_on_request() {
        let out = r("![a](img/foto%20uno.png) ![b](https://example.com/b.png)");
        assert!(
            out.html
                .contains("src=\"mdr://localhost/local/docs/img/foto%20uno.png\""),
            "{}",
            out.html
        );
        assert!(out.html.contains("https://example.com/b.png"));
        let blocked = render(
            "![b](https://example.com/b.png)",
            &RenderOptions {
                block_remote_images: true,
                ..Default::default()
            },
        );
        assert_eq!(blocked.blocked_images, 1);
        assert!(!blocked.html.contains("example.com"));
    }

    #[test]
    fn renders_math_as_mathml() {
        let out = r("Inline $a^2$ and\n\n$$\\frac{1}{2}$$\n\n```math\nx = y\n```\n");
        assert!(out.has_math);
        assert!(out.html.contains("<math"), "{}", out.html);
        assert!(out.html.contains("<mfrac>"));
        assert!(out.html.contains("math-block"));
    }

    #[test]
    fn multi_line_dollar_blocks_are_math_not_headings() {
        let out = r("$$\nA\n=\nB\n$$\n");
        assert!(out.toc.is_empty(), "{:?}", out.toc);
        assert!(out.html.contains("math-block"), "{}", out.html);
    }

    #[test]
    fn mermaid_blocks_become_diagrams_with_escaped_source() {
        let out = r("```mermaid\ngraph TD\nA-->B<script>\n```\n");
        assert!(out.has_mermaid);
        assert!(
            out.html
                .contains("<pre class=\"mermaid\">graph TD\nA--&gt;B&lt;script&gt;"),
            "{}",
            out.html
        );
        assert!(!out.html.contains("<script"));
    }

    #[test]
    fn highlights_code_with_copy_button() {
        let out = r("```rust\nfn main() {}\n```\n");
        assert!(out.html.contains("data-lang=\"rust\""), "{}", out.html);
        assert!(out.html.contains("class=\"copy-code\""));
        assert!(out.html.contains("hl-"));
    }

    #[test]
    fn localizes_alerts_and_reads_front_matter() {
        let md = "---\ntitle: Notes\ntags: [café, science]\n---\n\n> [!WARNING]\n> Careful\n";
        let out = render(
            md,
            &RenderOptions {
                lang: Lang::Es,
                ..Default::default()
            },
        );
        assert!(out.html.contains("markdown-alert-warning"));
        assert!(out.html.contains(">Advertencia<"), "{}", out.html);
        assert_eq!(out.title.as_deref(), Some("Notes"));
        assert_eq!(out.front_matter[1], ("tags".into(), "café, science".into()));
    }

    #[test]
    fn counts_words_and_reading_time() {
        let out = r(&"word ".repeat(450));
        assert_eq!(out.words, 450);
        assert_eq!(out.reading_minutes(), 3);
        assert_eq!(r("").reading_minutes(), 1);
    }
}
