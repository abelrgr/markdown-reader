//! Links between documents: `[[wikilinks]]`, which name a note by its file name, and the index
//! of which documents link to which (for backlinks).
//!
//! `[[Brewing Methods]]` names `brewing-methods.md`: names compare without case, and spaces,
//! hyphens and underscores count as the same. `[[Note#Heading]]` points at a heading and
//! `[[Note|label]]` shows `label`.

use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// The key a note name and a file name share.
pub fn key(name: &str) -> String {
    let name = name.trim();
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let lower = name.to_lowercase();
    let stem = [".markdown", ".mdown", ".mkd", ".md"]
        .iter()
        .find_map(|ext| lower.strip_suffix(ext))
        .unwrap_or(&lower);
    stem.split(|c: char| c.is_whitespace() || c == '-' || c == '_')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Markdown files by [`key`].
#[derive(Clone, Debug, Default)]
pub struct WikiIndex {
    by_key: HashMap<String, Vec<PathBuf>>,
}

impl WikiIndex {
    pub fn new(files: &[PathBuf]) -> Self {
        let mut by_key: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for f in files {
            if let Some(stem) = f.file_name().and_then(|n| n.to_str()) {
                by_key.entry(key(stem)).or_default().push(f.clone());
            }
        }
        Self { by_key }
    }

    /// The Markdown files of a folder, without going into subfolders.
    pub fn of_dir(dir: &Path) -> Self {
        let files: Vec<PathBuf> = std::fs::read_dir(dir)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_file() && crate::document::is_markdown(p))
                    .collect()
            })
            .unwrap_or_default();
        Self::new(&files)
    }

    /// The file a note name points to; with several, the one nearest to `from_dir`.
    pub fn resolve(&self, name: &str, from_dir: Option<&Path>) -> Option<&Path> {
        let list = self.by_key.get(&key(name))?;
        let near = from_dir.and_then(|d| {
            list.iter()
                .filter(|p| p.starts_with(d))
                .min_by_key(|p| p.components().count())
        });
        near.or_else(|| list.iter().min_by_key(|p| p.components().count()))
            .map(PathBuf::as_path)
    }
}

/// Splits a wikilink's inside into the note name and the heading (`Note#Heading`).
pub fn split_target(target: &str) -> (&str, Option<&str>) {
    match target.split_once('#') {
        Some((n, h)) => (n.trim(), Some(h.trim()).filter(|h| !h.is_empty())),
        None => (target.trim(), None),
    }
}

/// `to` written relative to the folder `from_dir`, with `/` separators, percent-encoded.
pub fn relative_href(from_dir: &Path, to: &Path) -> String {
    let from: Vec<_> = from_dir.components().collect();
    let to_c: Vec<_> = to.components().collect();
    let common = from.iter().zip(&to_c).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".into(); from.len() - common];
    parts.extend(
        to_c[common..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    parts
        .iter()
        .map(|p| {
            percent_encoding::utf8_percent_encode(p, crate::localurl::PATH_SEGMENT).to_string()
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// One link found in a document's source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkRef {
    /// The document it points to, if it exists.
    pub target: Option<PathBuf>,
    /// The name as written (for links to missing notes).
    pub name: String,
    /// The line it is on, trimmed and shortened.
    pub context: String,
}

static WIKI: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"!?\[\[([^\[\]|]+)(?:\|[^\[\]]*)?\]\]").expect("valid"));
static CODE_SPAN: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"`[^`]*`").expect("valid"));
static MD_LINK: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r#"\]\(\s*<?([^()\s<>]+?\.(?:md|markdown|mdown|mkd))(?:#[^)\s]*)?>?(?:\s+"[^"]*")?\s*\)"#,
    )
    .expect("valid")
});

