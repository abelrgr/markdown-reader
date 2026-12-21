//! Sticky notes beside the document: each next to its block, the notice shown when the file
//! changed, and the controls the bridge script places for adding notes.
//!
//! Rust renders the notes in document order; `assets/bridge.js` sets each one's height on the page
//! (next to its block), draws the numbered pins and highlights quoted text.

use super::Icon;
use crate::bridge::BridgeCmd;
use crate::notes::Placed;
use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::T;
use mdr_core::i18n::fill;
use mdr_core::notes::{NoteColor, Placement};
use mdr_core::render::BlockKind;
use std::path::PathBuf;

fn kind_label(kind: BlockKind) -> T {
    match kind {
        BlockKind::Heading => T::KindHeading,
        BlockKind::Paragraph => T::KindParagraph,
        BlockKind::Item => T::KindItem,
        BlockKind::Code => T::KindCode,
        BlockKind::Math => T::KindMath,
        BlockKind::Diagram => T::KindDiagram,
        BlockKind::Table => T::KindTable,
        BlockKind::Image => T::KindImage,
    }
}

fn color_label(c: NoteColor) -> T {
    match c {
        NoteColor::Yellow => T::ColorYellow,
        NoteColor::Pink => T::ColorPink,
        NoteColor::Green => T::ColorGreen,
        NoteColor::Blue => T::ColorBlue,
    }
}

fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max).collect();
        t.push('…');
        t
    }
}

/// What a note is attached to, as its card's first line.
fn anchor_label(app: &AppState, p: &Placed, toc: &[mdr_core::render::TocEntry]) -> String {
    if let Some(q) = &p.note.quote {
        return format!("{} · «{}»", app.t(T::KindText), short(&q.exact, 40));
    }
    let Some(b) = &p.note.block else {
        return app.t(T::Notes).to_string();
    };
    let kind = app.t(kind_label(b.kind));
    let place = if b.kind == BlockKind::Heading {
        None
    } else {
        p.section
            .as_ref()
            .or(b.section.as_ref())
            .and_then(|id| toc.iter().find(|e| &e.id == id))
            .map(|e| e.text.clone())
    };
    match place {
        Some(section) => format!("{kind} · {}", short(&section, 36)),
        None => kind.to_string(),
    }
}

