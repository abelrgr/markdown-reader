//! The notice above a document that changed since it was last read (or that is being compared
//! with a version from its history), with the controls to go through the changes.
//!
//! `assets/bridge.js` marks the changed blocks, writes what changed blocks said before and draws
//! the marks beside the scroll bar.

use super::Icon;
use super::welcome::when;
use crate::bridge::BridgeCmd;
use crate::reading::Base;
use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::diff::counts;
use mdr_core::{T, i18n::fill};

#[component]
pub fn ChangesBanner() -> Element {
    let app = use_context::<AppState>();
    let Some(tab) = app.active_tab() else {
        return rsx! {};
    };
    let Some(view) = app.changes.read().get(&tab.path).cloned() else {
        return rsx! {};
    };
    let lang = app.lang();
    let n = view.changes.len();
    let c = counts(&view.changes);
    let at = *app.change_at.read();
    let only = *app.only_changes.read();
    let detail = fill(
        app.t(T::ChangesDetail),
        &[
            ("added", &c.added),
            ("changed", &c.changed),
            ("removed", &c.removed),
        ],
    );
    let (title, sub, commit) = match &view.base {
        Base::LastRead(t) => {
            let title = if n == 1 {
                app.t(T::ChangesSinceOne).to_string()
            } else {
                fill(app.t(T::ChangesSince), &[("n", &n)])
            };
            (
                title,
                format!("{} · {}", when(*t, lang), app.t(T::ChangesMarksGo)),
                false,
            )
        }
        Base::Commit(commit) => (
            fill(
                app.t(T::ComparingWith),
                &[("commit", &format!("{} · {}", commit.short, commit.subject))],
            ),
            format!("{} · {}", when(commit.time, lang), commit.author),
            true,
        ),
    };
    let position = if n == 0 {
        app.t(T::NoDifferences).to_string()
    } else {
        fill(app.t(T::ChangeOf), &[("i", &at.max(1)), ("n", &n)])
    };

    rsx! {
        div { class: if commit { "changes-banner history" } else { "changes-banner" }, role: "status",
            div { class: "text",
                strong { "{title}" }
                span { class: "sub", "{sub}" }
                if n > 0 {
                    span { class: "sub", "{detail}" }
                }
            }
            if n > 0 {
                div { class: "nav",
                    button {
                        class: "ib sm",
                        title: app.t(T::PrevChange),
                        "aria-label": app.t(T::PrevChange),
                        onclick: move |_| app.send(BridgeCmd::ChangeStep { step: -1 }),
                        Icon { name: "chevron-up" }
                    }
                    span { class: "pos", "aria-live": "polite", "{position}" }
                    button {
                        class: "ib sm",
                        title: app.t(T::NextChange),
                        "aria-label": app.t(T::NextChange),
                        onclick: move |_| app.send(BridgeCmd::ChangeStep { step: 1 }),
                        Icon { name: "chevron-down" }
                    }
                }
                button {
                    class: if only { "btn on" } else { "btn" },
                    "aria-pressed": "{only}",
                    onclick: move |_| {
                        let mut o = app.only_changes;
                        o.set(!only);
                        app.send_changes();
                    },
                    {app.t(T::OnlyChanges)}
                }
            } else {
                span { class: "sub", "{position}" }
            }
            if commit {
                button { class: "btn primary", onclick: move |_| app.compare_with_last_read(), {app.t(T::StopComparing)} }
            } else {
                button { class: "btn primary", onclick: move |_| app.mark_read(), {app.t(T::MarkRead)} }
            }
        }
    }
}

/// The marks beside the scroll bar; the bridge places them.
#[component]
pub fn ChangeRail() -> Element {
    let app = use_context::<AppState>();
    let Some(tab) = app.active_tab() else {
        return rsx! {};
    };
    if !app.changes.read().contains_key(&tab.path) {
        return rsx! {};
    }
    rsx! {
        div { class: "chg-rail", "aria-hidden": "true" }
    }
}
