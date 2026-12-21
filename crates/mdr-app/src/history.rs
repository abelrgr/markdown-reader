//! The active document's git history: the list of versions and comparing one with the file as
//! it is now (shown with the same marks as changes since the last read).

use crate::reading::{Base, ChangeView};
use crate::state::AppState;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::diff::{OldBlock, diff};
use mdr_core::history::Commit;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryView {
    pub path: PathBuf,
    pub loading: bool,
    pub commits: Vec<Commit>,
    pub branch: Option<String>,
    pub uncommitted: bool,
    /// The version being compared, and its text.
    pub selected: Option<(String, Rc<String>)>,
}

impl AppState {
    /// Shows or hides the history of the active document.
    pub fn toggle_history(mut self) {
        if self.history.peek().is_some() {
            self.close_history();
            return;
        }
        let Some(tab) = self.active_tab() else {
            return;
        };
        let path = tab.path.clone();
        self.history.set(Some(HistoryView {
            path: path.clone(),
            loading: true,
            ..Default::default()
        }));
        spawn_forever(async move {
            let p = path.clone();
            let (commits, branch, uncommitted) = tokio::task::spawn_blocking(move || {
                (
                    mdr_core::history::log(&p),
                    mdr_core::history::branch(&p),
                    mdr_core::history::uncommitted(&p),
                )
            })
            .await
            .unwrap_or_default();
            let mut h = self.history.write();
            if let Some(v) = h.as_mut().filter(|v| v.path == path) {
                v.loading = false;
                v.commits = commits;
                v.branch = branch;
                v.uncommitted = uncommitted;
            }
        });
    }

    pub fn close_history(mut self) {
        let path = self.history.peek().as_ref().map(|h| h.path.clone());
        self.history.set(None);
        let comparing = path.as_ref().is_some_and(|p| {
            self.changes
                .peek()
                .get(p)
                .is_some_and(|v| matches!(v.base, Base::Commit(_)))
        });
        if comparing {
            self.compare_with_last_read();
        }
    }

    /// Compares the active document with the version of `commit`.
    pub fn compare_with(self, commit: Commit) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(loaded) = tab.loaded.clone() else {
            return;
        };
        let path = tab.path.clone();
        spawn_forever(async move {
            let (p, c) = (path.clone(), commit.clone());
            let old = tokio::task::spawn_blocking(move || {
                let text = mdr_core::history::show(&p, &c)?;
                let blocks: Vec<OldBlock> = mdr_core::render::render(&text, &Default::default())
                    .blocks
                    .iter()
                    .map(OldBlock::from)
                    .collect();
                Some((text, blocks))
            })
            .await
            .ok()
            .flatten();
            let Some((text, blocks)) = old else {
                return;
            };
            let changes = diff(&blocks, &loaded.rendered.blocks);
            let mut me = self;
            if let Some(h) = me.history.write().as_mut().filter(|h| h.path == path) {
                h.selected = Some((commit.hash.clone(), Rc::new(text)));
            }
            me.only_changes.set(false);
            me.changes.write().insert(
                path,
                Rc::new(ChangeView {
                    base: Base::Commit(commit),
                    blocks: Rc::new(blocks),
                    changes,
                }),
            );
        });
    }

    /// Copies the text of the version being compared.
    pub fn copy_compared_text(self) {
        let text = self
            .history
            .peek()
            .as_ref()
            .and_then(|h| h.selected.as_ref().map(|(_, t)| t.clone()));
        if let Some(t) = text
            && let Ok(mut cb) = arboard::Clipboard::new()
        {
            let _ = cb.set_text(t.as_str().to_string());
            self.toast(self.t(mdr_core::T::Copied).to_string(), false);
        }
    }
}