/// The links to other documents in a Markdown source, skipping fenced code.
pub fn scan(text: &str, doc: &Path, index: &WikiIndex) -> Vec<LinkRef> {
    let dir = doc.parent();
    let mut out = Vec::new();
    let mut fence: Option<&str> = None;
    for line in text.lines() {
        let t = line.trim_start();
        if let Some(f) = fence {
            if t.starts_with(f) {
                fence = None;
            }
            continue;
        }
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = Some(&t[..3]);
            continue;
        }
        if !line.contains("[[") && !line.contains("](") {
            continue;
        }
        let context = shorten(plain(line.trim()).trim());
        // Links written inside `code` are examples, not links.
        let line = &*CODE_SPAN.replace_all(line, "");
        for c in WIKI.captures_iter(line) {
            let (name, _) = split_target(&c[1]);
            if name.is_empty() {
                continue;
            }
            out.push(LinkRef {
                target: index.resolve(name, dir).map(Path::to_path_buf),
                name: name.to_string(),
                context: context.clone(),
            });
        }
        for c in MD_LINK.captures_iter(line) {
            let href = &c[1];
            if href.contains("://") {
                continue;
            }
            let Some(base) = dir else { continue };
            let Some(p) = crate::localurl::resolve_relative(base, href) else {
                continue;
            };
            out.push(LinkRef {
                name: crate::document::file_name(&p),
                target: p.is_file().then_some(p),
                context: context.clone(),
            });
        }
    }
    out
}

static WIKI_TEXT: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"!?\[\[([^\[\]|#]*)(?:#([^\[\]|]*))?(?:\|([^\[\]]*))?\]\]").expect("valid")
});
static LINK_TEXT: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"!?\[([^\]]*)\]\([^)]*\)").expect("valid"));
static MARKER: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"^(?:[-*+]|\d+[.)])\s+(?:\[[ xX]\]\s+)?|^#{1,6}\s+|^>\s*").expect("valid")
});

/// A source line as plain text: links as their labels, without list or heading markers.
pub fn plain(line: &str) -> String {
    let s = WIKI_TEXT.replace_all(line, |c: &regex::Captures| {
        let pick = |i| {
            c.get(i)
                .map(|m| m.as_str().trim())
                .filter(|t| !t.is_empty())
        };
        pick(3).or(pick(2)).or(pick(1)).unwrap_or("").to_string()
    });
    let s = LINK_TEXT.replace_all(&s, "$1");
    let s = MARKER.replace(&s, "");
    s.replace("**", "").replace('`', "")
}

fn shorten(s: &str) -> String {
    const MAX: usize = 140;
    if s.chars().count() <= MAX {
        return s.to_string();
    }
    let mut out: String = s.chars().take(MAX).collect();
    out.push('…');
    out
}

/// Which documents of a folder link to which.
#[derive(Clone, Debug, Default)]
pub struct LinkIndex {
    pub index: std::sync::Arc<WikiIndex>,
    /// Outgoing links of each document.
    pub outgoing: BTreeMap<PathBuf, Vec<LinkRef>>,
    /// Front matter `tags` and titles of each document.
    pub tags: BTreeMap<PathBuf, Vec<String>>,
    pub titles: BTreeMap<PathBuf, String>,
}

impl LinkIndex {
    pub fn build(files: &[PathBuf]) -> Self {
        let index = WikiIndex::new(files);
        type Scanned = (PathBuf, Vec<LinkRef>, Vec<String>, Option<String>);
        let scanned: Vec<Scanned> = files
            .par_iter()
            .filter_map(|f| {
                let doc = crate::document::load(f).ok()?;
                let links = scan(&doc.text, f, &index);
                Some((
                    f.clone(),
                    links,
                    front_tags(&doc.text),
                    crate::render::doc_title(&doc.text),
                ))
            })
            .collect();
        let mut out = Self {
            index: std::sync::Arc::new(index),
            ..Default::default()
        };
        for (f, links, tags, title) in scanned {
            if !links.is_empty() {
                out.outgoing.insert(f.clone(), links);
            }
            if !tags.is_empty() {
                out.tags.insert(f.clone(), tags);
            }
            if let Some(t) = title {
                out.titles.insert(f, t);
            }
        }
        out
    }

    /// Documents that link to `doc`, each with the lines that do.
    pub fn backlinks(&self, doc: &Path) -> Vec<(PathBuf, Vec<String>)> {
        self.outgoing
            .iter()
            .filter(|(from, _)| from.as_path() != doc)
            .filter_map(|(from, links)| {
                let lines: Vec<String> = links
                    .iter()
                    .filter(|l| l.target.as_deref() == Some(doc))
                    .map(|l| l.context.clone())
                    .collect();
                (!lines.is_empty()).then(|| (from.clone(), dedup(lines)))
            })
            .collect()
    }
}

