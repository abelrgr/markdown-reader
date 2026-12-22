//! Reviewing flashcards made from the folder's notes.

use super::Icon;
use super::viewer::SanitizedHtml;
use crate::state::{AppState, MainView, store};
use dioxus::prelude::*;
use mdr_core::review::{Card, Grade};
use mdr_core::settings::now;
use mdr_core::{T, i18n::fill};
use std::path::PathBuf;

/// "1 min", "6 min", "1 d", "4 d".
fn wait_label(app: &AppState, secs: u64) -> String {
    if secs < 3600 {
        fill(app.t(T::WaitMinutes), &[("n", &(secs / 60).max(1))])
    } else if secs < 86_400 {
        fill(app.t(T::WaitHours), &[("n", &(secs / 3600))])
    } else {
        fill(app.t(T::WaitDays), &[("n", &(secs / 86_400))])
    }
}

/// Markdown of a card as safe HTML, with images relative to its file.
fn card_html(app: &AppState, md: &str, path: &std::path::Path) -> String {
    let opts = app.render_options(path);
    mdr_core::render::render(md, &opts).html
}

#[component]
pub fn ReviewView() -> Element {
    let mut app = use_context::<AppState>();
    let mut deck = use_signal(|| None::<PathBuf>);
    // The session: its cards, the one shown, whether its answer is shown, and the answers given.
    let mut queue = use_signal(Vec::<(PathBuf, Card)>::new);
    let mut at = use_signal(|| 0usize);
    let mut revealed = use_signal(|| false);
    let mut graded = use_signal(Vec::<Grade>::new);
    let Some(decks) = app.cards.read().clone() else {
        return rsx! {
            main { class: "main review-view",
                div { class: "empty", style: "margin: 80px auto; max-width: 460px; text-align: center", {app.t(T::ReviewLoading)} }
            }
        };
    };
    let t_now = now();
    let review = app.review.read().clone();
    let root = app.folder.read().as_ref().map(|f| f.tree.root.clone());
    let rel = move |p: &PathBuf| match &root {
        Some(r) => p
            .strip_prefix(r)
            .unwrap_or(p)
            .to_string_lossy()
            .into_owned(),
        None => mdr_core::document::file_name(p),
    };
    let rows: Vec<(PathBuf, String, usize, usize, usize)> = decks
        .iter()
        .map(|(p, cards)| {
            let (due, new) = review.due(p, cards, t_now);
            (p.clone(), rel(p), due.len() - new, new, cards.len())
        })
        .collect();
    let today_total: usize = rows.iter().map(|r| r.2 + r.3).sum();
    let upcoming = review.upcoming(&decks, t_now, 7);
    let max_up = upcoming.iter().copied().max().unwrap_or(1).max(1);
    let lang = app.lang();
    let days: Vec<&str> = T::WeekdaysShort.get(lang).split(' ').collect();
    // 1970-01-01 was a Thursday.
    let today_idx = (mdr_core::settings::local_day(t_now) + 3).rem_euclid(7) as usize;

    let start = {
        let decks = decks.clone();
        let review = review.clone();
        move |only: Option<PathBuf>| {
            let mut q = Vec::new();
            for (p, cards) in decks.iter() {
                if only.as_ref().is_some_and(|o| o != p) {
                    continue;
                }
                let (due, _) = review.due(p, cards, now());
                q.extend(due.into_iter().map(|c| (p.clone(), c.clone())));
            }
            deck.set(only);
            queue.set(q);
            at.set(0);
            revealed.set(false);
            graded.set(Vec::new());
        }
    };
    let total = queue.read().len();
    let current = queue.read().get(at()).cloned();
    let finished = total > 0 && at() >= total;

    let mut grade = move |g: Grade| {
        let Some((p, c)) = queue.peek().get(*at.peek()).cloned() else {
            return;
        };
        app.review.write().answer(&p, &c.id, g, now());
        if let Some(s) = store() {
            let _ = s.save_review(&app.review.peek());
        }
        graded.write().push(g);
        let next = *at.peek() + 1;
        at.set(next);
        revealed.set(false);
    };
    let labels = [
        (Grade::Again, T::GradeAgain, "1"),
        (Grade::Hard, T::GradeHard, "2"),
        (Grade::Good, T::GradeGood, "3"),
        (Grade::Easy, T::GradeEasy, "4"),
    ];

    rsx! {
        main {
            class: "main review-view",
            tabindex: "0",
            onmounted: move |e| async move {
                let _ = e.set_focus(true).await;
            },
            onkeydown: move |e| {
                let key = e.key().to_string();
                if key == " " || key == "Enter" {
                    if !*revealed.peek() && queue.peek().get(*at.peek()).is_some() {
                        e.prevent_default();
                        revealed.set(true);
                    }
                } else if *revealed.peek() {
                    let g = match key.as_str() {
                        "1" => Some(Grade::Again),
                        "2" => Some(Grade::Hard),
                        "3" => Some(Grade::Good),
                        "4" => Some(Grade::Easy),
                        _ => None,
                    };
                    if let Some(g) = g {
                        grade(g);
                    }
                }
            },
            div { class: "toolbar",
                div { class: "crumbs", span { class: "cur", {app.t(T::CmdReview)} } }
                div { class: "spacer" }
                button {
                    class: "ib",
                    title: app.t(T::CloseView),
                    "aria-label": app.t(T::CloseView),
                    onclick: move |_| app.show_main(MainView::Doc),
                    Icon { name: "x" }
                }
            }
            div { class: "review-body",
                aside { class: "review-decks",
                    div { class: "group-label", span { {fill(app.t(T::ReviewToday), &[("n", &today_total)])} } }
                    div { class: "upcoming", "aria-label": app.t(T::ReviewNextDays),
                        for (k, n) in upcoming.iter().copied().enumerate() {
                            div { key: "{k}", class: if k == 0 { "day today" } else { "day" }, title: "{n}",
                                div { class: "bar", style: "height: {(n as f64 / max_up as f64 * 100.0).max(4.0):.0}%" }
                                small { {days.get((today_idx + k) % 7).copied().unwrap_or("")} }
                            }
                        }
                    }
                    div { class: "deck-head", span { {app.t(T::ReviewDeck)} } span { {app.t(T::DueShort)} } span { {app.t(T::NewShort)} } span { {app.t(T::TotalShort)} } }
                    for (p, name, due, new, all) in rows {
                        {
                            let mut start = start.clone();
                            let on = deck() .as_ref() == Some(&p);
                            rsx! {
                                button { key: "{p.display()}", class: if on { "deck on" } else { "deck" }, onclick: move |_| start(Some(p.clone())),
                                    span { class: "name", "{name}" }
                                    span { "{due}" }
                                    span { "{new}" }
                                    span { "{all}" }
                                }
                            }
                        }
                    }
                    if decks.is_empty() {
                        div { class: "empty", {app.t(T::ReviewNone)} }
                    }
                    {
                        let mut start = start.clone();
                        rsx! { button { class: "btn primary", disabled: today_total == 0, onclick: move |_| start(None), {app.t(T::ReviewAll)} } }
                    }
                    div { class: "hp-hint", {app.t(T::ReviewHowTo)} }
                }
                section { class: "review-main",
                    if total == 0 {
                        div { class: "review-empty",
                            Icon { name: "check" }
                            p { {app.t(T::ReviewPick)} }
                        }
                    } else if finished {
                        div { class: "review-empty",
                            Icon { name: "check" }
                            h2 { {app.t(T::ReviewDone)} }
                            p {
                                for (g, label, _) in labels {
                                    span { key: "{label:?}", class: "tally", "{app.t(label)}: {graded.read().iter().filter(|x| **x == g).count()}" }
                                }
                            }
                        }
                    } else if let Some((path, card)) = current {
                        {
                            let state = review.state(&path, &card.id).cloned();
                            let is_new = state.is_none();
                            let waits = state.unwrap_or_default().waits(t_now);
                            let q_html = card_html(&app, &card.question, &path);
                            let a_html = card_html(&app, &card.answer, &path);
                            let source = mdr_core::document::file_name(&path);
                            let line = card.line;
                            let open = path.clone();
                            rsx! {
                                div { class: "review-progress",
                                    span { "{at() + 1} / {total}" }
                                    div { class: "read-bar", div { style: "width: {(at() as f64 / total as f64 * 100.0):.1}%" } }
                                }
                                div { class: "flashcard",
                                    div { class: "fc-meta",
                                        span { class: if is_new { "pill new" } else { "pill" }, if is_new { {app.t(T::CardNew)} } else { {app.t(T::CardReview)} } }
                                        span { class: "src", "{source}:{line}" }
                                        button { class: "link-btn", onclick: move |_| app.open_at_line(open.clone(), line), {app.t(T::OpenInDocument)} }
                                    }
                                    div { class: "fc-q markdown-body", SanitizedHtml { html: q_html } }
                                    if revealed() {
                                        hr {}
                                        div { class: "fc-a markdown-body", SanitizedHtml { html: a_html } }
                                    }
                                }
                                if revealed() {
                                    div { class: "grades",
                                        for (k, (g, label, key)) in labels.into_iter().enumerate() {
                                            button { key: "{key}", class: "grade g{key}", onclick: move |_| grade(g),
                                                b { {app.t(label)} }
                                                small { {wait_label(&app, waits[k])} }
                                                kbd { "{key}" }
                                            }
                                        }
                                    }
                                } else {
                                    button { class: "btn primary reveal", onclick: move |_| revealed.set(true), {app.t(T::ShowAnswer)} kbd { {app.t(T::SpaceKey)} } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
