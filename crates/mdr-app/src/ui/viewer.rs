//! The document: toolbar, reading progress, rendered Markdown and find bar.

use super::Icon;
use super::changes::{ChangeRail, ChangesBanner};
use super::notes::{NoteAddControls, NotesBanner, NotesMargin};
use crate::bridge::BridgeCmd;
use crate::commands::{self, Cmd};
use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::i18n::fill;
use mdr_core::{T, escape_html};

#[component]
pub fn Viewer() -> Element {
    let app = use_context::<AppState>();

    // Tell the bridge when a new rendering is on screen.
    let shown = use_memo(move || app.active_tab().map(|t| (t.id, t.generation)));
    use_effect(move || {
        let Some((id, generation)) = shown() else {
            return;
        };
        app.stop_speech();
        let (mermaid, wants_anchor, blocks) = {
            let tabs = app.tabs.peek();
            let Some(tab) = tabs.iter().find(|t| t.id == id) else {
                return;
            };
            (
                tab.loaded.as_ref().is_some_and(|l| l.rendered.has_mermaid),
                tab.loaded.is_some() && tab.anchor.is_some(),
                tab.loaded
                    .as_ref()
                    .map(|l| l.rendered.blocks.iter().map(|b| b.pos.clone()).collect())
                    .unwrap_or_default(),
            )
        };
        // Only write when there is an anchor to consume, to avoid needless re-renders.
        let anchor = if wants_anchor {
            let mut tabs = app.tabs;
            tabs.write()
                .iter_mut()
                .find(|t| t.id == id)
                .and_then(|t| t.anchor.take())
        } else {
            None
        };
        let scroll = app.views.peek().get(&id).map(|v| v.top).unwrap_or(0.0);
        // Block anchors (`#^…`) are found here, not by the page.
        let (anchor, block_anchor) = match anchor {
            Some(a) if a.starts_with('^') => (None, Some(a)),
            other => (other, None),
        };
        app.send(BridgeCmd::Rendered {
            scroll,
            mermaid,
            anchor,
            version: format!("{id}-{generation}"),
            blocks,
            tasks: app.settings.peek().edit_tasks,
            table_labels: crate::bridge::TableLabels::new(app.lang()),
        });
        app.send_changes();
        app.send_highlights();
        if let (Some(a), Some(tab)) = (block_anchor, app.active_tab()) {
            app.go_to_anchor(&tab, &a);
        }
        if let Some(line) = *app.pending_line.peek() {
            let mut pl = app.pending_line;
            pl.set(None);
            app.send(BridgeCmd::ScrollToLine { line });
        }
        if let Some(note) = *app.note_scroll.peek() {
            let mut ns = app.note_scroll;
            ns.set(None);
            app.send(BridgeCmd::ScrollToNote { id: note });
        }
        let find = app.find.peek().clone();
        if find.open && !find.query.is_empty() {
            app.send(BridgeCmd::Find {
                query: find.query,
                step: 0,
            });
        }
    });

    // Changes marked or cleared without a new rendering (mark as read, only changes).
    use_effect(move || {
        let path = app.active_tab().map(|t| t.path);
        let view = path.and_then(|p| app.changes.read().get(&p).cloned());
        let _ = (view, app.only_changes.read());
        app.send_changes();
    });

    let Some(tab) = app.active_tab() else {
        return rsx! {};
    };
    let focus = *app.focus_mode.read();
    let progress = app
        .views
        .read()
        .get(&tab.id)
        .map(|v| v.progress)
        .unwrap_or(0.0);
    let find_open = app.find.read().open;
    let aids_open = *app.aids_open.read();
    let speaking = app.speech.read().is_some();
    let main_width = app
        .side
        .read()
        .as_ref()
        .map(|s| format!("flex: 0 0 {}%", s.ratio))
        .unwrap_or_default();
    let side_menu = *app.side_menu.read();
    let has_side = app.side.read().is_some();
    let history_open = app
        .history
        .read()
        .as_ref()
        .is_some_and(|h| h.path == tab.path);
    let find_revision = app.find.read().revision;
    let note_count = app.notes.read().count(&tab.path);
    let notes_shown = app.notes_shown();
    let notes_label = match commands::key_label(Cmd::NewNote) {
        Some(k) if note_count == 0 => format!("{} ({k})", app.t(T::NewNote)),
        _ => app.t(T::CmdToggleNotes).to_string(),
    };
    let notes_text = if note_count == 1 {
        app.t(T::NotesOne).to_string()
    } else {
        fill(app.t(T::NotesCount), &[("n", &note_count)])
    };
    let moving = app.note_moving.read().is_some();
    let crumbs = breadcrumbs(&app, &tab.path);
    let name = tab.name();
    let html = tab
        .loaded
        .as_ref()
        .map(|l| with_meta(&l.rendered.html, &l.rendered.front_matter));
    let generation = format!("{}-{}", tab.id, tab.generation);

    rsx! {
        main { class: if history_open { "main with-history" } else { "main" },
            div { class: "toolbar",
                div { class: "crumbs", title: "{tab.path.display()}",
                    for c in crumbs {
                        span { "{c}" }
                        span { class: "sep", "/" }
                    }
                    span { class: "cur", "{name}" }
                }
                div { class: "spacer" }
                button {
                    class: if notes_shown { "notes-btn on" } else { "notes-btn" },
                    title: "{notes_label}",
                    "aria-pressed": if notes_shown { "true" } else { "false" },
                    onclick: move |_| commands::run(app, Cmd::ToggleNotes),
                    Icon { name: "note" }
                    if note_count > 0 {
                        span { "{notes_text}" }
                    }
                }
                button {
                    class: if speaking { "ib on" } else { "ib" },
                    title: app.t(T::CmdReadAloud),
                    "aria-label": app.t(T::CmdReadAloud),
                    "aria-pressed": "{speaking}",
                    onclick: move |_| commands::run(app, Cmd::ReadAloud),
                    Icon { name: "volume" }
                }
                button {
                    class: if aids_open { "ib aa on" } else { "ib aa" },
                    title: app.t(T::ReadingAids),
                    "aria-label": app.t(T::ReadingAids),
                    "aria-expanded": "{aids_open}",
                    onclick: move |_| {
                        let mut o = app.aids_open;
                        o.set(!aids_open);
                    },
                    "Aa"
                }
                button {
                    class: if find_open { "ib on" } else { "ib" },
                    title: app.t(T::FindInDocument),
                    "aria-label": app.t(T::FindInDocument),
                    onclick: move |_| {
                        if app.find.peek().open { commands::close_find(app) } else { commands::run(app, Cmd::Find) }
                    },
                    Icon { name: "search" }
                }
                button {
                    class: "ib",
                    title: app.t(T::CmdExportHtml),
                    "aria-label": app.t(T::CmdExportHtml),
                    onclick: move |_| commands::run(app, Cmd::ExportHtml),
                    Icon { name: "download" }
                }
                div { class: "menu-wrap",
                    button {
                        class: if has_side { "ib on" } else { "ib" },
                        title: app.t(T::OpenBeside),
                        "aria-label": app.t(T::OpenBeside),
                        "aria-expanded": "{side_menu}",
                        onclick: move |_| {
                            if app.side.peek().is_some() {
                                app.close_side();
                            } else {
                                let mut m = app.side_menu;
                                m.set(!side_menu);
                            }
                        },
                        Icon { name: "columns" }
                    }
                    if side_menu {
                        SideMenu {}
                    }
                }
                button {
                    class: if history_open { "ib on" } else { "ib" },
                    title: app.t(T::CmdHistory),
                    "aria-label": app.t(T::CmdHistory),
                    "aria-pressed": "{history_open}",
                    onclick: move |_| commands::run(app, Cmd::History),
                    Icon { name: "history" }
                }
                button {
                    class: "ib",
                    title: app.t(T::CmdPresent),
                    "aria-label": app.t(T::CmdPresent),
                    onclick: move |_| commands::run(app, Cmd::Present),
                    Icon { name: "slides" }
                }
                button {
                    class: "ib",
                    title: app.t(T::CmdPrint),
                    "aria-label": app.t(T::CmdPrint),
                    onclick: move |_| commands::run(app, Cmd::Print),
                    Icon { name: "printer" }
                }
                button {
                    class: "ib",
                    title: app.t(T::FocusMode),
                    "aria-label": app.t(T::FocusMode),
                    onclick: move |_| commands::run(app, Cmd::FocusMode),
                    Icon { name: "focus" }
                }
            }
            div { class: "progress",
                div { style: "width: {progress * 100.0:.1}%" }
            }
            if focus {
                button {
                    class: "ib focus-exit",
                    title: app.t(T::ExitFocusMode),
                    "aria-label": app.t(T::ExitFocusMode),
                    onclick: move |_| {
                        let mut f = app.focus_mode;
                        f.set(false);
                    },
                    Icon { name: "minimize" }
                }
            }
            if find_open {
                FindBar { key: "{find_revision}" }
            }
            div { class: "split",
            div { class: "scroller", key: "{tab.id}", style: "{main_width}",
                if let Some(err) = tab.error.clone() {
                    div { class: "doc-error",
                        h2 { "{name}" }
                        p { "{err}" }
                        button { class: "btn", onclick: move |_| app.reload_active(), {app.t(T::CmdReload)} }
                    }
                } else if let Some(html) = html {
                    ChangesBanner {}
                    NotesBanner {}
                    div { class: if notes_shown { "doc-wrap with-notes" } else { "doc-wrap" },
                        article {
                            class: "markdown-body",
                            "data-gen": "{generation}",
                            dangerous_inner_html: "{html}",
                        }
                        if notes_shown {
                            NotesMargin {}
                        }
                        NoteAddControls {}
                    }
                }
            }
            SidePane {}
            }
            ChangeRail {}
            super::aids::ReadingRuler {}
            if aids_open {
                super::aids::AidsPopover {}
            }
            LinkPreview {}
            super::notes::BlockLinkPopover {}
            super::notes::HighlightPopover {}
            super::speech::SpeechPlayer {}
            super::present::PresentControls {}
            if history_open {
                super::history::HistoryPanel {}
            }
            if moving {
                div { class: "pick-hint", role: "status",
                    {app.t(T::NotePickHint)}
                    button { class: "btn", onclick: move |_| app.cancel_moving_note(), {app.t(T::Cancel)} }
                }
            }
        }
    }
}

