//! A second document beside the first, read only, with optional scrolling in step by headings.

use crate::bridge::BridgeCmd;
use crate::state::{AppState, Loaded};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::document::{self, Document, LoadError};
use mdr_core::render::Rendered;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct SideView {
    pub path: PathBuf,
    pub loaded: Option<Rc<Loaded>>,
    pub error: Option<String>,
    /// Scroll in step with the main document, heading by heading.
    pub sync: bool,
    /// Width of the main document, in percent.
    pub ratio: u8,
    pub generation: u64,
}

impl AppState {
    /// Shows `path` beside the active document.
    pub fn open_beside(mut self, path: PathBuf) {
        let path = crate::state::absolute(&path);
        if !document::is_markdown(&path) {
            return;
        }
        let (sync, ratio) = self
            .side
            .peek()
            .as_ref()
            .map(|s| (s.sync, s.ratio))
            .unwrap_or((true, 50));
        self.side.set(Some(SideView {
            path,
            loaded: None,
            error: None,
            sync,
            ratio,
            generation: 0,
        }));
        self.load_side();
    }

    pub fn close_side(mut self) {
        self.side.set(None);
    }

    /// Reads and renders the side document in the background.
    pub fn load_side(mut self) {
        let Some(path) = self.side.peek().as_ref().map(|s| s.path.clone()) else {
            return;
        };
        let mut opts = self.render_options(&path);
        opts.wiki = self.wiki_for(&path);
        spawn_forever(async move {
            let p = path.clone();
            let res =
                tokio::task::spawn_blocking(move || -> Result<(Document, Rendered), LoadError> {
                    let doc = document::load(&p)?;
                    if opts.wiki.is_none()
                        && let Some(dir) = p.parent()
                    {
                        opts.wiki =
                            Some(std::sync::Arc::new(mdr_core::links::WikiIndex::of_dir(dir)));
                    }
                    let r = mdr_core::render::render(&doc.text, &opts);
                    Ok((doc, r))
                })
                .await
                .unwrap_or_else(|e| Err(LoadError::Io(e.to_string())));
            let mut side = self.side.write();
            let Some(s) = side.as_mut().filter(|s| s.path == path) else {
                return;
            };
            s.generation += 1;
            match res {
                Ok((doc, rendered)) => {
                    s.loaded = Some(Rc::new(Loaded {
                        encoding: doc.encoding,
                        line_ending: doc.line_ending,
                        rendered,
                    }));
                    s.error = None;
                }
                Err(e) => s.error = Some(e.to_string()),
            }
        });
    }

    /// Puts the side document in the main place and the main one beside it.
    pub fn swap_side(self) {
        let Some(side) = self.side.peek().clone() else {
            return;
        };
        let Some(tab) = self.active_tab() else {
            return;
        };
        let main_path = tab.path.clone();
        self.open(side.path.clone(), Some(tab.id));
        self.open_beside(main_path);
    }

    pub fn set_side(mut self, f: impl FnOnce(&mut SideView)) {
        if let Some(s) = self.side.write().as_mut() {
            f(s);
        }
        self.send_side();
    }

    pub fn send_side(&self) {
        let sync = self.side.peek().as_ref().map(|s| s.sync);
        self.send(BridgeCmd::Side {
            on: sync.is_some(),
            sync: sync.unwrap_or(false),
        });
    }

    /// A link followed in the side document: Markdown files open there.
    pub fn follow_side_link(self, href: &str) {
        let Some(base) = self
            .side
            .peek()
            .as_ref()
            .and_then(|s| s.path.parent().map(|p| p.to_path_buf()))
        else {
            return;
        };
        let lower = href.trim().to_ascii_lowercase();
        if lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("mailto:")
        {
            let _ = opener::open(href.trim());
            return;
        }
        if let Some(target) = mdr_core::localurl::resolve_relative(&base, href)
            && document::is_markdown(&target)
            && target.is_file()
        {
            self.open_beside(target);
        }
    }
}
