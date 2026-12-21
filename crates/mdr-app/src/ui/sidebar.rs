//! Sidebar: table of contents, folder tree and folder search.

use super::Icon;
use crate::bridge::BridgeCmd;
use crate::commands::{self, Cmd};
use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::settings::{Panel, RecentKind};
use mdr_core::tree::TreeNode;
use mdr_core::{T, i18n::fill};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[component]
pub fn Sidebar() -> Element {
    let app = use_context::<AppState>();
    let panel = *app.panel.read();
    let tabs = [
        (Panel::Toc, T::Contents),
        (Panel::Files, T::Files),
        (Panel::Search, T::Search),
    ];
    rsx! {
        aside { class: "sidebar",
            div { class: "segmented", role: "tablist", "aria-label": app.t(T::Panels),
                for (p, label) in tabs {
                    button {
                        key: "{label:?}",
                        role: "tab",
                        class: if panel == p { "on" } else { "" },
                        "aria-selected": "{panel == p}",
                        onclick: move |_| {
                            let mut pn = app.panel;
                            pn.set(p);
                        },
                        {app.t(label)}
                    }
                }
            }
            match panel {
                Panel::Toc => rsx! { TocPanel {} },
                Panel::Files => rsx! { FilesPanel {} },
                Panel::Search => rsx! { SearchPanel {} },
            }
        }
    }
}

#[component]
fn TocPanel() -> Element {
    let app = use_context::<AppState>();
    let Some(tab) = app.active_tab() else {
        return rsx! { div { class: "panel" } };
    };
    let current = app
        .views
        .read()
        .get(&tab.id)
        .map(|v| v.heading.clone())
        .unwrap_or_default();
    let toc = tab
        .loaded
        .as_ref()
        .map(|l| l.rendered.toc.clone())
        .unwrap_or_default();
    let min = toc.iter().map(|t| t.level).min().unwrap_or(1);
    // Colours of the notes under each heading.
    let mut note_dots: std::collections::HashMap<String, Vec<&'static str>> = Default::default();
    if app.settings.read().notes_visible {
        for p in app.placed_notes(&tab) {
            if let Some(section) = p.section {
                let dots = note_dots.entry(section).or_default();
                if dots.len() < 3 {
                    dots.push(p.note.color.name());
                }
            }
        }
    }
    rsx! {
        nav { class: "panel", "aria-label": app.t(T::Contents),
            div { class: "group-label", span { {app.t(T::InThisDocument)} } }
            if toc.is_empty() {
                div { class: "empty", {app.t(T::NoHeadings)} }
            }
            for entry in toc {
                {
                    let pad = 10 + (entry.level - min) as u32 * 14;
                    let on = entry.id == current;
                    let dots = note_dots.get(&entry.id).cloned().unwrap_or_default();
                    let id = entry.id.clone();
                    rsx! {
                        button {
                            key: "{entry.id}",
                            class: if on { "row on" } else { "row" },
                            style: "padding-left: {pad}px",
                            "aria-current": if on { "location" } else { "false" },
                            onclick: move |_| app.send(BridgeCmd::ScrollTo { id: id.clone() }),
                            span { class: "label", "{entry.text}" }
                            for (i, c) in dots.into_iter().enumerate() {
                                span { key: "{i}", class: "toc-dot note-{c}", title: app.t(T::Notes) }
                            }
                        }
                    }
                }
            }
        }
    }
}

struct Row {
    depth: usize,
    name: String,
    path: PathBuf,
    is_dir: bool,
    open: bool,
}

fn visible_rows(nodes: &[TreeNode], expanded: &HashSet<PathBuf>, depth: usize, out: &mut Vec<Row>) {
    for n in nodes {
        let open = n.is_dir() && expanded.contains(&n.path);
        out.push(Row {
            depth,
            name: n.name.clone(),
            path: n.path.clone(),
            is_dir: n.is_dir(),
            open,
        });
        if let (true, Some(children)) = (open, &n.children) {
            visible_rows(children, expanded, depth + 1, out);
        }
    }
}