/// Folders between the open folder (or home) and the file.
fn breadcrumbs(app: &AppState, path: &std::path::Path) -> Vec<String> {
    let parent = path.parent().unwrap_or(path);
    if let Some(root) = app.folder.read().as_ref().map(|f| f.tree.root.clone())
        && let Ok(rel) = parent.strip_prefix(&root)
    {
        let mut v = vec![mdr_core::document::file_name(&root)];
        v.extend(
            rel.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned()),
        );
        return v;
    }
    vec![super::sidebar::short_path(parent)]
}

/// Front matter (other than the title) as a line under the first heading.
fn with_meta(html: &str, front_matter: &[(String, String)]) -> String {
    let items: Vec<String> = front_matter
        .iter()
        .filter(|(k, _)| !k.eq_ignore_ascii_case("title"))
        .take(6)
        .map(|(k, v)| format!("<span><b>{}</b> {}</span>", escape_html(k), escape_html(v)))
        .collect();
    if items.is_empty() {
        return html.to_string();
    }
    let card = format!("<p class=\"meta-card\">{}</p>", items.join(""));
    match html.find("</h1>") {
        Some(i) if html[..i].matches("<h").count() == 1 => {
            format!("{}{}{}", &html[..i + 5], card, &html[i + 5..])
        }
        _ => format!("{card}{html}"),
    }
}

