//! What the reader has read and what changed since: reading progress per document, the changes
//! since it was last marked read (or since a version from git history), and the links between the
//! documents of the open folder.

use crate::bridge::BridgeCmd;
use crate::state::{AppState, Loaded, store};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::diff::{Change, OldBlock, diff};
use mdr_core::links::{LinkIndex, WikiIndex};
use mdr_core::reads::{ReadRecord, changed_since};
use mdr_core::settings::now;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

static SAVES: AtomicU64 = AtomicU64::new(0);

/// Documents the reader itself just changed (ticking a task), with the SHA they had before: if
/// that was the last-read version, the new one becomes it, so the reader's own edit is not
/// reported as a change.
static OWN_EDITS: std::sync::Mutex<Vec<(PathBuf, String)>> = std::sync::Mutex::new(Vec::new());

pub fn forget_own_edit(path: &Path) {
    if let Ok(mut v) = OWN_EDITS.lock() {
        v.retain(|(p, _)| p != path);
    }
}

pub fn own_edit(path: &Path, sha_before: &str) {
    if let Ok(mut v) = OWN_EDITS.lock() {
        v.retain(|(p, _)| p != path);
        v.push((path.to_path_buf(), sha_before.to_string()));
    }
}

/// What a document is compared with.
#[derive(Clone, Debug, PartialEq)]
pub enum Base {
    /// The version last marked read, at this time.
    LastRead(u64),
    /// A commit from the file's git history.
    Commit(mdr_core::history::Commit),
}

/// The changes shown on a document.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeView {
    pub base: Base,
    pub blocks: Rc<Vec<OldBlock>>,
    pub changes: Vec<Change>,
}

impl AppState {
    /// The blocks of the last-read version, if the document changed since and changes are shown.
    pub fn read_base(&self, path: &Path) -> Option<(u64, Rc<Vec<OldBlock>>)> {
        if !self.settings.peek().track_changes {
            return None;
        }
        let reads = self.reads.peek();
        let rec = reads.get(path)?;
        Some((rec.marked_at, Rc::new(rec.blocks.clone())))
    }

    /// The `[[wikilink]]` targets for a document: the open folder's files if it is inside it,
    /// else its own folder's (read in the background).
    pub fn wiki_for(&self, path: &Path) -> Option<Arc<WikiIndex>> {
        let folder = self.folder.peek();
        let links = self.links.peek();
        match (folder.as_ref(), links.as_ref()) {
            (Some(f), Some(l)) if path.starts_with(&f.tree.root) => Some(l.index.clone()),
            _ => None,
        }
    }

    /// After a document was (re)rendered: remembers it was opened and works out what changed.
    pub fn after_render(mut self, path: &Path, loaded: &Loaded, stamp: Option<(u64, u64)>) {
        let rendered = &loaded.rendered;
        let own = OWN_EDITS.lock().ok().and_then(|mut v| {
            let i = v.iter().position(|(p, _)| p == path)?;
            Some(v.remove(i).1)
        });
        if let Some(before) = own
            && self.reads.peek().get(path).is_some_and(|r| r.sha == before)
        {
            self.reads.write().mark_read(path, rendered, stamp, now());
            if self.changed_files.peek().contains(path) {
                self.changed_files.write().remove(path);
            }
        }
        let current = self.changes.peek().get(path).cloned();
        let base = match current {
            Some(v) if matches!(v.base, Base::Commit(_)) => {
                Some((v.base.clone(), v.blocks.clone()))
            }
            _ => {
                let same = self.reads.peek().get(path).map(|r| r.sha == rendered.sha);
                match same {
                    Some(false) => self
                        .read_base(path)
                        .map(|(at, blocks)| (Base::LastRead(at), blocks)),
                    _ => None,
                }
            }
        };
        let view = base.and_then(|(base, blocks)| {
            let changes = diff(&blocks, &rendered.blocks);
            (!changes.is_empty() || matches!(base, Base::Commit(_))).then_some(ChangeView {
                base,
                blocks,
                changes,
            })
        });
        let had = self.changes.peek().get(path).map(|v| (**v).clone());
        if had != view {
            let mut all = self.changes.write();
            match view {
                Some(v) => {
                    all.insert(path.to_path_buf(), Rc::new(v));
                }
                None => {
                    all.remove(path);
                }
            }
        }
        self.reads.write().opened(path, rendered, stamp, now());
        self.reads_changed();
    }

    /// "Mark as read": the document as it is now becomes the version changes are counted from.
    pub fn mark_read(mut self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(loaded) = tab.loaded.clone() else {
            return;
        };
        let stamp = mdr_core::reads::stamp(&tab.path);
        self.reads
            .write()
            .mark_read(&tab.path, &loaded.rendered, stamp, now());
        self.changes.write().remove(&tab.path);
        if self.changed_files.peek().contains(&tab.path) {
            self.changed_files.write().remove(&tab.path);
        }
        self.only_changes.set(false);
        self.reads_changed();
    }

