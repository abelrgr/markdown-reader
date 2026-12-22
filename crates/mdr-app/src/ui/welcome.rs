//! Start screen, shown when no document is open.

use super::Icon;
use crate::commands::{self, Cmd};
use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::settings::{RecentKind, now};
use mdr_core::{Lang, T, i18n::fill};

#[component]
pub fn Welcome() -> Element {
    let app = use_context::<AppState>();
    let lang = app.lang();
    let recents: Vec<_> = app.recents.read().sorted().into_iter().take(8).collect();
    let has_unpinned = recents.iter().any(|r| !r.pinned);
    // Documents started and not finished, newest first.
    let changed = app.changed_files.read().clone();
    let reading: Vec<_> = app
        .reads
        .read()
        .in_progress()
        .into_iter()
        .filter(|(p, _)| p.is_file())
        .take(3)
        .map(|(p, r)| (p.clone(), r.clone(), changed.contains(p)))
        .collect();

    rsx! {
        main { class: "main",
            div { class: "welcome",
                div { class: "welcome-inner",
                    section { class: "welcome-col",
                        div {
                            h1 { {app.t(T::WelcomeTitle)} }
                            p { class: "lead", {app.t(T::WelcomeLead)} }
                        }
                        div { style: "display: flex; flex-direction: column; gap: 8px",
                            button { class: "big-btn primary", onclick: move |_| commands::run(app, Cmd::OpenFile),
                                Icon { name: "file" }
                                span { {app.t(T::OpenFile)} }
                                kbd { {commands::key_label(Cmd::OpenFile).unwrap_or_default()} }
                            }
                            button { class: "big-btn", onclick: move |_| commands::run(app, Cmd::OpenFolder),
                                Icon { name: "folder" }
                                span { {app.t(T::OpenFolder)} }
                                kbd { {commands::key_label(Cmd::OpenFolder).unwrap_or_default()} }
                            }
                        }
                        div { class: "dropzone",
                            Icon { name: "upload" }
                            span { {app.t(T::DropHint)} }
                        }
                    }
                    section { class: "welcome-col recent-wrap", style: "flex-basis: 380px; gap: 6px",
                        if !reading.is_empty() {
                            div { class: "recent-head",
                                h2 { {app.t(T::ContinueReading)} }
                            }
                            div { class: "continue-cards",
                                for (path, rec, changed) in reading {
                                    {
                                        let name = mdr_core::document::file_name(&path);
                                        let folder = path.parent().map(super::sidebar::short_path).unwrap_or_default();
                                        let title = rec.title.clone().unwrap_or_else(|| name.clone());
                                        let pct = (rec.progress * 100.0).round() as u32;
                                        let p = path.clone();
                                        let at = rec.heading_text.clone();
                                        rsx! {
                                            button {
                                                key: "{path.display()}",
                                                class: if changed { "continue-card changed" } else { "continue-card" },
                                                title: "{path.display()}",
                                                onclick: move |_| app.open(p.clone(), None),
                                                span { class: "cc-top",
                                                    span { class: "folder", "{folder}" }
                                                    span { {when(rec.opened_at, lang)} }
                                                }
                                                b { "{title}" }
                                                if !at.is_empty() {
                                                    span { class: "cc-where", {app.t(T::LeftOffAt)} ": " "{at}" }
                                                }
                                                span { class: "cc-bar",
                                                    span { class: "read-bar", span { style: "display: block; height: 100%; width: {pct}%; background: var(--accent)" } }
                                                    "{pct} %"
                                                    span { class: "cta",
                                                        if changed { {app.t(T::SeeChanges)} } else { {app.t(T::Continue)} }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { style: "height: 18px" }
                        }
                        div { class: "recent-head",
                            h2 { {app.t(T::PinnedAndRecent)} }
                            if has_unpinned {
                                button {
                                    class: "link-btn",
                                    onclick: move |_| {
                                        app.recents.clone().write().clear();
                                        app.save_recents();
                                    },
                                    {app.t(T::Clear)}
                                }
                            }
                        }
                        if recents.is_empty() {
                            div { class: "empty", {app.t(T::NoRecents)} }
                        }
                        for r in recents {
                            {
                                let path = r.path.clone();
                                let pin_path = r.path.clone();
                                let rm_path = r.path.clone();
                                let name = mdr_core::document::file_name(&r.path);
                                let parent = r.path.parent().map(super::sidebar::short_path).unwrap_or_default();
                                let when = if r.pinned { app.t(T::Pinned).to_string() } else { when(r.opened_at, lang) };
                                let is_folder = r.kind == RecentKind::Folder;
                                let pinned = r.pinned;
                                rsx! {
                                    div {
                                        key: "{r.path.display()}",
                                        class: "recent",
                                        role: "button",
                                        tabindex: "0",
                                        title: "{r.path.display()}",
                                        onclick: move |_| app.open(path.clone(), None),
                                        onkeydown: {
                                            let path = r.path.clone();
                                            move |e: KeyboardEvent| {
                                                if e.key() == Key::Enter {
                                                    app.open(path.clone(), None);
                                                }
                                            }
                                        },
                                        span { class: "badge",
                                            if is_folder { Icon { name: "folder" } } else if pinned { Icon { name: "pin" } } else { "MD" }
                                        }
                                        span { class: "txt",
                                            b { "{name}" }
                                            small { "{parent}" }
                                        }
                                        span { class: "when", "{when}" }
                                        span { class: "acts",
                                            button {
                                                class: "ib sm",
                                                title: if pinned { app.t(T::Unpin) } else { app.t(T::Pin) },
                                                "aria-label": if pinned { app.t(T::Unpin) } else { app.t(T::Pin) },
                                                onclick: move |e| {
                                                    e.stop_propagation();
                                                    app.recents.clone().write().toggle_pin(&pin_path);
                                                    app.save_recents();
                                                },
                                                Icon { name: "pin" }
                                            }
                                            button {
                                                class: "ib sm",
                                                title: app.t(T::Remove),
                                                "aria-label": app.t(T::Remove),
                                                onclick: move |e| {
                                                    e.stop_propagation();
                                                    app.recents.clone().write().remove(&rm_path);
                                                    app.save_recents();
                                                },
                                                Icon { name: "x" }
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

pub(super) fn when(opened_at: u64, lang: Lang) -> String {
    let days =
        (mdr_core::settings::local_day(now()) - mdr_core::settings::local_day(opened_at)).max(0);
    match days {
        0 => T::Today.get(lang).to_string(),
        1 => T::Yesterday.get(lang).to_string(),
        n => fill(T::DaysAgo.get(lang), &[("n", &n)]),
    }
}