/// The menu of documents that can be shown beside the active one.
#[component]
fn SideMenu() -> Element {
    let app = use_context::<AppState>();
    let active = app.active_tab().map(|t| t.path);
    let others: Vec<std::path::PathBuf> = app
        .tabs
        .read()
        .iter()
        .map(|t| t.path.clone())
        .filter(|p| Some(p) != active.as_ref())
        .collect();
    let close = move || {
        let mut m = app.side_menu;
        m.set(false);
    };
    rsx! {
        div { class: "aids-scrim", onclick: move |_| close() }
        div { class: "side-menu", role: "menu",
            div { class: "sm-title", {app.t(T::OpenBeside)} }
            for p in others {
                {
                    let name = mdr_core::document::file_name(&p);
                    let path = p.clone();
                    rsx! {
                        button { key: "{p.display()}", role: "menuitem", onclick: move |_| { close(); app.open_beside(path.clone()); }, Icon { name: "file" } "{name}" }
                    }
                }
            }
            button {
                role: "menuitem",
                onclick: move |_| {
                    close();
                    spawn(async move {
                        if let Some(f) = rfd::AsyncFileDialog::new()
                            .add_filter("Markdown", mdr_core::document::MARKDOWN_EXTENSIONS)
                            .pick_file()
                            .await
                        {
                            app.open_beside(f.path().to_path_buf());
                        }
                    });
                },
                Icon { name: "folder" }
                {app.t(T::OtherFile)}
            }
            small { {app.t(T::BesideHint)} }
        }
    }
}

