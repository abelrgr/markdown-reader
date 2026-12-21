//! Previews of linked documents, shown while the pointer rests on a link.

use crate::state::AppState;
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
