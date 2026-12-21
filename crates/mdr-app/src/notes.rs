//! Sticky notes on blocks of the document: placing them, the actions on [`AppState::notes`] and
//! their saving.
//!
//! Edits are saved 600 ms after the last keystroke, when a note loses focus, and by the periodic
//! saver in `ui::Root`, so closing the window loses at most the last moment of typing.

use crate::bridge::BridgeCmd;
use crate::state::{AppState, Loaded, Tab, store};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::notes::{Note, NoteColor, Placement, make_quote, place};
use mdr_core::settings::now;
use mdr_core::{T, i18n::fill};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

static EDITS: AtomicU64 = AtomicU64::new(0);
static DIRTY: AtomicBool = AtomicBool::new(false);

/// What the last placing of a document's notes found, for the notice above it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoteReview {
    /// Notes whose file changed but whose block is intact.
    pub in_place: usize,
    /// Notes that followed their quoted text into another block.
    pub moved: HashSet<u64>,
    pub dismissed: bool,
}

/// A note with where it goes in the document on screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub note: Note,
    pub placement: Placement,
    /// `data-sourcepos` of its block, when it has one.
    pub pos: Option<String>,
    /// Id of the heading its block is under.
    pub section: Option<String>,
    /// 1, 2, 3… in document order; 0 for notes without a place.
    pub num: usize,
}

impl AppState {
    /// The active document's notes in document order, notes without a place last.
    pub fn placed_notes(&self, tab: &Tab) -> Vec<Placed> {
        let notes = self.notes.read();
        let list = notes.of(&tab.path);
        let Some(loaded) = tab.loaded.as_ref() else {
            return Vec::new();
        };
        let blocks = &loaded.rendered.blocks;
        let mut placed: Vec<Placed> = list
            .iter()
            .map(|n| {
                let placement = place(n, blocks);
                let block = placement.block().map(|i| &blocks[i]);
                Placed {
                    note: n.clone(),
                    placement,
                    pos: block.map(|b| b.pos.clone()),
                    section: block.and_then(|b| b.section.clone()),
                    num: 0,
                }
            })
            .collect();
        placed.sort_by_key(|p| {
            (
                p.placement.block().unwrap_or(usize::MAX),
                p.note.created,
                p.note.id,
            )
        });
        let mut num = 0;
        for p in placed.iter_mut().filter(|p| p.placement.block().is_some()) {
            num += 1;
            p.num = num;
        }
        placed
    }

    /// Whether the notes margin is on screen.
    pub fn notes_shown(&self) -> bool {
        let Some(tab) = self.active_tab() else {
            return false;
        };
        !*self.focus_mode.read()
            && self.settings.read().notes_visible
            && self.notes.read().count(&tab.path) > 0
    }

    /// The toolbar's notes button: shows or hides notes, or adds the first one.
    pub fn toggle_notes(mut self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        if self.notes.peek().count(&tab.path) == 0 {
            self.new_note_here();
            return;
        }
        self.focus_mode.set(false);
        self.update_settings(|s| s.notes_visible = !s.notes_visible);
    }

    /// Adds a note on the selected text, or else on the block being read.
    pub fn new_note_here(self) {
        self.send(BridgeCmd::NoteHere);
    }

    /// Adds a note on the block at `pos`; `selection` is the selected text and the text before it.
    pub fn add_note_at(mut self, pos: &str, selection: Option<(String, String)>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(loaded) = tab.loaded.clone() else {
            return;
        };
        let blocks = &loaded.rendered.blocks;
        let Some(i) = blocks.iter().position(|b| b.pos == pos) else {
            return;
        };
        let quote =
            selection.and_then(|(exact, prefix)| make_quote(&blocks[i].text, &exact, &prefix));
        let count = self.notes.peek().count(&tab.path);
        let color = NoteColor::ALL[count % NoteColor::ALL.len()];
        let id = self.notes.write().add(
            &tab.path,
            (blocks, &loaded.rendered.sha),
            i,
            quote,
            color,
            now(),
        );
        self.note_focus.set(Some(id));
        self.focus_mode.set(false);
        if !self.settings.peek().notes_visible {
            self.update_settings(|s| s.notes_visible = true);
        }
        self.notes_changed();
    }

