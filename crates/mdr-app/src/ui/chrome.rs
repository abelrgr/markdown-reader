//! Header with tabs, status bar and toasts.

use super::Icon;
use crate::commands::{self, Cmd};
use crate::state::{AppState, ago};
use dioxus::prelude::*;
use mdr_core::{T, i18n::fill};

#[component]
pub fn Header() -> Element {
    let app = use_context::<AppState>();
    let tabs = app.tabs.read().clone();
    let active = *app.active.read();
    let theme_icon = if app.is_dark() { "sun" } else { "moon" };

    rsx! {
        header { class: "header",
            img { class: "logo", src: "/app/icon.png", alt: "" }
            div { class: "tabs", role: "tablist",
                for tab in tabs {
                    TabButton {
                        key: "{tab.id}",
                        id: tab.id,
                        name: tab.name(),
                        path: tab.path.to_string_lossy().into_owned(),
                        on: active == Some(tab.id),
                        deleted: tab.deleted,
                    }
                }
            }
            button {
                class: "ib",
                title: app.t(T::NewTab),
                "aria-label": app.t(T::NewTab),
                onclick: move |_| commands::run(app, Cmd::OpenFile),
                Icon { name: "plus" }
            }
            div { class: "spacer" }
            button { class: "cmdk", onclick: move |_| commands::run(app, Cmd::Palette),
                Icon { name: "search" }
                span { {app.t(T::SearchOrRun)} }
                kbd { {commands::key_label(Cmd::Palette).unwrap_or_default()} }
            }
            button {
                class: "ib",
                title: app.t(T::ToggleTheme),
                "aria-label": app.t(T::ToggleTheme),
                onclick: move |_| commands::run(app, Cmd::ToggleTheme),
                Icon { name: theme_icon }
            }
            button {
                class: "ib",
                title: app.t(T::Settings),
                "aria-label": app.t(T::Settings),
                onclick: move |_| commands::run(app, Cmd::Settings),
                Icon { name: "settings" }
            }
        }
    }
}

#[component]
fn TabButton(id: u64, name: String, path: String, on: bool, deleted: bool) -> Element {
    let app = use_context::<AppState>();
    rsx! {
        div {
            class: if on { "tab active" } else { "tab" },
            role: "tab",
            tabindex: "0",
            "aria-selected": "{on}",
            title: "{path}",
            onclick: move |_| app.activate(id),
            onmousedown: move |e| {
                if e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Auxiliary) {
                    e.prevent_default();
                    app.close_tab(id);
                }
            },
            if deleted {
                span { class: "dot", title: app.t(T::FileDeleted) }
            }
            span { class: "name", "{name}" }
            button {
                class: "close",
                "aria-label": app.t(T::CloseTab),
                title: app.t(T::CloseTab),
                onclick: move |e| {
                    e.stop_propagation();
                    app.close_tab(id);
                },
                Icon { name: "x" }
            }
        }
    }
}

#[component]
pub fn StatusBar() -> Element {
    let app = use_context::<AppState>();
    let _ = app.clock.read();
    let lang = app.lang();
    let s = app.settings.read().clone();
    let Some(tab) = app.active_tab() else {
        return rsx! {
            footer { class: "status",
                span { "Markdown Reader {env!(\"CARGO_PKG_VERSION\")}" }
                div { class: "spacer" }
                span { kbd { {commands::key_label(Cmd::Palette).unwrap_or_default()} } " " {app.t(T::KeyPalette)} }
                span { kbd { "F1" } " " {app.t(T::Shortcuts)} }
            }
        };
    };
    let live = if tab.deleted {
        Some((app.t(T::FileDeleted).to_string(), true))
    } else if let Some(at) = tab.reloaded_at.filter(|at| at.elapsed().as_secs() < 600) {
        Some((
            fill(T::ReloadedAgo.get(lang), &[("t", &ago(at, lang))]),
            false,
        ))
    } else if s.live_reload {
        Some((app.t(T::Watching).to_string(), false))
    } else {
        None
    };
    let zoom = (s.zoom * 100.0).round() as i32;
    let changes = app.changes.read().get(&tab.path).and_then(|v| {
        let n = v.changes.len();
        match v.base {
            crate::reading::Base::LastRead(_) if n == 1 => {
                Some(app.t(T::ChangesSinceOne).to_string())
            }
            crate::reading::Base::LastRead(_) if n > 1 => {
                Some(fill(app.t(T::ChangesSince), &[("n", &n)]))
            }
            _ => None,
        }
    });

    rsx! {
        footer { class: "status",
            if let Some((text, gone)) = live {
                span { class: if gone { "live gone" } else { "live" }, i {} "{text}" }
            }
            if let Some(n) = changes {
                span { class: "chg-status", i {} "{n}" }
            }
            div { class: "spacer" }
            if let Some(l) = tab.loaded.as_ref() {
                span { {fill(T::Words.get(lang), &[("n", &group_thousands(l.rendered.words, lang))])} }
                span { {fill(T::MinRead.get(lang), &[("n", &l.rendered.reading_minutes())])} }
                span { "{l.encoding}" }
                span { {l.line_ending.label()} }
            }
            button {
                title: app.t(T::CmdZoomReset),
                onclick: move |_| commands::run(app, Cmd::ZoomReset),
                "{zoom} %"
            }
        }
    }
}

fn group_thousands(n: usize, lang: mdr_core::Lang) -> String {
    // Spanish style leaves four-digit numbers ungrouped (1240, 12.400).
    let (sep, min_len) = if lang == mdr_core::Lang::Es {
        ('.', 5)
    } else {
        (',', 4)
    };
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) && s.len() >= min_len {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

#[component]
pub fn Toasts() -> Element {
    let app = use_context::<AppState>();
    let toasts = app.toasts.read().clone();
    rsx! {
        div { class: "toasts", role: "status", "aria-live": "polite",
            for t in toasts {
                div { key: "{t.id}", class: if t.error { "toast err" } else { "toast" },
                    span { "{t.text}" }
                    if let Some(action) = t.action.clone() {
                        button {
                            class: "toast-act",
                            onclick: move |_| {
                                let id = t.id;
                                app.toasts.clone().write().retain(|x| x.id != id);
                                match action.clone() {
                                    crate::state::ToastAction::UndoTask { path, line, checked } => {
                                        app.undo_task(path, line, checked)
                                    }
                                    crate::state::ToastAction::Reveal { path } => {
                                        let _ = opener::reveal(&path);
                                    }
                                }
                            },
                            match t.action {
                                Some(crate::state::ToastAction::Reveal { .. }) => app.t(T::ShowInFolder),
                                _ => app.t(T::Undo),
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_thousands_like_the_locale() {
        assert_eq!(group_thousands(1240, mdr_core::Lang::Es), "1240");
        assert_eq!(group_thousands(12400, mdr_core::Lang::Es), "12.400");
        assert_eq!(group_thousands(1234567, mdr_core::Lang::En), "1,234,567");
        assert_eq!(group_thousands(1240, mdr_core::Lang::En), "1,240");
    }
}