/// The second document.
#[component]
fn SidePane() -> Element {
    let app = use_context::<AppState>();
    // Tell the page when the side document changes, so it draws diagrams and scrolls in step.
    let generation = use_memo(move || app.side.read().as_ref().map(|s| (s.generation, s.sync)));
    use_effect(move || {
        let g = generation();
        app.send_side();
        if let Some((generation, _)) = g
            && generation > 0
        {
            let mermaid = app
                .side
                .peek()
                .as_ref()
                .and_then(|s| s.loaded.as_ref().map(|l| l.rendered.has_mermaid))
                .unwrap_or(false);
            app.send(BridgeCmd::SideRendered { mermaid });
        }
    });
    let Some(side) = app.side.read().clone() else {
        return rsx! {};
    };
    let name = mdr_core::document::file_name(&side.path);
    let ratios = [50u8, 60, 40];
    rsx! {
        div { class: "side-divider", role: "separator", "aria-valuenow": "{side.ratio}" }
        section { class: "side-pane",
            div { class: "side-head",
                Icon { name: "file" }
                b { title: "{side.path.display()}", "{name}" }
                div { class: "spacer" }
                label { class: "check", title: app.t(T::SyncScrollHelp),
                    input {
                        r#type: "checkbox",
                        checked: side.sync,
                        onchange: move |e| app.set_side(|s| s.sync = e.checked()),
                    }
                    {app.t(T::SyncScroll)}
                }
                div { class: "ratios",
                    for r in ratios {
                        button {
                            key: "{r}",
                            class: if side.ratio == r { "on" } else { "" },
                            onclick: move |_| app.set_side(|s| s.ratio = r),
                            "{r}/{100 - r}"
                        }
                    }
                }
                button { class: "ib sm", title: app.t(T::SwapSides), "aria-label": app.t(T::SwapSides), onclick: move |_| app.swap_side(), Icon { name: "swap" } }
                button { class: "ib sm", title: app.t(T::CloseSide), "aria-label": app.t(T::CloseSide), onclick: move |_| app.close_side(), Icon { name: "x" } }
            }
            div { class: "side-scroller",
                if let Some(err) = side.error.clone() {
                    div { class: "doc-error", p { "{err}" } }
                } else if let Some(l) = side.loaded.as_ref() {
                    article { class: "markdown-body", dangerous_inner_html: "{l.rendered.html}" }
                }
            }
        }
    }
}

/// HTML that `mdr_core::render` produced (and sanitized), shown elsewhere than the document.
#[component]
pub fn SanitizedHtml(html: String) -> Element {
    rsx! { div { class: "sanitized", dangerous_inner_html: "{html}" } }
}

