//! The git history panel beside the document.

use super::Icon;
use super::welcome::when;
use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::{T, i18n::fill};

#[component]
pub fn HistoryPanel() -> Element {
    let app = use_context::<AppState>();
    let Some(h) = app.history.read().clone() else {
        return rsx! {};
    };
    let lang = app.lang();
    let selected = h.selected.as_ref().map(|(hash, _)| hash.clone());
    let mut meta = vec![if h.commits.len() == 1 {
        app.t(T::HistoryOneVersion).to_string()
    } else {
        fill(app.t(T::HistoryVersions), &[("n", &h.commits.len())])
    }];
    if let Some(b) = &h.branch {
        meta.push(fill(app.t(T::HistoryBranch), &[("branch", b)]));
    }
    meta.push(
        if h.uncommitted {
            app.t(T::HistoryUncommitted)
        } else {
            app.t(T::HistoryClean)
        }
        .to_string(),
    );
    let meta = meta.join(" · ");
    rsx! {
        aside { class: "history-panel", "aria-label": app.t(T::History),
            div { class: "hp-head",
                b { {app.t(T::History)} }
                button {
                    class: "ib sm",
                    title: app.t(T::FindClose),
                    "aria-label": app.t(T::FindClose),
                    onclick: move |_| app.close_history(),
                    Icon { name: "x" }
                }
            }
            if h.loading {
                div { class: "empty", {app.t(T::HistoryLoading)} }
            } else if h.commits.is_empty() {
                div { class: "empty", {app.t(T::HistoryNone)} }
            } else {
                div { class: "hp-meta", "{meta}" }
                div { class: "hp-list", role: "listbox", "aria-label": app.t(T::History),
                    for c in h.commits.clone() {
                        {
                            let on = selected.as_deref() == Some(c.hash.as_str());
                            let rel = when(c.time, lang);
                            let commit = c.clone();
                            rsx! {
                                button {
                                    key: "{c.hash}",
                                    role: "option",
                                    "aria-selected": "{on}",
                                    class: if on { "hp-commit on" } else { "hp-commit" },
                                    onclick: move |_| app.compare_with(commit.clone()),
                                    span { class: "msg", "{c.subject}" }
                                    span { class: "sub",
                                        code { "{c.short}" }
                                        " {c.author} · {rel}"
                                    }
                                }
                            }
                        }
                    }
                }
                if selected.is_some() {
                    button { class: "btn hp-copy", onclick: move |_| app.copy_compared_text(),
                        Icon { name: "copy" }
                        {app.t(T::CopyVersionText)}
                    }
                }
                p { class: "hp-hint", {app.t(T::HistoryHint)} }
            }
        }
    }
}