#[component]
fn FilesPanel() -> Element {
    let app = use_context::<AppState>();
    let folder = app.folder.read().clone();
    let active_path = app.active_tab().map(|t| t.path);
    let recents: Vec<PathBuf> = app
        .recents
        .read()
        .sorted()
        .into_iter()
        .filter(|r| r.kind == RecentKind::File)
        .map(|r| r.path)
        .filter(|p| folder.as_ref().is_none_or(|f| !p.starts_with(&f.tree.root)))
        .take(5)
        .collect();

    let Some(folder) = folder else {
        return rsx! {
            div { class: "panel",
                div { class: "group-label", span { {app.t(T::NoFolder)} } }
                div { class: "empty",
                    {app.t(T::NoFolderHint)}
                    div {
                        button { class: "btn", onclick: move |_| commands::run(app, Cmd::OpenFolder), {app.t(T::OpenFolder)} }
                    }
                }
                RecentList { paths: recents, active: active_path }
            }
        };
    };

    // Show the active document's folders open.
    let mut expanded = folder.expanded.clone();
    if let Some(p) = &active_path {
        let mut cur = p.parent();
        while let Some(dir) = cur {
            if !dir.starts_with(&folder.tree.root) || dir == folder.tree.root {
                break;
            }
            expanded.insert(dir.to_path_buf());
            cur = dir.parent();
        }
    }
    let mut rows = Vec::new();
    visible_rows(&folder.tree.nodes, &expanded, 0, &mut rows);
    let root_name = mdr_core::document::file_name(&folder.tree.root);
    let root_title = folder.tree.root.to_string_lossy().into_owned();

    rsx! {
        div { class: "panel",
            div { class: "group-label", title: "{root_title}",
                span { "{root_name}" }
                button {
                    class: "ib sm",
                    title: app.t(T::ReloadFolder),
                    "aria-label": app.t(T::ReloadFolder),
                    onclick: move |_| app.refresh_folder(),
                    Icon { name: "refresh" }
                }
                button {
                    class: "ib sm",
                    title: app.t(T::CloseFolder),
                    "aria-label": app.t(T::CloseFolder),
                    onclick: move |_| app.close_folder(),
                    Icon { name: "x" }
                }
            }
            for row in rows {
                {
                    let pad = 10 + row.depth * 16;
                    let on = !row.is_dir && active_path.as_deref() == Some(row.path.as_path());
                    let path = row.path.clone();
                    let is_dir = row.is_dir;
                    let icon = if row.is_dir { if row.open { "chevron-down" } else { "chevron-right" } } else { "file" };
                    rsx! {
                        button {
                            key: "{row.path.display()}",
                            class: if on { "row on" } else { "row" },
                            style: "padding-left: {pad}px",
                            title: "{row.name}",
                            "aria-expanded": if is_dir { if row.open { "true" } else { "false" } } else { "" },
                            onclick: move |_| {
                                if is_dir {
                                    app.toggle_dir(path.clone());
                                } else {
                                    app.open(path.clone(), None);
                                }
                            },
                            span { class: "ico", Icon { name: icon } }
                            span { class: "label", "{row.name}" }
                        }
                    }
                }
            }
            if folder.tree.truncated {
                div { class: "empty", {app.t(T::FolderTruncated)} }
            }
            RecentList { paths: recents, active: active_path }
        }
    }
}

#[component]
fn RecentList(paths: Vec<PathBuf>, active: Option<PathBuf>) -> Element {
    let app = use_context::<AppState>();
    if paths.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "group-label spaced", span { {app.t(T::Recent)} } }
        for p in paths {
            {
                let on = active.as_deref() == Some(p.as_path());
                let label = short_path(&p);
                let full = p.to_string_lossy().into_owned();
                let path = p.clone();
                rsx! {
                    button {
                        key: "{full}",
                        class: if on { "row on" } else { "row" },
                        title: "{full}",
                        onclick: move |_| app.open(path.clone(), None),
                        span { class: "label", "{label}" }
                    }
                }
            }
        }
    }
}

