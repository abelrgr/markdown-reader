//! The few changes the reader makes to a document: ticking task list items.

use crate::state::{AppState, ToastAction};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::tasks::{self, TaskError};
use mdr_core::{T, i18n::fill};
use std::path::PathBuf;

impl AppState {
    /// Ticks or unticks the task item whose block starts at `pos` (`line:col-line:col`).
    pub fn set_task(self, pos: &str, checked: bool) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(loaded) = tab.loaded.clone() else {
            return;
        };
        let Some(line) = pos.split(':').next().and_then(|l| l.parse::<usize>().ok()) else {
            return;
        };
        self.write_task(
            Some(tab.id),
            tab.path.clone(),
            Some(loaded.rendered.sha.clone()),
            line,
            checked,
            true,
        );
    }

    pub fn write_task(
        self,
        id: Option<u64>,
        path: PathBuf,
        sha: Option<String>,
        line: usize,
        checked: bool,
        undoable: bool,
    ) {
        let lang = self.lang();
        let live = self.settings.peek().live_reload;
        if let Some(sha) = &sha {
            crate::reading::own_edit(&path, sha);
        }
        spawn_forever(async move {
            let p = path.clone();
            let s = sha.clone();
            let res = tokio::task::spawn_blocking(move || match s {
                Some(s) => tasks::set(&p, &s, line, checked),
                None => tasks::set_now(&p, line, checked),
            })
            .await
            .unwrap_or_else(|e| Err(TaskError::Io(e.to_string())));
            let ok = res.is_ok();
            if !ok {
                crate::reading::forget_own_edit(&path);
            }
            match res {
                Ok(()) => {
                    if undoable {
                        self.toast_with(
                            T::TaskSaved.get(lang).to_string(),
                            ToastAction::UndoTask {
                                path: path.clone(),
                                line,
                                checked: !checked,
                            },
                        );
                    }
                }
                Err(TaskError::Changed) => {
                    self.toast(T::TaskFileChanged.get(lang).to_string(), true)
                }
                Err(TaskError::Encoding) => self.toast(T::TaskEncoding.get(lang).to_string(), true),
                Err(TaskError::NotATask) => {}
                Err(TaskError::Io(e)) => {
                    self.toast(fill(T::ErrSave.get(lang), &[("detail", &e)]), true);
                }
            }
            // The watcher reloads it when live reload is on; otherwise, or after a refusal, the
            // page must show the file as it is.
            if let Some(id) = id
                && (!live || !ok)
            {
                self.load(id, true);
            }
            self.refresh_folder_tasks();
        });
    }

    /// Undoes the last tick.
    pub fn undo_task(self, path: PathBuf, line: usize, checked: bool) {
        let id = self
            .tabs
            .peek()
            .iter()
            .find(|t| t.path == path)
            .map(|t| t.id);
        self.write_task(id, path, None, line, checked, false);
    }
}