/// The linked document's start (or section), while the pointer rests on a link to it.
#[component]
fn LinkPreview() -> Element {
    let app = use_context::<AppState>();
    let Some(p) = app.preview.read().clone() else {
        return rsx! {};
    };
    let style = if p.above {
        format!(
            "left: min({:.0}px, calc(100vw - 460px)); top: {:.0}px; transform: translateY(calc(-100% - 8px))",
            p.x, p.y
        )
    } else {
        format!(
            "left: min({:.0}px, calc(100vw - 460px)); top: {:.0}px",
            p.x,
            p.y + 8.0
        )
    };
    let hint = app.t(T::PreviewHint);
    rsx! {
        div { class: "link-preview", style, role: "tooltip",
            div { class: "lp-head",
                Icon { name: "file" }
                span { class: "name", "{p.name}" }
                if let Some(a) = p.anchor.as_ref() {
                    span { class: "anchor", "# {a}" }
                }
            }
            div { class: "markdown-body lp-body", dangerous_inner_html: "{p.html}" }
            div { class: "lp-foot", "{hint}" }
        }
    }
}

#[component]
fn FindBar() -> Element {
    let app = use_context::<AppState>();
    let find = app.find.read().clone();
    let count = if find.query.is_empty() {
        String::new()
    } else if find.total == 0 {
        app.t(T::FindNone).to_string()
    } else {
        format!("{}/{}", find.current, find.total)
    };
    rsx! {
        div { class: "findbar", role: "search",
            input {
                "aria-label": app.t(T::FindPlaceholder),
                placeholder: app.t(T::FindPlaceholder),
                // The box owns its text while typing; see `Find::revision`.
                initial_value: "{find.query}",
                spellcheck: "false",
                onmounted: move |e| async move {
                    let _ = e.set_focus(true).await;
                },
                oninput: move |e| {
                    let q = e.value();
                    let mut f = app.find;
                    f.write().query = q.clone();
                    if q.is_empty() {
                        app.send(BridgeCmd::FindClear);
                        let mut w = f.write();
                        w.total = 0;
                        w.current = 0;
                    } else {
                        app.send(BridgeCmd::Find { query: q, step: 0 });
                    }
                },
                onkeydown: move |e| {
                    if e.key() == Key::Enter {
                        e.prevent_default();
                        let q = app.find.peek().query.clone();
                        let step = if e.modifiers().shift() { -1 } else { 1 };
                        app.send(BridgeCmd::Find { query: q, step });
                    }
                },
            }
            span { class: "count", "aria-live": "polite", "{count}" }
            button {
                class: "ib sm",
                title: app.t(T::FindPrev),
                "aria-label": app.t(T::FindPrev),
                onclick: move |_| commands::run(app, Cmd::FindPrev),
                Icon { name: "chevron-up" }
            }
            button {
                class: "ib sm",
                title: app.t(T::FindNext),
                "aria-label": app.t(T::FindNext),
                onclick: move |_| commands::run(app, Cmd::FindNext),
                Icon { name: "chevron-down" }
            }
            button {
                class: "ib sm",
                title: app.t(T::FindClose),
                "aria-label": app.t(T::FindClose),
                onclick: move |_| commands::close_find(app),
                Icon { name: "x" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_front_matter_under_the_title() {
        let fm = vec![
            ("title".to_string(), "X".to_string()),
            ("tags".to_string(), "a, <b>".to_string()),
        ];
        let out = with_meta("<h1 id=\"x\">X</h1><p>body</p>", &fm);
        assert_eq!(
            out,
            "<h1 id=\"x\">X</h1><p class=\"meta-card\"><span><b>tags</b> a, &lt;b&gt;</span></p><p>body</p>"
        );
        assert_eq!(with_meta("<p>a</p>", &fm[..1]), "<p>a</p>");
        assert!(with_meta("<p>a</p>", &fm).starts_with("<p class=\"meta-card\">"));
    }
}
