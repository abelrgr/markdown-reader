//! Ctrl K: open files and run commands from one search box.

use super::Icon;
use crate::commands::{self, Cmd};
use crate::state::{AppState, Overlay, PaletteMode};
use dioxus::prelude::*;
use mdr_core::fuzzy;
use mdr_core::settings::RecentKind;
use mdr_core::{Lang, T};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Clone, PartialEq)]
enum Action {
    Open(PathBuf),
    Run(Cmd),
}

#[derive(Clone, PartialEq)]
struct Item {
    group: Option<&'static str>,
    badge: &'static str,
    label: String,
    hits: Vec<usize>,
    sub: String,
    key: Option<String>,
    action: Action,
}

const MAX_ITEMS: usize = 60;

fn file_items(app: &AppState, query: &str, lang: Lang) -> Vec<Item> {
    let mut seen = HashSet::new();
    let mut candidates: Vec<(&'static str, PathBuf, String)> = Vec::new();
    let root = app.folder.peek().as_ref().map(|f| f.tree.root.clone());
    let rel = |p: &PathBuf| -> String {
        match &root {
            Some(r) if p.starts_with(r) => p
                .strip_prefix(r)
                .unwrap_or(p)
                .to_string_lossy()
                .into_owned(),
            _ => super::sidebar::short_path(p),
        }
    };
    for t in app.tabs.peek().iter() {
        if seen.insert(t.path.clone()) {
            candidates.push((T::OpenTabs.get(lang), t.path.clone(), rel(&t.path)));
        }
    }
    for r in app.recents.peek().sorted() {
        if seen.insert(r.path.clone()) {
            candidates.push((T::Recent.get(lang), r.path.clone(), rel(&r.path)));
        }
    }
    if let Some(f) = app.folder.peek().as_ref() {
        for p in &f.tree.files {
            if seen.insert(p.clone()) {
                candidates.push((T::InFolder.get(lang), p.clone(), rel(p)));
            }
        }
    }
    let make = |group, path: PathBuf, relp: String, hits: Vec<usize>| {
        let name = mdr_core::document::file_name(&path);
        let is_dir = path.is_dir()
            || app
                .recents
                .peek()
                .items
                .iter()
                .any(|r| r.path == path && r.kind == RecentKind::Folder);
        let sub = match relp.rfind(['/', '\\']) {
            Some(i) => relp[..i].to_string(),
            None => String::new(),
        };
        Item {
            group,
            badge: if is_dir { "DIR" } else { "MD" },
            label: name,
            hits,
            sub,
            key: None,
            action: Action::Open(path),
        }
    };
    if query.trim().is_empty() {
        return candidates
            .into_iter()
            .take(MAX_ITEMS)
            .map(|(g, p, r)| make(Some(g), p, r, Vec::new()))
            .collect();
    }
    let mut scored: Vec<(i32, Item)> = candidates
        .into_iter()
        .filter_map(|(_, p, r)| {
            let name = mdr_core::document::file_name(&p);
            // Match on the name first; fall back to the relative path.
            match fuzzy::score(query, &name) {
                Some((s, hits)) => Some((s + 20, make(None, p, r, hits))),
                None => fuzzy::score(query, &r).map(|(s, _)| (s, make(None, p, r, Vec::new()))),
            }
        })
        .collect();
    scored.sort_by_key(|a| std::cmp::Reverse(a.0));
    scored.into_iter().take(MAX_ITEMS).map(|(_, i)| i).collect()
}

fn command_items(app: &AppState, query: &str, lang: Lang) -> Vec<Item> {
    let mut scored: Vec<(i32, Item)> = commands::palette_commands(app)
        .into_iter()
        .filter_map(|(group, cmd, label, _)| {
            let label = label.get(lang).to_string();
            let (score, hits) = fuzzy::score(query, &label)?;
            let badge = match cmd {
                Cmd::ThemeLight | Cmd::ThemeDark | Cmd::ThemeSystem | Cmd::ToggleTheme => "◐",
                Cmd::ZoomIn => "A+",
                Cmd::ZoomOut => "A−",
                Cmd::ZoomReset => "A",
                Cmd::ExportHtml => "↓",
                Cmd::Print => "⎙",
                Cmd::FocusMode => "⤢",
                Cmd::OpenFile | Cmd::OpenFolder | Cmd::CloseFolder => "+",
                _ => "›",
            };
            let item = Item {
                group: if query.trim().is_empty() {
                    Some(group.get(lang))
                } else {
                    None
                },
                badge,
                label,
                hits,
                sub: String::new(),
                key: commands::key_label(cmd),
                action: Action::Run(cmd),
            };
            Some((score, item))
        })
        .collect();
    if !query.trim().is_empty() {
        scored.sort_by_key(|a| std::cmp::Reverse(a.0));
    }
    scored.into_iter().map(|(_, i)| i).collect()
}

fn activate(mut app: AppState, action: Action) {
    app.overlay.set(Overlay::None);
    match action {
        Action::Open(p) => app.open(p, None),
        Action::Run(cmd) => commands::run(app, cmd),
    }
}

/// Splits `label` into (text, highlighted) runs.
fn runs(label: &str, hits: &[usize]) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for (i, c) in label.chars().enumerate() {
        let on = hits.contains(&i);
        match out.last_mut() {
            Some((s, h)) if *h == on => s.push(c),
            _ => out.push((c.to_string(), on)),
        }
    }
    out
}