/// The `tags` of a document's front matter: `tags: [a, b]`, `tags: a, b` or a `- a` list.
pub fn front_tags(text: &str) -> Vec<String> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return Vec::new();
    }
    let clean = |s: &str| s.trim().trim_matches(['"', '\'', '#']).trim().to_string();
    let mut tags = Vec::new();
    let mut in_list = false;
    for l in lines {
        if l.trim_end() == "---" {
            break;
        }
        if in_list {
            match l.trim_start().strip_prefix("- ") {
                Some(t) => {
                    tags.push(clean(t));
                    continue;
                }
                None => in_list = false,
            }
        }
        if let Some(rest) = l.strip_prefix("tags:") {
            let rest = rest.trim();
            if rest.is_empty() {
                in_list = true;
            } else {
                tags.extend(rest.trim_matches(['[', ']']).split(',').map(clean));
            }
        }
    }
    tags.retain(|t| !t.is_empty());
    tags
}

fn dedup(mut v: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    v.retain(|s| seen.insert(s.clone()));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_file_names_loosely() {
        assert_eq!(key("Brewing Methods"), "brewing methods");
        assert_eq!(key("brewing-methods.md"), "brewing methods");
        assert_eq!(key("notes/Brewing_methods"), "brewing methods");
        let idx = WikiIndex::new(&[
            PathBuf::from("/w/brewing-methods.md"),
            PathBuf::from("/w/deep/brewing methods.md"),
        ]);
        assert_eq!(
            idx.resolve("Brewing Methods", Some(Path::new("/w/deep"))),
            Some(Path::new("/w/deep/brewing methods.md"))
        );
        assert_eq!(
            idx.resolve("brewing methods", None),
            Some(Path::new("/w/brewing-methods.md"))
        );
        assert_eq!(idx.resolve("Decaf", None), None);
    }

    #[test]
    fn relative_hrefs() {
        assert_eq!(
            relative_href(Path::new("/w/a"), Path::new("/w/b/My note.md")),
            "../b/My%20note.md"
        );
        assert_eq!(relative_href(Path::new("/w"), Path::new("/w/x.md")), "x.md");
    }

    #[test]
    fn scans_links_and_builds_backlinks() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("alpha.md");
        let b = d.path().join("beta-notes.md");
        std::fs::write(
            &a,
            "See [[Beta Notes#Intro|beta]] and [[Missing]].\n```\n[[Beta Notes]]\n```\n",
        )
        .unwrap();
        std::fs::write(&b, "Back to [alpha](alpha.md#top).\n").unwrap();
        let idx = LinkIndex::build(&[a.clone(), b.clone()]);
        let out = &idx.outgoing[&a];
        assert_eq!(out.len(), 2, "links in code are skipped");
        assert_eq!(out[0].target.as_deref(), Some(b.as_path()));
        assert_eq!(out[1].target, None);
        assert_eq!(out[1].name, "Missing");
        let back = idx.backlinks(&a);
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].0, b);
        assert_eq!(idx.backlinks(&b)[0].1, ["See beta and Missing."]);
        assert_eq!(
            plain("- [x] Read [[Glossary#Bloom]] and [the plan](plan.md)"),
            "Read Bloom and the plan"
        );
    }
}

/// The text of the blocks the user copied links to, so that a link whose block changed can still
/// find the most similar one. Stored in `block-links.json`.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockLinks {
    pub texts: BTreeMap<String, String>,
}

/// At most this many blocks are remembered.
pub const MAX_BLOCK_LINKS: usize = 2000;

impl BlockLinks {
    fn key(path: &Path, anchor: &str) -> String {
        format!(
            "{}#{}",
            path.to_string_lossy(),
            anchor.trim_start_matches('^')
        )
    }

    pub fn remember(&mut self, path: &Path, anchor: &str, text: &str) {
        self.texts.insert(Self::key(path, anchor), text.to_string());
        while self.texts.len() > MAX_BLOCK_LINKS {
            let first = self.texts.keys().next().cloned();
            if let Some(k) = first {
                self.texts.remove(&k);
            }
        }
    }

    pub fn text(&self, path: &Path, anchor: &str) -> Option<&str> {
        self.texts.get(&Self::key(path, anchor)).map(String::as_str)
    }
}

/// The block most like `text`, and how alike (0 to 1), if any is at least a little alike.
pub fn most_similar(blocks: &[crate::render::Block], text: &str) -> Option<(usize, f32)> {
    blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (i, crate::notes::similarity(&b.text, text)))
        .filter(|(_, s)| *s >= 0.3)
        .max_by(|a, b| a.1.total_cmp(&b.1))
}
