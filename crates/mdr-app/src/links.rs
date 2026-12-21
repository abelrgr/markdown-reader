//! Previews of linked documents, shown while the pointer rests on a link.

use crate::bridge::BridgeCmd;
use crate::state::{AppState, Tab, store};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static ASKED: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub href: String,
    /// Where to show it, in window coordinates: the link's left edge and its bottom (or top, when
    /// `above`).
    pub x: f64,
    pub y: f64,
    pub above: bool,
    pub path: PathBuf,
    pub anchor: Option<String>,
    pub name: String,
    /// Sanitized HTML of the part of the document shown.
    pub html: String,
}

impl AppState {
    /// Shows a preview of the document `href` points to (`None` hides it).
    pub fn preview_link(mut self, href: Option<String>, x: f64, y: f64, above: bool) {
        let n = ASKED.fetch_add(1, Ordering::SeqCst) + 1;
        let Some(href) = href else {
            if self.preview.peek().is_some() {
                self.preview.set(None);
            }
            return;
        };
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(base) = tab.path.parent().map(|p| p.to_path_buf()) else {
            return;
        };
        let Some(path) = mdr_core::localurl::resolve_relative(&base, &href) else {
            return;
        };
        if !mdr_core::document::is_markdown(&path) {
            return;
        }
        let anchor = href
            .split_once('#')
            .map(|(_, a)| mdr_core::localurl::decode_component(a))
            .filter(|a| !a.is_empty());
        let mut opts = self.render_options(&path);
        opts.wiki = self.wiki_for(&path);
        let a = anchor.clone();
        let p = path.clone();
        spawn_forever(async move {
            let html = tokio::task::spawn_blocking(move || {
                let doc = mdr_core::document::load(&p).ok()?;
                let part = mdr_core::render::excerpt(&doc.text, a.as_deref());
                (!part.trim().is_empty()).then(|| mdr_core::render::render(&part, &opts).html)
            })
            .await
            .ok()
            .flatten();
            if ASKED.load(Ordering::SeqCst) != n {
                return;
            }
            let Some(html) = html else {
                return;
            };
            self.preview.set(Some(Preview {
                href,
                x,
                y,
                above,
                name: mdr_core::document::file_name(&path),
                path,
                anchor,
                html,
            }));
        });
    }
}

/// The "copy link to this block" popover.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockLinkPop {
    pub pos: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkFormat {
    Wiki,
    Markdown,
    Path,
}

impl AppState {
    pub fn show_block_link(mut self, pos: String, x: f64, y: f64) {
        self.block_link.set(Some(BlockLinkPop { pos, x, y }));
    }

    /// The link to the block at `pos` of the active document, and whether its anchor is a `^id`
    /// written in the file (else a fingerprint).
    pub fn block_link_text(&self, pos: &str, format: LinkFormat) -> Option<(String, String, bool)> {
        let tab = self.active_tab()?;
        let loaded = tab.loaded.as_ref()?;
        let block = loaded.rendered.blocks.iter().find(|b| b.pos == pos)?;
        let anchor = block.link_anchor();
        let stem = tab
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let file = tab
            .path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = match format {
            LinkFormat::Wiki => format!("[[{stem}#{anchor}]]"),
            LinkFormat::Markdown => {
                let mut label: String = block.text.chars().take(48).collect();
                if block.text.chars().count() > 48 {
                    label.push('…');
                }
                let label = label.replace(['[', ']'], "");
                let href = match tab.path.parent() {
                    Some(dir) => mdr_core::links::relative_href(dir, &tab.path),
                    None => file.clone(),
                };
                format!("[{label}]({href}#{anchor})")
            }
            LinkFormat::Path => format!("{}#{anchor}", tab.path.display()),
        };
        Some((text, anchor, block.anchor.is_some()))
    }

    /// Copies a link to a block and remembers the block's text.
    pub fn copy_block_link(mut self, pos: &str, format: LinkFormat) {
        let Some((text, anchor, _)) = self.block_link_text(pos, format) else {
            return;
        };
        let Some(tab) = self.active_tab() else { return };
        if let Some(block) = tab
            .loaded
            .as_ref()
            .and_then(|l| l.rendered.blocks.iter().find(|b| b.pos == pos))
        {
            self.block_links
                .write()
                .remember(&tab.path, &anchor, &block.text);
            if let Some(s) = store() {
                let _ = s.save_block_links(&self.block_links.peek());
            }
        }
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text(text);
        }
        self.block_link.set(None);
        self.toast(self.t(mdr_core::T::LinkCopied).to_string(), false);
    }

    /// Shows the place `anchor` names in a rendered document: a block for `^…`, else a heading.
    pub fn go_to_anchor(&self, tab: &Tab, anchor: &str) {
        if !anchor.starts_with('^') {
            self.send(BridgeCmd::ScrollTo {
                id: anchor.to_string(),
            });
            return;
        }
        let Some(loaded) = tab.loaded.as_ref() else {
            return;
        };
        let blocks = &loaded.rendered.blocks;
        if let Some(i) = mdr_core::render::find_block(blocks, anchor) {
            self.send(BridgeCmd::ScrollToBlock {
                pos: blocks[i].pos.clone(),
            });
            return;
        }
        let lang = self.lang();
        let remembered = self
            .block_links
            .peek()
            .text(&tab.path, anchor)
            .map(str::to_string);
        match remembered.and_then(|t| mdr_core::links::most_similar(blocks, &t)) {
            Some((i, score)) => {
                self.send(BridgeCmd::ScrollToBlock {
                    pos: blocks[i].pos.clone(),
                });
                let pct = (score * 100.0).round() as u32;
                self.toast(
                    mdr_core::i18n::fill(mdr_core::T::BlockChanged.get(lang), &[("pct", &pct)]),
                    false,
                );
            }
            None => self.toast(mdr_core::T::BlockNotFound.get(lang).to_string(), true),
        }
    }
}
