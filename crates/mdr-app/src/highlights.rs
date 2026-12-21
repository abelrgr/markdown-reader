//! Colour highlights on document text: quick marks without words, kept on this computer
//! (`highlights.json`) and placed like sticky notes (they follow their text when the file changes).

use crate::bridge::BridgeCmd;
use crate::state::{AppState, Tab, store};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::notes::{Note, NoteColor, Placement, make_quote, place};
use mdr_core::settings::now;
use mdr_core::{T, i18n::fill};
use serde::Serialize;
use std::path::Path;

/// A highlight as the page draws it.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct HlItem {
    pub id: u64,
    pub pos: String,
    pub exact: String,
    pub prefix: String,
    pub color: &'static str,
}

/// A highlight with where it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedHl {
    pub note: Note,
    pub pos: Option<String>,
    pub section: Option<String>,
    pub block: usize,
}

/// The popover of a highlight that was clicked.
#[derive(Clone, Debug, PartialEq)]
pub struct HlPop {
    pub id: u64,
    pub x: f64,
    pub y: f64,
}

pub fn color_of(name: &str) -> Option<NoteColor> {
    NoteColor::ALL.iter().copied().find(|c| c.name() == name)
}

impl AppState {
    /// The active document's highlights in document order (those without a place last).
    pub fn placed_highlights(&self, tab: &Tab) -> Vec<PlacedHl> {
        let Some(loaded) = tab.loaded.as_ref() else {
            return Vec::new();
        };
        let blocks = &loaded.rendered.blocks;
        let mut v: Vec<PlacedHl> = self
            .highlights
            .read()
            .of(&tab.path)
            .iter()
            .map(|n| {
                let b = match place(n, blocks) {
                    Placement::Exact(i) | Placement::Moved(i) => Some(i),
                    _ => None,
                };
                PlacedHl {
                    note: n.clone(),
                    pos: b.map(|i| blocks[i].pos.clone()),
                    section: b.and_then(|i| blocks[i].section.clone()),
                    block: b.unwrap_or(usize::MAX),
                }
            })
            .collect();
        v.sort_by_key(|p| (p.block, p.note.created, p.note.id));
        v
    }

    /// Sends the active document's highlights to the page.
    pub fn send_highlights(&self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let items = self
            .placed_highlights(&tab)
            .into_iter()
            .filter_map(|p| {
                let q = p.note.quote.as_ref()?;
                Some(HlItem {
                    id: p.note.id,
                    pos: p.pos?,
                    exact: q.exact.clone(),
                    prefix: q.prefix.clone(),
                    color: p.note.color.name(),
                })
            })
            .collect();
        self.send(BridgeCmd::Highlights { items });
    }

    /// Highlights the selected text `exact` (after `prefix`) in the block at `pos`.
    pub fn add_highlight(mut self, pos: &str, exact: &str, prefix: &str, color: &str) {
        let Some(tab) = self.active_tab() else { return };
        let Some(loaded) = tab.loaded.clone() else {
            return;
        };
        let blocks = &loaded.rendered.blocks;
        let Some(i) = blocks.iter().position(|b| b.pos == pos) else {
            return;
        };
        let Some(quote) = make_quote(&blocks[i].text, exact, prefix) else {
            return;
        };
        let color = color_of(color).unwrap_or(NoteColor::Yellow);
        self.highlights.write().add(
            &tab.path,
            (blocks, &loaded.rendered.sha),
            i,
            Some(quote),
            color,
            now(),
        );
        self.highlights_changed();
    }

    pub fn set_highlight_color(mut self, id: u64, color: NoteColor) {
        let Some(tab) = self.active_tab() else { return };
        if self.highlights.write().set_color(&tab.path, id, color) {
            self.highlights_changed();
        }
    }

    pub fn remove_highlight(mut self, path: &Path, id: u64) {
        if self.highlights.write().remove(path, id).is_some() {
            self.hl_pop.set(None);
            self.highlights_changed();
        }
    }

    /// Turns a highlight into a sticky note on the same text.
    pub fn highlight_to_note(self, id: u64) {
        let Some(tab) = self.active_tab() else { return };
        let Some(p) = self
            .placed_highlights(&tab)
            .into_iter()
            .find(|p| p.note.id == id)
        else {
            return;
        };
        let (Some(pos), Some(q)) = (p.pos.clone(), p.note.quote.clone()) else {
            return;
        };
        self.remove_highlight(&tab.path, id);
        self.add_note_at(&pos, Some((q.exact, q.prefix)));
    }

    pub fn copy_highlight(mut self, id: u64) {
        let Some(tab) = self.active_tab() else { return };
        let text = self
            .highlights
            .peek()
            .of(&tab.path)
            .iter()
            .find(|n| n.id == id)
            .and_then(|n| n.quote.as_ref().map(|q| q.exact.clone()));
        if let (Some(t), Ok(mut cb)) = (text, arboard::Clipboard::new()) {
            let _ = cb.set_text(t);
            self.hl_pop.set(None);
            self.toast(self.t(T::Copied).to_string(), false);
        }
    }

    /// Keeps highlights with their text after the document changed.
    pub fn reconcile_highlights(mut self, path: &Path, loaded: &crate::state::Loaded) {
        let r = &loaded.rendered;
        let (_, updated) = self.highlights.write().reconcile(path, &r.blocks, &r.sha);
        if updated {
            self.save_highlights();
        }
    }

    fn highlights_changed(self) {
        self.save_highlights();
        self.send_highlights();
    }

    fn save_highlights(self) {
        if let Some(s) = store() {
            let _ = s.save_highlights(&self.highlights.peek());
        }
    }

    /// The highlights as Markdown: each quote under its heading.
    pub fn highlights_markdown(&self, tab: &Tab, only: Option<NoteColor>) -> String {
        let lang = self.lang();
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
            "# {}\n\n{}\n",
            fill(T::HighlightsOf.get(lang), &[("title", &title)]),
            tab.name()
        );
        let mut current: Option<Option<String>> = None;
        for p in self.placed_highlights(tab) {
            if only.is_some_and(|c| c != p.note.color) {
                continue;
            }
            if current.as_ref() != Some(&p.section) {
                let h = p
                    .section
                    .as_ref()
                    .and_then(|id| toc.iter().find(|e| &e.id == id))
                    .map(|e| e.text.clone())
                    .unwrap_or_else(|| T::NotesBeforeFirst.get(lang).to_string());
                out.push_str(&format!("\n## {h}\n\n"));
                current = Some(p.section.clone());
            }
            if let Some(q) = &p.note.quote {
                out.push_str(&format!("> {}\n\n", q.exact));
            }
        }
        out
    }

    /// Saves the highlights summary, asking where.
    pub fn export_highlights(self, only: Option<NoteColor>) {
        let Some(tab) = self.active_tab() else { return };
        let lang = self.lang();
        let text = self.highlights_markdown(&tab, only);
        let stem = tab
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "document".into());
        let dir = tab.path.parent().map(|p| p.to_path_buf());
        spawn_forever(async move {
            let mut dialog = rfd::AsyncFileDialog::new()
                .set_file_name(format!("{stem}-highlights.md"))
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
}