    /// Stops comparing with a version from history, going back to the last-read version.
    pub fn compare_with_last_read(mut self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        self.changes.write().remove(&tab.path);
        if let Some(loaded) = tab.loaded.clone() {
            let stamp = mdr_core::reads::stamp(&tab.path);
            self.after_render(&tab.path, &loaded, stamp);
        }
    }

    /// The reading position the page reported.
    pub fn reading_at(mut self, progress: f64, top: f64, heading: &str) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(loaded) = tab.loaded.as_ref() else {
            return;
        };
        let toc = &loaded.rendered.toc;
        // Check on a copy first: writing the signal re-renders whatever reads it.
        let Some(mut rec) = self.reads.peek().get(&tab.path).cloned() else {
            return;
        };
        if rec.position(toc, progress, top, heading) {
            self.reads.write().files.insert(tab.path.clone(), rec);
            self.reads_changed();
        }
    }

    /// How far a document has been read (and whether it changed since).
    pub fn read_state(&self, path: &Path) -> mdr_core::reads::ReadState {
        let changed = self.changed_files.read().contains(path);
        self.reads.read().state(path, changed)
    }

    /// Where to start reading a document that is opened again.
    pub fn resume_top(&self, path: &Path) -> Option<f64> {
        self.reads
            .peek()
            .get(path)
            .filter(|r| r.progress < mdr_core::reads::READ_AT && r.top > 0.0)
            .map(|r| r.top)
    }

    /// Saves the reading records once things settle.
    fn reads_changed(self) {
        let n = SAVES.fetch_add(1, Ordering::SeqCst) + 1;
        spawn_forever(async move {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            if SAVES.load(Ordering::SeqCst) == n {
                self.save_reads_now();
            }
        });
    }

    pub fn save_reads_now(self) {
        if let Some(s) = store() {
            let _ = s.save_reads(&self.reads.peek());
        }
    }

    /// Works out, in the background, which remembered documents changed on disk since they were
    /// last marked read: those of the open folder and those being read.
    pub fn refresh_changed_files(mut self) {
        let mut paths: HashSet<PathBuf> = self
            .folder
            .peek()
            .as_ref()
            .map(|f| f.tree.files.iter().cloned().collect())
            .unwrap_or_default();
        let reads = self.reads.peek();
        paths.extend(reads.in_progress().into_iter().map(|(p, _)| p.clone()));
        let records: Vec<(PathBuf, ReadRecord)> = paths
            .into_iter()
            .filter_map(|p| reads.get(&p).map(|r| (p, r.clone())))
            .collect();
        drop(reads);
        spawn_forever(async move {
            let checked = tokio::task::spawn_blocking(move || {
                records
                    .into_iter()
                    .filter(|(p, r)| changed_since(p, r))
                    .map(|(p, r)| (p, r.sha))
                    .collect::<Vec<_>>()
            })
            .await
            .unwrap_or_default();
            // Skip documents marked read while this ran.
            let reads = self.reads.peek();
            let changed: HashSet<PathBuf> = checked
                .into_iter()
                .filter(|(p, sha)| reads.get(p).is_some_and(|r| &r.sha == sha))
                .map(|(p, _)| p)
                .collect();
            drop(reads);
            if *self.changed_files.peek() != changed {
                self.changed_files.set(changed);
            }
        });
    }

    /// Indexes the links between the open folder's documents, in the background.
    pub fn refresh_links(mut self) {
        let Some((root, files)) = self
            .folder
            .peek()
            .as_ref()
            .map(|f| (f.tree.root.clone(), f.tree.files.clone()))
        else {
            self.links.set(None);
            return;
        };
        spawn_forever(async move {
            let index = tokio::task::spawn_blocking(move || LinkIndex::build(&files))
                .await
                .ok();
            let same_folder = self
                .folder
                .peek()
                .as_ref()
                .is_some_and(|f| f.tree.root == root);
            if let (Some(index), true) = (index, same_folder) {
                let first = self.links.peek().is_none();
                self.links.set(Some(Rc::new(index)));
                // Documents rendered before the index existed show their wikilinks as missing.
                if first {
                    self.rerender_in(&root);
                }
            }
        });
    }

    /// Renders again the open documents inside `dir`.
    fn rerender_in(self, dir: &Path) {
        let ids: Vec<u64> = self
            .tabs
            .peek()
            .iter()
            .filter(|t| t.path.starts_with(dir))
            .map(|t| t.id)
            .collect();
        for id in ids {
            self.load(id, false);
        }
    }

    /// Sends the active document's changes to the page.
    pub fn send_changes(&self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let lang = self.lang();
        let items = self
            .changes
            .peek()
            .get(&tab.path)
            .map(|v| v.changes.clone())
            .unwrap_or_default();
        self.send(BridgeCmd::Changes {
            items,
            labels: crate::bridge::ChangeLabels::new(lang),
            only: *self.only_changes.peek(),
        });
    }
}
