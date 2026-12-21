//! Sidebar: table of contents, folder tree and folder search.

use super::Icon;
use crate::bridge::BridgeCmd;
use crate::commands::{self, Cmd};
use crate::state::{AppState, FileFilter, SearchScope};
use dioxus::prelude::*;
use mdr_core::reads::ReadState;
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
        (Panel::Links, T::Links),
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
                Panel::Links => rsx! { LinksPanel {} },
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
    let toc_all = toc.clone();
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
    // Sections with changes, sections already read and minutes per section.
    let lang = app.lang();
    let view = app.changes.read().get(&tab.path).cloned();
    let changed_sections: std::collections::HashSet<String> = view
        .iter()
        .flat_map(|v| v.changes.iter().filter_map(|c| c.section.clone()))
        .collect();
    let summary = view.as_ref().filter(|v| !v.changes.is_empty()).map(|v| {
        let c = mdr_core::diff::counts(&v.changes);
        let title = match &v.base {
            crate::reading::Base::LastRead(t) => fill(
                app.t(T::SinceWhen),
                &[("when", &super::welcome::when(*t, lang))],
            ),
            crate::reading::Base::Commit(c) => c.short.clone(),
        };
        (title, c)
    });
    let record = app.reads.read().get(&tab.path).cloned();
    let show_minutes = app.settings.read().section_minutes;
    let sections_line = record
        .as_ref()
        .filter(|_| show_minutes && toc.len() > 1)
        .map(|r| {
            let read: Vec<bool> = toc.iter().map(|e| r.section_read(&toc, &e.id)).collect();
            let left: usize = toc
                .iter()
                .zip(&read)
                .filter(|(_, done)| !**done)
                .map(|(e, _)| e.words)
                .sum();
            fill(
                app.t(T::SectionsRead),
                &[
                    ("read", &read.iter().filter(|d| **d).count()),
                    ("total", &toc.len()),
                    ("min", &left.div_ceil(220)),
                ],
            )
        });
    rsx! {
        nav { class: "panel", "aria-label": app.t(T::Contents),
            if let Some((title, c)) = summary {
                div { class: "chg-summary",
                    b { "{title}" }
                    if c.added > 0 { span { i { class: "added" } {fill(app.t(T::CountNew), &[("n", &c.added)])} } }
                    if c.changed > 0 { span { i {} {fill(app.t(T::CountChanged), &[("n", &c.changed)])} } }
                    if c.removed > 0 { span { i { class: "removed" } {fill(app.t(T::CountRemoved), &[("n", &c.removed)])} } }
                }
            }
            div { class: "group-label", span { {app.t(T::InThisDocument)} } }
            if toc.is_empty() {
                div { class: "empty", {app.t(T::NoHeadings)} }
            }
            for entry in toc {
                {
                    let pad = 10 + (entry.level - min) as u32 * 14;
                    let on = entry.id == current;
                    let dots = note_dots.get(&entry.id).cloned().unwrap_or_default();
                    let changed = changed_sections.contains(&entry.id);
                    let read = record.as_ref().is_some_and(|r| r.section_read(&toc_all, &entry.id));
                    let minutes = if show_minutes && entry.words >= 220 { Some(entry.words.div_ceil(220)) } else { None };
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
                            if changed {
                                span { class: "toc-chg", title: app.t(T::ChangeChanged) }
                            }
                            if let Some(m) = minutes {
                                span { class: "toc-min", title: app.t(T::SectionMinutes), "{m}′" }
                            }
                            if read {
                                span { class: "read-check", title: app.t(T::SectionRead), Icon { name: "check" } }
                            }
                        }
                    }
                }
            }
            if let Some(line) = sections_line {
                div { class: "toc-progress", "{line}" }
            }
            super::notes::HighlightsList {}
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
    let filter = *app.files_filter.read();
    let states: Vec<(PathBuf, ReadState)> = folder
        .tree
        .files
        .iter()
        .map(|f| (f.clone(), app.read_state(f)))
        .collect();
    let state_of = |p: &Path| {
        states
            .iter()
            .find(|(f, _)| f == p)
            .map(|(_, s)| *s)
            .unwrap_or(ReadState::Unread)
    };
    let total = states.len();
    let read = states.iter().filter(|(_, s)| *s == ReadState::Read).count();
    let partial = states
        .iter()
        .filter(|(_, s)| matches!(s, ReadState::Partial(_)))
        .count();
    let progress_line = fill(
        app.t(T::ReadOfTotal),
        &[("read", &read), ("total", &total), ("partial", &partial)],
    );
    let mut rows = Vec::new();
    if filter == FileFilter::All {
        visible_rows(&folder.tree.nodes, &expanded, 0, &mut rows);
    } else {
        for (f, s) in &states {
            if filter.matches(*s) {
                rows.push(Row {
                    depth: 0,
                    name: f
                        .strip_prefix(&folder.tree.root)
                        .unwrap_or(f)
                        .to_string_lossy()
                        .into_owned(),
                    path: f.clone(),
                    is_dir: false,
                    open: false,
                });
            }
        }
    }
    let chips: Vec<(FileFilter, usize)> = FileFilter::ALL
        .iter()
        .map(|f| (*f, states.iter().filter(|(_, s)| f.matches(*s)).count()))
        .filter(|(f, n)| *f == FileFilter::All || *n > 0 || *f == filter)
        .collect();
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
            div { class: "read-line",
                div { class: "read-bar",
                    div { style: "width: {read as f64 / total.max(1) as f64 * 100.0:.1}%" }
                }
                span { "{progress_line}" }
            }
            div { class: "view-btns",
                button { class: "btn sm", onclick: move |_| app.show_main(crate::state::MainView::Graph), Icon { name: "graph" } {app.t(T::GraphShort)} }
                button { class: "btn sm", onclick: move |_| app.show_main(crate::state::MainView::Tasks), Icon { name: "check" } {app.t(T::TasksShort)} }
                button { class: "btn sm", onclick: move |_| app.show_main(crate::state::MainView::Review), Icon { name: "cards" } {app.t(T::ReviewShort)} }
            }
            div { class: "chips", role: "group", "aria-label": app.t(T::FilterFiles),
                for (f, n) in chips {
                    button {
                        key: "{f:?}",
                        class: if f == filter { "chip on" } else { "chip" },
                        "aria-pressed": "{f == filter}",
                        onclick: move |_| {
                            let mut ff = app.files_filter;
                            ff.set(f);
                        },
                        {app.t(f.label())}
                        span { class: "n", "{n}" }
                    }
                }
            }
            if rows.is_empty() {
                div { class: "empty", {app.t(T::NoFilesHere)} }
            }
            for row in rows {
                {
                    let pad = 10 + row.depth * 16;
                    let on = !row.is_dir && active_path.as_deref() == Some(row.path.as_path());
                    let path = row.path.clone();
                    let is_dir = row.is_dir;
                    let icon = if row.is_dir { if row.open { "chevron-down" } else { "chevron-right" } } else { "file" };
                    let state = if row.is_dir { None } else { Some(state_of(&row.path)) };
                    let (mark_class, mark_text, mark_title) = match state {
                        Some(ReadState::Read) => ("rmark read", String::new(), app.t(T::FilterRead).to_string()),
                        Some(ReadState::Partial(p)) => ("rmark partial", format!("{p}%"), app.t(T::FilterPartial).to_string()),
                        Some(ReadState::Changed) => ("rmark changed", String::new(), app.t(T::ChangedSinceRead).to_string()),
                        _ => ("", String::new(), String::new()),
                    };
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
                            if !mark_class.is_empty() {
                                span { class: "{mark_class}", title: "{mark_title}",
                                    if mark_class == "rmark read" { Icon { name: "check" } } else { "{mark_text}" }
                                }
                            }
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

/// `~/Notes/a.md` style paths.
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
    let scope = *app.search_scope.read();
    let scopes = [
        (SearchScope::Files, T::ScopeFiles),
        (SearchScope::Notes, T::ScopeNotes),
    ];
    rsx! {
        div { class: "scope", role: "tablist",
            for (s, label) in scopes {
                button {
                    key: "{label:?}",
                    role: "tab",
                    class: if s == scope { "on" } else { "" },
                    "aria-selected": "{s == scope}",
                    onclick: move |_| {
                        let mut sc = app.search_scope;
                        sc.set(s);
                    },
                    {app.t(label)}
                }
            }
        }
        if scope == SearchScope::Files {
            FileSearch {}
        } else {
            NotesSearch {}
        }
    }
}

#[component]
fn NotesSearch() -> Element {
    let app = use_context::<AppState>();
    let query = app.notes_query.read().clone();
    let hits = app.notes.read().search(&query);
    let total_notes: usize = app.notes.read().docs.values().map(Vec::len).sum();
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for h in &hits {
        if !files.contains(&h.path) {
            files.push(h.path.clone());
        }
    }
    let meta = if query.trim().is_empty() {
        String::new()
    } else if hits.is_empty() {
        app.t(T::NoNotesHits).to_string()
    } else if hits.len() == 1 {
        app.t(T::NotesHitsOne).to_string()
    } else {
        fill(
            app.t(T::NotesHits),
            &[("n", &hits.len()), ("files", &files.len())],
        )
    };
    let lang = app.lang();
    rsx! {
        div { class: "panel", style: "gap: 10px",
            label { class: "search-box",
                input {
                    "aria-label": app.t(T::SearchNotesPlaceholder),
                    placeholder: app.t(T::SearchNotesPlaceholder),
                    initial_value: "{query}",
                    spellcheck: "false",
                    onmounted: move |e| async move {
                        let _ = e.set_focus(true).await;
                    },
                    oninput: move |e| {
                        let mut q = app.notes_query;
                        q.set(e.value());
                    },
                }
            }
            if !meta.is_empty() {
                div { class: "search-meta", "{meta}" }
            }
            if total_notes == 0 {
                div { class: "empty", {app.t(T::NoNotesYet)} }
            }
            div {
                for f in files {
                    {
                        let name = mdr_core::document::file_name(&f);
                        let mine: Vec<_> = hits.iter().filter(|h| h.path == f).cloned().collect();
                        let count = mine.len();
                        rsx! {
                            div { key: "{f.display()}", class: "hit-file",
                                div { class: "fname", title: "{f.display()}",
                                    span { "{name}" }
                                    span { class: "count", "{count}" }
                                }
                                for h in mine {
                                    {
                                        let path = h.path.clone();
                                        let id = h.id;
                                        let when = super::welcome::when(h.updated, lang);
                                        rsx! {
                                            button {
                                                key: "{h.id}",
                                                class: "hit note-hit",
                                                onclick: move |_| app.open_note(path.clone(), id),
                                                span { class: "nh-anchor", "{h.anchor}" }
                                                span { "{h.before}" mark { "{h.matched}" } "{h.after}" }
                                                span { class: "nh-when", "{when}" }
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

#[component]
fn FileSearch() -> Element {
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

/// Documents that link to the active one, and the ones it links to.
#[component]
fn LinksPanel() -> Element {
    let app = use_context::<AppState>();
    let Some(tab) = app.active_tab() else {
        return rsx! { div { class: "panel" } };
    };
    let links = app.links.read().clone();
    let Some(links) = links.filter(|_| {
        app.folder
            .read()
            .as_ref()
            .is_some_and(|f| tab.path.starts_with(&f.tree.root))
    }) else {
        return rsx! {
            div { class: "panel",
                div { class: "empty",
                    {app.t(T::LinksNeedFolder)}
                    div {
                        button { class: "btn", onclick: move |_| commands::run(app, Cmd::OpenFolder), {app.t(T::OpenFolder)} }
                    }
                }
            }
        };
    };
    let root = app
        .folder
        .read()
        .as_ref()
        .map(|f| f.tree.root.clone())
        .unwrap_or_default();
    let back = links.backlinks(&tab.path);
    let mut out: Vec<(Option<PathBuf>, String)> = Vec::new();
    for l in links.outgoing.get(&tab.path).into_iter().flatten() {
        if l.target.as_deref() == Some(tab.path.as_path()) {
            continue;
        }
        let item = (l.target.clone(), l.name.clone());
        if !out
            .iter()
            .any(|o| o.0 == item.0 && (item.0.is_some() || o.1 == item.1))
        {
            out.push(item);
        }
    }
    let rel = move |p: &Path| {
        p.strip_prefix(&root)
            .unwrap_or(p)
            .to_string_lossy()
            .into_owned()
    };
    let back_label = fill(app.t(T::LinkedFrom), &[("n", &back.len())]);
    let graph_btn = rsx! {
        button {
            class: "btn graph-open",
            onclick: move |_| app.show_main(crate::state::MainView::Graph),
            Icon { name: "graph" }
            {app.t(T::CmdGraph)}
        }
    };
    let out_label = fill(app.t(T::LinksTo), &[("n", &out.len())]);

    rsx! {
        div { class: "panel",
            {graph_btn}
            div { class: "group-label", span { "{back_label}" } }
            if back.is_empty() {
                div { class: "empty", {app.t(T::NoBacklinks)} }
            }
            for (from, lines) in back {
                {
                    let name = rel(&from);
                    let path = from.clone();
                    rsx! {
                        button {
                            key: "{from.display()}",
                            class: "link-card",
                            title: "{from.display()}",
                            onclick: move |_| app.open(path.clone(), None),
                            span { class: "lc-name", Icon { name: "file" } span { "{name}" } }
                            for (i, line) in lines.into_iter().take(2).enumerate() {
                                span { key: "{i}", class: "lc-line", "{line}" }
                            }
                        }
                    }
                }
            }
            div { class: "group-label spaced", span { "{out_label}" } }
            if out.is_empty() {
                div { class: "empty", {app.t(T::NoOutgoing)} }
            }
            for (target, name) in out {
                {
                    let missing = target.is_none();
                    let label = target.as_deref().map(&rel).unwrap_or(name.clone());
                    let path = target.clone();
                    let icon = if missing { "x" } else { "link" };
                    let tip = if missing { app.t(T::WikiMissing).to_string() } else { label.clone() };
                    rsx! {
                        button {
                            key: "{label}",
                            class: if missing { "row missing" } else { "row" },
                            disabled: missing,
                            title: "{tip}",
                            onclick: move |_| {
                                if let Some(p) = path.clone() {
                                    app.open(p, None);
                                }
                            },
                            span { class: "ico", Icon { name: icon } }
                            span { class: "label", "{label}" }
                        }
                    }
                }
            }
        }
    }
}