#[component]
pub fn Palette(mode: PaletteMode) -> Element {
    let mut app = use_context::<AppState>();
    let lang = app.lang();
    let mut query = use_signal(String::new);
    let mut selected = use_signal(|| 0usize);

    let q = query.read().clone();
    let (mode, q_eff) = match q.strip_prefix('>') {
        Some(rest) => (PaletteMode::Commands, rest.trim_start().to_string()),
        None => (mode, q.clone()),
    };
    let items = match mode {
        PaletteMode::Files => file_items(&app, &q_eff, lang),
        PaletteMode::Commands => command_items(&app, &q_eff, lang),
    };
    let count = items.len();
    let sel = (*selected.read()).min(count.saturating_sub(1));
    let items_for_keys = items.clone();

    let modes = [
        (PaletteMode::Files, T::PaletteFiles),
        (PaletteMode::Commands, T::PaletteCommands),
    ];
    let mut last_group: Option<&'static str> = None;

    rsx! {
        div { class: "scrim", onclick: move |_| app.overlay.set(Overlay::None) }
        div { class: "dialog palette", role: "dialog", "aria-label": app.t(T::Palette),
            div { class: "palette-input",
                Icon { name: "search" }
                input {
                    "aria-label": app.t(T::Search),
                    placeholder: app.t(T::SearchOrRun),
                    // Not written back on each keystroke, which drops characters when typing fast.
                    // The palette is remounted when its mode changes, which empties it.
                    initial_value: "{q}",
                    spellcheck: "false",
                    onmounted: move |e| async move {
                        let _ = e.set_focus(true).await;
                    },
                    oninput: move |e| {
                        query.set(e.value());
                        selected.set(0);
                    },
                    onkeydown: move |e| match e.key() {
                        Key::ArrowDown => {
                            e.prevent_default();
                            if count > 0 { selected.set((sel + 1) % count); }
                        }
                        Key::ArrowUp => {
                            e.prevent_default();
                            if count > 0 { selected.set((sel + count - 1) % count); }
                        }
                        Key::Enter => {
                            e.prevent_default();
                            if let Some(item) = items_for_keys.get(sel) {
                                activate(app, item.action.clone());
                            }
                        }
                        Key::Tab => {
                            e.prevent_default();
                            let next = if mode == PaletteMode::Files { PaletteMode::Commands } else { PaletteMode::Files };
                            query.set(String::new());
                            selected.set(0);
                            app.overlay.set(Overlay::Palette(next));
                        }
                        _ => {}
                    },
                }
                div { class: "segmented", role: "tablist", "aria-label": app.t(T::Palette),
                    for (m, label) in modes {
                        button {
                            key: "{label:?}",
                            role: "tab",
                            class: if mode == m { "on" } else { "" },
                            "aria-selected": "{mode == m}",
                            onclick: move |_| {
                                query.set(String::new());
                                selected.set(0);
                                app.overlay.set(Overlay::Palette(m));
                            },
                            {app.t(label)}
                        }
                    }
                }
            }
            div { class: "palette-list", role: "listbox",
                if items.is_empty() {
                    div { class: "empty", {app.t(T::NothingFound)} }
                }
                for (i, item) in items.into_iter().enumerate() {
                    {
                        let header = match item.group {
                            Some(g) if last_group != Some(g) => {
                                last_group = Some(g);
                                Some(g)
                            }
                            _ => None,
                        };
                        let action = item.action.clone();
                        let on = i == sel;
                        rsx! {
                            Fragment { key: "{i}-{item.label}-{on}",
                            if let Some(h) = header {
                                div { class: "group-label", span { "{h}" } }
                            }
                            button {
                                class: if on { "item sel" } else { "item" },
                                role: "option",
                                "aria-selected": "{on}",
                                onmounted: move |e| async move {
                                    if on {
                                        let _ = e.scroll_to(ScrollBehavior::Instant).await;
                                    }
                                },
                                onmouseenter: move |_| selected.set(i),
                                onclick: move |_| activate(app, action.clone()),
                                span { class: "badge", "{item.badge}" }
                                span { class: "txt",
                                    b {
                                        for (text, hit) in runs(&item.label, &item.hits) {
                                            if hit { em { "{text}" } } else { "{text}" }
                                        }
                                    }
                                    if !item.sub.is_empty() {
                                        small { "{item.sub}" }
                                    }
                                }
                                if let Some(k) = item.key.clone() {
                                    kbd { "{k}" }
                                }
                            }
                            }
                        }
                    }
                }
            }
            div { class: "palette-foot",
                span { kbd { "↑" } " " kbd { "↓" } " " {app.t(T::Navigate)} }
                span { kbd { "Enter" } " " {app.t(T::Open)} }
                span { kbd { "Tab" } " " {app.t(T::PaletteCommands).to_lowercase()} }
                span { class: "spacer" }
                span { kbd { "Esc" } " " {app.t(T::CloseLower)} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::runs;

    #[test]
    fn splits_label_into_highlight_runs() {
        assert_eq!(
            runs("abcd", &[1, 2]),
            vec![
                ("a".to_string(), false),
                ("bc".to_string(), true),
                ("d".to_string(), false)
            ]
        );
        assert_eq!(runs("", &[]), vec![]);
    }
}