/// `~/Notas/a.md` style paths.
pub fn short_path(p: &Path) -> String {
    let s = p.to_string_lossy().into_owned();
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let home = home.to_string_lossy().into_owned();
        if !home.is_empty()
            && let Some(rest) = s.strip_prefix(&home)
        {
            return format!("~{rest}");
        }
    }
    s
}

#[component]
fn SearchPanel() -> Element {
    let app = use_context::<AppState>();
    let lang = app.lang();
    let has_folder = app.folder.read().is_some();
    if !has_folder {
        return rsx! {
            div { class: "panel",
                div { class: "empty",
                    {app.t(T::NoFolderHint)}
                    div {
                        button { class: "btn", onclick: move |_| commands::run(app, Cmd::OpenFolder), {app.t(T::OpenFolder)} }
                    }
                }
            }
        };
    }
    let root = app
        .folder
        .read()
        .as_ref()
        .map(|f| f.tree.root.clone())
        .unwrap_or_default();
    let search = app.search.read().clone();
    let case = search.case_sensitive;
    let meta = if search.query.trim().is_empty() {
        String::new()
    } else if search.running {
        app.t(T::Searching).to_string()
    } else {
        match &search.result {
            Some(r) if r.total > 0 => {
                let mut m = fill(
                    T::SearchMatches.get(lang),
                    &[("n", &r.total), ("files", &r.files.len())],
                );
                if r.truncated {
                    m.push_str(" · ");
                    m.push_str(T::SearchTruncated.get(lang));
                }
                m
            }
            _ => app.t(T::SearchNoMatches).to_string(),
        }
    };
    let files = search
        .result
        .as_ref()
        .map(|r| r.files.clone())
        .unwrap_or_default();
    let query = search.query.clone();

    rsx! {
        div { class: "panel", style: "gap: 10px",
            label { class: "search-box",
                input {
                    "aria-label": app.t(T::SearchInFolder),
                    placeholder: app.t(T::SearchInFolder),
                    initial_value: "{query}",
                    spellcheck: "false",
                    onmounted: move |e| async move {
                        let _ = e.set_focus(true).await;
                    },
                    oninput: move |e| app.set_search(e.value(), case),
                }
                button {
                    class: if case { "ib sm on" } else { "ib sm" },
                    title: app.t(T::MatchCase),
                    "aria-label": app.t(T::MatchCase),
                    "aria-pressed": "{case}",
                    style: "font-size: 11px; font-weight: 600; width: 28px",
                    onclick: move |_| {
                        let q = app.search.peek().query.clone();
                        app.set_search(q, !case);
                    },
                    "Aa"
                }
            }
            if !meta.is_empty() {
                div { class: "search-meta", "{meta}" }
            }
            div {
                for f in files {
                    {
                        let rel = f.path.strip_prefix(&root).unwrap_or(&f.path).to_string_lossy().into_owned();
                        let count = f.count;
                        rsx! {
                            div { key: "{rel}", class: "hit-file",
                                div { class: "fname", title: "{rel}",
                                    span { "{rel}" }
                                    span { class: "count", "{count}" }
                                }
                                for (i, h) in f.hits.iter().enumerate() {
                                    {
                                        let path = f.path.clone();
                                        let q = query.clone();
                                        rsx! {
                                            button {
                                                key: "{i}",
                                                class: "hit",
                                                onclick: move |_| open_hit(app, path.clone(), q.clone()),
                                                "{h.before}"
                                                mark { "{h.matched}" }
                                                "{h.after}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Opens a search result and highlights the query inside it.
fn open_hit(mut app: AppState, path: PathBuf, query: String) {
    app.open(path, None);
    {
        let mut f = app.find.write();
        f.open = true;
        f.query = query.clone();
        f.revision += 1;
    }
    app.send(BridgeCmd::Find { query, step: 0 });
}