/// The notes column beside the document.
#[component]
pub fn NotesMargin() -> Element {
    let app = use_context::<AppState>();
    let Some(tab) = app.active_tab() else {
        return rsx! {};
    };
    let placed = app.placed_notes(&tab);
    let toc = tab
        .loaded
        .as_ref()
        .map(|l| l.rendered.toc.clone())
        .unwrap_or_default();
    let moved = app
        .notes_review
        .read()
        .get(&tab.path)
        .map(|r| r.moved.clone())
        .unwrap_or_default();

    // Ask the script to place them again whenever what is shown changes.
    let signature: Vec<(u64, Option<String>, usize, &'static str)> = placed
        .iter()
        .map(|p| (p.note.id, p.pos.clone(), p.num, p.note.color.name()))
        .collect();
    let mut last = use_signal(Vec::new);
    if *last.peek() != signature {
        last.set(signature);
    }
    use_effect(move || {
        let _ = last.read();
        app.send(BridgeCmd::Notes);
    });

    let (on_page, lost): (Vec<Placed>, Vec<Placed>) = placed
        .into_iter()
        .partition(|p| p.placement.block().is_some());
    let lost_title = fill(app.t(T::NotesLost), &[("n", &lost.len())]);

    rsx! {
        aside { class: "notes-margin", "aria-label": app.t(T::Notes),
            for p in on_page {
                NoteCard {
                    key: "{p.note.id}",
                    path: tab.path.clone(),
                    label: anchor_label(&app, &p, &toc),
                    moved: moved.contains(&p.note.id),
                    placed: p,
                }
            }
            if !lost.is_empty() {
                section { class: "notes-lost", "aria-label": "{lost_title}",
                    div { class: "notes-lost-title", "{lost_title}" }
                    for p in lost {
                        NoteCard {
                            key: "{p.note.id}",
                            path: tab.path.clone(),
                            label: anchor_label(&app, &p, &toc),
                            moved: false,
                            placed: p,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NoteCard(path: PathBuf, placed: Placed, label: String, moved: bool) -> Element {
    let app = use_context::<AppState>();
    let mut confirm = use_signal(|| false);
    let note = placed.note.clone();
    let id = note.id;
    let when = super::welcome::when(note.updated, app.lang());
    let (p_input, p_color, p_delete) = (path.clone(), path.clone(), path);
    let empty = note.text.trim().is_empty();
    // The text box owns its text while it is on screen: writing the value back on every keystroke
    // races with fast typing and drops characters.
    let initial = use_hook(|| note.text.clone());
    let changed = matches!(placed.placement, Placement::Changed(_));
    let lost = placed.placement == Placement::Lost;
    let excerpt = note
        .block
        .as_ref()
        .map(|b| short(&b.excerpt, 90))
        .unwrap_or_default();
    let mut class = format!("anote note-{}", note.color.name());
    if changed {
        class.push_str(" stale");
    }
    let num = if placed.num > 0 {
        placed.num.to_string()
    } else {
        "·".to_string()
    };
    let exact = note
        .quote
        .as_ref()
        .map(|q| q.exact.clone())
        .unwrap_or_default();
    let prefix = note
        .quote
        .as_ref()
        .map(|q| q.prefix.clone())
        .unwrap_or_default();
    let pos = placed.pos.clone().unwrap_or_default();
    let go_pos = pos.clone();

    rsx! {
        div {
            class: "{class}",
            "data-note": "{id}",
            "data-pos": "{pos}",
            "data-num": "{placed.num}",
            "data-color": "{note.color.name()}",
            "data-exact": "{exact}",
            "data-prefix": "{prefix}",
            div { class: "anote-top",
                span { class: "num", "{num}" }
                if placed.pos.is_some() {
                    button {
                        class: "anote-label",
                        title: app.t(T::NoteGoTo),
                        onclick: move |_| app.send(BridgeCmd::ScrollToBlock { pos: go_pos.clone() }),
                        "{label}"
                    }
                } else {
                    span { class: "anote-label", "{label}" }
                }
            }
            textarea {
                class: "note-text",
                initial_value: "{initial}",
                placeholder: app.t(T::NotePlaceholder),
                "aria-label": app.t(T::Notes),
                onmounted: move |e| async move {
                    let wanted = *app.note_focus.peek();
                    if wanted == Some(id) {
                        let mut f = app.note_focus;
                        f.set(None);
                        let _ = e.set_focus(true).await;
                    }
                },
                oninput: move |e| app.set_note_text(&p_input, id, &e.value()),
                onblur: move |_| app.flush_notes(),
            }
            if changed {
                div { class: "anote-review",
                    strong { {app.t(T::NoteChanged)} }
                    " "
                    {app.t(T::NoteBefore)}
                    " "
                    span { class: "before", "{excerpt}" }
                    div { class: "anote-actions",
                        button { class: "nbtn", onclick: move |_| app.keep_note(id), {app.t(T::NoteStillValid)} }
                        button { class: "nbtn quiet", onclick: move |_| app.start_moving_note(id), {app.t(T::NoteMove)} }
                    }
                }
            }
            if lost {
                div { class: "anote-review",
                    {app.t(T::NoteLostDetail)}
                    if !excerpt.is_empty() {
                        " "
                        {app.t(T::NoteBefore)}
                        " "
                        span { class: "before", "{excerpt}" }
                    }
                    div { class: "anote-actions",
                        button { class: "nbtn", onclick: move |_| app.start_moving_note(id), {app.t(T::NotePlaceElsewhere)} }
                    }
                }
            }
            div { class: "note-foot",
                span { class: "when", "{when}" }
                if moved {
                    span { class: "tag", {app.t(T::NoteMovedTag)} }
                }
                div { class: "dots", role: "group", "aria-label": app.t(T::NoteColor),
                    for c in NoteColor::ALL {
                        {
                            let p = p_color.clone();
                            rsx! {
                                button {
                                    key: "{c.name()}",
                                    class: "dot note-{c.name()}",
                                    title: app.t(color_label(c)),
                                    "aria-label": app.t(color_label(c)),
                                    "aria-pressed": if c == note.color { "true" } else { "false" },
                                    onclick: move |_| app.set_note_color(&p, id, c),
                                }
                            }
                        }
                    }
                }
                if confirm() {
                    {
                        let p = p_delete.clone();
                        rsx! {
                            button {
                                class: "note-confirm",
                                onmouseleave: move |_| confirm.set(false),
                                onclick: move |_| app.remove_note(&p, id),
                                {app.t(T::NoteDeleteConfirm)}
                            }
                        }
                    }
                } else {
                    button {
                        class: "ib sm",
                        title: app.t(T::NoteDelete),
                        "aria-label": app.t(T::NoteDelete),
                        onclick: move |_| {
                            if empty {
                                app.remove_note(&p_delete, id);
                            } else {
                                confirm.set(true);
                            }
                        },
                        Icon { name: "trash" }
                    }
                }
            }
        }
    }
}

/// The notice shown when the file changed since its notes were placed.
#[component]
pub fn NotesBanner() -> Element {
    let app = use_context::<AppState>();
    let Some(tab) = app.active_tab() else {
        return rsx! {};
    };
    let review = app.notes_review.read().get(&tab.path).cloned();
    let Some(review) = review.filter(|r| !r.dismissed) else {
        return rsx! {};
    };
    let placed = app.placed_notes(&tab);
    let changed = placed
        .iter()
        .filter(|p| matches!(p.placement, Placement::Changed(_)))
        .count();
    let lost = placed
        .iter()
        .filter(|p| p.placement == Placement::Lost)
        .count();
    let moved = review.moved.len();
    if moved + changed + lost == 0 {
        return rsx! {};
    }
    let mut parts = Vec::new();
    for (n, key) in [
        (review.in_place, T::NotesInPlace),
        (moved, T::NotesMovedN),
        (changed, T::NotesChangedN),
        (lost, T::NotesLostN),
    ] {
        if n > 0 {
            parts.push(fill(app.t(key), &[("n", &n)]));
        }
    }
    let detail = parts.join(" · ");
    let first = placed
        .iter()
        .find(|p| !matches!(p.placement, Placement::Exact(_)))
        .map(|p| p.note.id);
    let path = tab.path.clone();

    rsx! {
        div { class: "notes-banner", role: "status",
            Icon { name: "alert" }
            div { class: "text",
                strong { {app.t(T::NotesChangedTitle)} }
                br {}
                "{detail}. "
                {app.t(T::NotesKept)}
            }
            if let Some(id) = first {
                button {
                    class: "btn",
                    onclick: move |_| {
                        if !app.settings.peek().notes_visible {
                            app.update_settings(|s| s.notes_visible = true);
                        }
                        app.send(BridgeCmd::ScrollToNote { id });
                    },
                    {app.t(T::NotesReview)}
                }
            }
            button { class: "btn", onclick: move |_| app.dismiss_note_review(path.clone()), {app.t(T::NotesDismiss)} }
        }
    }
}

/// The pins layer, the "+" next to the block under the pointer and the bar over selected text.
/// They start empty or hidden; the bridge script fills, shows and places them, and handles the
/// clicks of the last two.
#[component]
pub fn NoteAddControls() -> Element {
    let app = use_context::<AppState>();
    let shortcut = crate::commands::key_label(crate::commands::Cmd::NewNote).unwrap_or_default();
    rsx! {
        div { class: "note-pins", "aria-hidden": "true" }
        div { class: "block-add", hidden: true,
            button {
                class: "ba-link",
                title: app.t(T::CopyBlockLink),
                "aria-label": app.t(T::CopyBlockLink),
                Icon { name: "link" }
            }
            button {
                class: "ba-note",
                title: app.t(T::AddNoteToBlock),
                "aria-label": app.t(T::AddNoteToBlock),
                Icon { name: "plus" }
            }
        }
        div { class: "sel-bar", hidden: true, role: "toolbar",
            span { class: "sb-hl", {app.t(T::Highlight)} }
            for c in mdr_core::notes::NoteColor::ALL {
                button {
                    key: "{c.name()}",
                    class: "sb-sw note-{c.name()}",
                    "data-act": "hl",
                    "data-color": "{c.name()}",
                    title: app.t(color_label(c)),
                    "aria-label": app.t(color_label(c)),
                }
            }
            i { class: "sb-sep" }
            button { "data-act": "note", Icon { name: "note" } {app.t(T::AddNote)} }
            button { "data-act": "copy", {app.t(T::Copy)} }
            kbd { "{shortcut}" }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ExportFormat {
    Markdown,
    Pdf,
}

/// Exporting the active document's notes: a Markdown summary or a printout with them beside
/// their blocks.
#[component]
pub fn ExportNotesDialog() -> Element {
    let mut app = use_context::<AppState>();
    let mut format = use_signal(|| ExportFormat::Markdown);
    let Some(tab) = app.active_tab() else {
        return rsx! {};
    };
    let placed = app.placed_notes(&tab);
    let lost = placed
        .iter()
        .filter(|p| p.placement.block().is_none())
        .count();
    let title = fill(app.t(T::ExportNotesOf), &[("name", &tab.name())]);
    let sub = fill(
        app.t(T::ExportNotesSub),
        &[("n", &placed.len()), ("lost", &lost)],
    );
    let out_name = match format() {
        ExportFormat::Markdown => crate::notes::notes_file_name(&tab.path),
        ExportFormat::Pdf => tab
            .path
            .file_stem()
            .map(|s| format!("{}.pdf", s.to_string_lossy()))
            .unwrap_or_default(),
    };
    let options = [
        (
            ExportFormat::Markdown,
            T::ExportMarkdown,
            T::ExportMarkdownHint,
            "file",
        ),
        (ExportFormat::Pdf, T::ExportPdf, T::ExportPdfHint, "printer"),
    ];
    rsx! {
        div { class: "scrim", onclick: move |_| app.overlay.set(crate::state::Overlay::None) }
        div { class: "dialog export-notes", role: "dialog", "aria-label": "{title}",
            div { class: "ed-head",
                h2 { "{title}" }
                p { "{sub}" }
            }
            div { class: "ed-options", role: "radiogroup",
                for (f, label, hint, icon) in options {
                    button {
                        key: "{label:?}",
                        role: "radio",
                        class: if format() == f { "ed-opt on" } else { "ed-opt" },
                        "aria-checked": "{format() == f}",
                        onclick: move |_| format.set(f),
                        span { class: "ico", Icon { name: icon } }
                        span { class: "txt",
                            b { {app.t(label)} }
                            small { {app.t(hint)} }
                        }
                    }
                }
            }
            div { class: "ed-foot",
                span { class: "saved-as", {app.t(T::SavedAs)} " " b { "{out_name}" } }
                button { class: "btn", onclick: move |_| app.overlay.set(crate::state::Overlay::None), {app.t(T::Cancel)} }
                button {
                    class: "btn primary",
                    disabled: placed.is_empty(),
                    onclick: move |_| {
                        app.overlay.set(crate::state::Overlay::None);
                        match format() {
                            ExportFormat::Markdown => app.export_notes_markdown(),
                            ExportFormat::Pdf => app.print_with_notes(),
                        }
                    },
                    {app.t(T::ExportAction)}
                }
            }
        }
    }
}

/// "Copy a link to this block": the formats and the text to copy.
#[component]
pub fn BlockLinkPopover() -> Element {
    let mut app = use_context::<AppState>();
    let mut format = use_signal(|| crate::links::LinkFormat::Wiki);
    let Some(pop) = app.block_link.read().clone() else {
        return rsx! {};
    };
    let Some((text, anchor, own)) = app.block_link_text(&pop.pos, format()) else {
        return rsx! {};
    };
    let formats = [
        (crate::links::LinkFormat::Wiki, T::LinkWiki),
        (crate::links::LinkFormat::Markdown, T::LinkMarkdown),
        (crate::links::LinkFormat::Path, T::LinkPath),
    ];
    let style = format!(
        "left: min({:.0}px, calc(100vw - 440px)); top: {:.0}px",
        pop.x - 300.0,
        pop.y + 8.0
    );
    let pos = pop.pos.clone();
    rsx! {
        div { class: "aids-scrim", onclick: move |_| app.block_link.set(None) }
        div { class: "block-link-pop", style, role: "dialog", "aria-label": app.t(T::CopyBlockLink),
            b { {app.t(T::CopyBlockLink)} }
            div { class: "bl-formats", role: "radiogroup",
                for (f, label) in formats {
                    button {
                        key: "{label:?}",
                        role: "radio",
                        class: if format() == f { "on" } else { "" },
                        "aria-checked": "{format() == f}",
                        onclick: move |_| format.set(f),
                        {app.t(label)}
                    }
                }
            }
            div { class: "bl-row",
                code { class: "bl-text", title: "{text}", "{text}" }
                button { class: "btn primary", onclick: move |_| app.copy_block_link(&pos, format()), {app.t(T::Copy)} }
            }
            small { class: "bl-note",
                code { "{anchor}" }
                " · "
                if own { {app.t(T::AnchorOwn)} } else { {app.t(T::AnchorPrint)} }
            }
        }
    }
}

/// What can be done with a highlight that was clicked.
#[component]
pub fn HighlightPopover() -> Element {
    let mut app = use_context::<AppState>();
    let Some(pop) = app.hl_pop.read().clone() else {
        return rsx! {};
    };
    let Some(tab) = app.active_tab() else {
        return rsx! {};
    };
    let current = app
        .highlights
        .read()
        .of(&tab.path)
        .iter()
        .find(|n| n.id == pop.id)
        .map(|n| n.color);
    let Some(current) = current else {
        return rsx! {};
    };
    let id = pop.id;
    let path = tab.path.clone();
    let style = format!(
        "left: min({:.0}px, calc(100vw - 260px)); top: {:.0}px",
        pop.x - 20.0,
        pop.y + 12.0
    );
    rsx! {
        div { class: "aids-scrim", onclick: move |_| app.hl_pop.set(None) }
        div { class: "hl-pop", style, role: "dialog", "aria-label": app.t(T::Highlight),
            div { class: "hl-colors",
                span { {app.t(T::Colour)} }
                for c in NoteColor::ALL {
                    button {
                        key: "{c.name()}",
                        class: if c == current { "sb-sw on note-{c.name()}" } else { "sb-sw note-{c.name()}" },
                        "aria-pressed": "{c == current}",
                        title: app.t(color_label(c)),
                        "aria-label": app.t(color_label(c)),
                        onclick: move |_| app.set_highlight_color(id, c),
                    }
                }
            }
            button { class: "pb", onclick: move |_| app.highlight_to_note(id), Icon { name: "note" } {app.t(T::HighlightToNote)} }
            button { class: "pb", onclick: move |_| app.copy_highlight(id), Icon { name: "copy" } {app.t(T::CopyQuote)} }
            button { class: "pb danger", onclick: move |_| app.remove_highlight(&path, id), Icon { name: "trash" } {app.t(T::RemoveHighlight)} }
        }
    }
}

/// The active document's highlights, under the table of contents.
#[component]
pub fn HighlightsList() -> Element {
    let app = use_context::<AppState>();
    let Some(tab) = app.active_tab() else {
        return rsx! {};
    };
    let all = app.placed_highlights(&tab);
    if all.is_empty() {
        return rsx! {};
    }
    let filter = *app.hl_filter.read();
    let toc = tab
        .loaded
        .as_ref()
        .map(|l| l.rendered.toc.clone())
        .unwrap_or_default();
    let counts: Vec<(NoteColor, usize)> = NoteColor::ALL
        .iter()
        .map(|c| (*c, all.iter().filter(|h| h.note.color == *c).count()))
        .filter(|(_, n)| *n > 0)
        .collect();
    let shown: Vec<_> = all
        .iter()
        .filter(|h| filter.is_none_or(|c| c == h.note.color))
        .cloned()
        .collect();
    let path = tab.path.clone();
    rsx! {
        div { class: "group-label spaced",
            span { "{app.t(T::Highlights)} · {all.len()}" }
            button {
                class: "ib sm",
                title: app.t(T::ExportSummary),
                "aria-label": app.t(T::ExportSummary),
                onclick: move |_| app.export_highlights(*app.hl_filter.peek()),
                Icon { name: "download" }
            }
        }
        div { class: "chips",
            for (c, n) in counts {
                button {
                    key: "{c.name()}",
                    class: if filter == Some(c) { "chip on" } else { "chip" },
                    onclick: move |_| {
                        let mut f = app.hl_filter;
                        f.set(if filter == Some(c) { None } else { Some(c) });
                    },
                    i { class: "sw note-{c.name()}" }
                    "{n}"
                }
            }
        }
        for h in shown {
            {
                let section = h
                    .section
                    .as_ref()
                    .and_then(|id| toc.iter().find(|e| &e.id == id))
                    .map(|e| e.text.clone())
                    .unwrap_or_default();
                let quote = h.note.quote.as_ref().map(|q| q.exact.clone()).unwrap_or_default();
                let pos = h.pos.clone();
                let id = h.note.id;
                let p = path.clone();
                rsx! {
                    div { key: "{id}", class: "hl-item note-{h.note.color.name()}",
                        button {
                            class: "hl-quote",
                            disabled: pos.is_none(),
                            onclick: move |_| {
                                if let Some(pos) = pos.clone() {
                                    app.send(BridgeCmd::ScrollToBlock { pos });
                                }
                            },
                            if !section.is_empty() { small { "{section}" } }
                            span { "{quote}" }
                        }
                        button {
                            class: "ib sm",
                            title: app.t(T::RemoveHighlight),
                            "aria-label": app.t(T::RemoveHighlight),
                            onclick: move |_| app.remove_highlight(&p, id),
                            Icon { name: "x" }
                        }
                    }
                }
            }
        }
    }
}
