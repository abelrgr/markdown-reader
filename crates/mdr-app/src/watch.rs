//! Watches open documents and the open folder for changes on disk. Every
//! changed path is sent on a channel; the app decides what it means.

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher as _};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use tokio::sync::mpsc::UnboundedSender;

pub struct Watcher {
    inner: Option<RecommendedWatcher>,
    dirs: HashSet<PathBuf>,
    folder: Option<PathBuf>,
}

impl Watcher {
    pub fn new(tx: UnboundedSender<PathBuf>) -> Self {
        let inner = notify::recommended_watcher(move |res: notify::Result<Event>| {
            let Ok(ev) = res else { return };
            if matches!(ev.kind, EventKind::Access(_)) {
                return;
            }
            for p in ev.paths {
                let _ = tx.send(p);
            }
        })
        .ok();
        Self {
            inner,
            dirs: HashSet::new(),
            folder: None,
        }
    }

    /// Watches the folders that contain `docs` (so saves that replace the file
    /// are seen too) and `folder` recursively.
    pub fn sync(&mut self, docs: &[PathBuf], folder: Option<&Path>) {
        let Some(w) = self.inner.as_mut() else { return };
        let folder = folder.map(Path::to_path_buf);
        if folder != self.folder {
            if let Some(old) = self.folder.take() {
                let _ = w.unwatch(&old);
            }
            if let Some(new) = &folder
                && w.watch(new, RecursiveMode::Recursive).is_ok()
            {
                self.folder = Some(new.clone());
            }
        }
        let wanted: HashSet<PathBuf> = docs
            .iter()
            .filter_map(|d| d.parent().map(Path::to_path_buf))
            .filter(|d| self.folder.as_ref().is_none_or(|f| !d.starts_with(f)))
            .collect();
        for old in self.dirs.difference(&wanted) {
            let _ = w.unwatch(old);
        }
        for new in wanted.difference(&self.dirs) {
            let _ = w.watch(new, RecursiveMode::NonRecursive);
        }
        self.dirs = wanted;
    }
}