    /// "Still valid": attaches a note whose block changed to that block as it is now.
    pub fn keep_note(mut self, id: u64) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(loaded) = tab.loaded.clone() else {
            return;
        };
        let Some(p) = self
            .placed_notes(&tab)
            .into_iter()
            .find(|p| p.note.id == id)
        else {
            return;
        };
        let Some(i) = p.placement.block() else {
            return;
        };
        let rendered = &loaded.rendered;
        if self
            .notes
            .write()
            .attach(&tab.path, id, &rendered.blocks, i, &rendered.sha)
        {
            self.notes_changed();
        }
    }

    /// Starts choosing a new block for a note: the next click on a block attaches it there.
    pub fn start_moving_note(mut self, id: u64) {
        self.note_moving.set(Some(id));
        self.send(BridgeCmd::Pick { on: true });
    }

    pub fn cancel_moving_note(mut self) {
        if self.note_moving.peek().is_some() {
            self.note_moving.set(None);
            self.send(BridgeCmd::Pick { on: false });
        }
    }

    /// The block clicked while choosing (`None`: cancelled).
    pub fn pick_block(mut self, pos: Option<String>) {
        let moving = *self.note_moving.peek();
        self.cancel_moving_note();
        let (Some(id), Some(pos)) = (moving, pos) else {
            return;
        };
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(loaded) = tab.loaded.clone() else {
            return;
        };
        let rendered = &loaded.rendered;
        let Some(i) = rendered.blocks.iter().position(|b| b.pos == pos) else {
            return;
        };
        if self
            .notes
            .write()
            .attach(&tab.path, id, &rendered.blocks, i, &rendered.sha)
        {
            self.notes_changed();
            self.send(BridgeCmd::ScrollToNote { id });
        }
    }

    /// Places a freshly rendered document's notes and records what changed.
    pub fn reconcile_notes(mut self, path: &Path, loaded: &Loaded) {
        let rendered = &loaded.rendered;
        let (result, updated) = self
            .notes
            .write()
            .reconcile(path, &rendered.blocks, &rendered.sha);
        if updated {
            self.notes_changed();
        }
        if result.in_place > 0 || result.needs_attention() {
            let mut reviews = self.notes_review.write();
            let review = reviews.entry(path.to_path_buf()).or_default();
            review.in_place += result.in_place;
            review.moved.extend(result.moved);
            review.dismissed = false;
        }
    }

    pub fn dismiss_note_review(mut self, path: PathBuf) {
        if let Some(r) = self.notes_review.write().get_mut(&path) {
            r.dismissed = true;
        }
    }

    pub fn set_note_text(mut self, path: &Path, id: u64, text: &str) {
        if self.notes.write().set_text(path, id, text, now()) {
            self.notes_changed();
        }
    }

    pub fn set_note_color(mut self, path: &Path, id: u64, color: NoteColor) {
        if self.notes.write().set_color(path, id, color) {
            self.notes_changed();
        }
    }

    pub fn remove_note(mut self, path: &Path, id: u64) {
        if self.notes.write().remove(path, id).is_some() {
            self.save_notes_now();
        }
    }

    /// Opens a document and shows one of its notes.
    pub fn open_note(mut self, path: PathBuf, id: u64) {
        if !self.settings.peek().notes_visible {
            self.update_settings(|s| s.notes_visible = true);
        }
        self.focus_mode.set(false);
        let loaded = self
            .tabs
            .peek()
            .iter()
            .any(|t| t.path == path && t.loaded.is_some());
        self.open(path, None);
        if loaded {
            self.send(BridgeCmd::ScrollToNote { id });
        } else {
            self.note_scroll.set(Some(id));
        }
    }

    /// The active document's notes as Markdown: each under its section, with what it is about.
    pub fn notes_markdown(&self, tab: &Tab) -> String {
        let lang = self.lang();
        let placed = self.placed_notes(tab);
        let toc = tab
            .loaded
            .as_ref()
            .map(|l| l.rendered.toc.clone())
            .unwrap_or_default();
        let title = tab
            .loaded
            .as_ref()
            .and_then(|l| l.rendered.title.clone())
            .unwrap_or_else(|| tab.name());
        let mut out = format!(
            "# {}\n\n{} · {}\n",
            fill(T::NotesOn.get(lang), &[("title", &title)]),
            tab.name(),
            fill(T::NotesCount.get(lang), &[("n", &placed.len())])
        );
        let mut section: Option<Option<String>> = None;
        for p in &placed {
            let here = if p.placement.block().is_some() {
                p.section.clone()
            } else {
                Some(String::from("\u{0}lost"))
            };
            if section.as_ref() != Some(&here) {
                let heading = match here.as_deref() {
                    Some("\u{0}lost") => T::NotesUnplaced.get(lang).to_string(),
                    Some(id) => toc
                        .iter()
                        .find(|e| e.id == id)
                        .map(|e| e.text.clone())
                        .unwrap_or_default(),
                    None => T::NotesBeforeFirst.get(lang).to_string(),
                };
                out.push_str(&format!("\n## {heading}\n"));
                section = Some(here);
            }
            let about = p
                .note
                .quote
                .as_ref()
                .map(|q| q.exact.clone())
                .or_else(|| p.note.block.as_ref().map(|b| b.excerpt.clone()))
                .unwrap_or_default();
            let num = if p.num > 0 {
                format!("{}. ", p.num)
            } else {
                "- ".to_string()
            };
            out.push_str(&format!("\n{num}> {}\n", about.replace('\n', " ")));
            let indent = " ".repeat(num.len());
            for line in p.note.text.trim().lines() {
                out.push_str(&format!("{indent}{line}\n"));
            }
        }
        out
    }

    /// Saves the active document's notes as Markdown, asking where.
    pub fn export_notes_markdown(self) {
        let Some(tab) = self.active_tab() else { return };
        let lang = self.lang();
        let text = self.notes_markdown(&tab);
        let name = notes_file_name(&tab.path);
        let dir = tab.path.parent().map(|p| p.to_path_buf());
        spawn_forever(async move {
            let mut dialog = rfd::AsyncFileDialog::new()
                .set_file_name(name)
                .add_filter("Markdown", &["md"]);
            if let Some(d) = dir {
                dialog = dialog.set_directory(d);
            }
            let Some(target) = dialog.save_file().await else {
                return;
            };
            let path = target.path().to_path_buf();
            match std::fs::write(&path, text) {
                Ok(()) => {
                    let name = mdr_core::document::file_name(&path);
                    self.toast(fill(T::Exported.get(lang), &[("name", &name)]), false);
                }
                Err(e) => self.toast(fill(T::ErrSave.get(lang), &[("detail", &e)]), true),
            }
        });
    }

    /// Prints (or saves as PDF) the document with its notes beside their blocks.
    pub fn print_with_notes(mut self) {
        self.focus_mode.set(false);
        if !self.settings.peek().notes_visible {
            self.update_settings(|s| s.notes_visible = true);
        }
        self.send(BridgeCmd::PrintNotes);
    }

    /// Schedules a save once typing pauses.
    fn notes_changed(self) {
        DIRTY.store(true, Ordering::SeqCst);
        let edit = EDITS.fetch_add(1, Ordering::SeqCst) + 1;
        spawn_forever(async move {
            tokio::time::sleep(Duration::from_millis(600)).await;
            if EDITS.load(Ordering::SeqCst) == edit {
                self.save_notes_now();
            }
        });
    }

    /// Saves if anything changed since the last save.
    pub fn flush_notes(self) {
        if DIRTY.load(Ordering::SeqCst) {
            self.save_notes_now();
        }
    }

    pub fn save_notes_now(self) {
        let Some(s) = store() else {
            return;
        };
        DIRTY.store(false, Ordering::SeqCst);
        if let Err(e) = s.save_notes(&self.notes.peek()) {
            DIRTY.store(true, Ordering::SeqCst);
            let msg = fill(self.t(T::NotesSaveFailed), &[("error", &e)]);
            self.toast(msg, true);
        }
    }
}

/// `roast.md` → `roast-notes.md`.
pub fn notes_file_name(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "document".into());
    format!("{stem}-notes.md")
}
