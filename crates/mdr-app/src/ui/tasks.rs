//! Every task list item of the open folder in one place.

use super::Icon;
use crate::state::{AppState, MainView};
use dioxus::prelude::*;
use mdr_core::tasks::{TaskItem, civil_from_days};
use mdr_core::{T, i18n::fill};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
enum Group {
    File,
    Date,
}

#[derive(Clone, Copy, PartialEq)]
enum Show {
    Pending,
    Done,
    All,
}

/// Today, in days since 1970-01-01, in the computer's time zone.
pub fn today() -> i64 {
    mdr_core::settings::local_day(mdr_core::settings::now())
}

/// "Overdue · 18 Dec", "Today", "Wed 23", "8 Jan".
fn due_label(app: &AppState, day: i64, now: i64) -> (String, &'static str) {
    let lang = app.lang();
    let months: Vec<&str> = T::MonthsShort.get(lang).split(' ').collect();
    let days: Vec<&str> = T::WeekdaysShort.get(lang).split(' ').collect();
    let (_, m, d) = civil_from_days(day);
    let month = months.get(m as usize - 1).copied().unwrap_or("");
    let date = fill(T::DayMonth.get(lang), &[("d", &d), ("m", &month)]);
    if day < now {
        (format!("{} · {date}", app.t(T::Overdue)), "due over")
    } else if day == now {
        (app.t(T::Today).to_string(), "due today")
    } else if day - now < 7 {
        // 1970-01-01 was a Thursday.
        let wd = days
            .get(((day + 3).rem_euclid(7)) as usize)
            .copied()
            .unwrap_or("");
        (format!("{wd} {d}"), "due soon")
    } else {
        (date, "due")
    }
}

#[component]
pub fn TasksView() -> Element {
    let app = use_context::<AppState>();
    let mut group = use_signal(|| Group::File);
    let mut show = use_signal(|| Show::Pending);
    let mut query = use_signal(String::new);
    let mut tag = use_signal(|| None::<String>);
    let Some(data) = app.folder_tasks.read().clone() else {
        return rsx! {
            main { class: "main tasks-view",
                div { class: "empty", style: "margin: 80px auto; max-width: 420px; text-align: center",
                    {app.t(T::TasksNeedFolder)}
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
    let now = today();
    let all: Vec<(PathBuf, String, TaskItem)> = data
        .files
        .iter()
        .flat_map(|(p, sha, items)| {
            items
                .iter()
                .map(move |t| (p.clone(), sha.clone(), t.clone()))
        })
        .collect();
    let pending = all.iter().filter(|t| !t.2.done).count();
    let done = all.len() - pending;
    let mut tags: Vec<String> = all
        .iter()
        .flat_map(|t| {
            t.2.tags
                .iter()
                .map(|x| format!("#{x}"))
                .chain(t.2.people.iter().map(|x| format!("@{x}")))
        })
        .collect();
    tags.sort();
    tags.dedup();
    let q = query().trim().to_lowercase();
    let shown: Vec<&(PathBuf, String, TaskItem)> = all
        .iter()
        .filter(|(_, _, t)| match show() {
            Show::Pending => !t.done,
            Show::Done => t.done,
            Show::All => true,
        })
        .filter(|(_, _, t)| q.is_empty() || t.text.to_lowercase().contains(&q))
        .filter(|(_, _, t)| match tag().as_deref() {
            Some(x) if x.starts_with('#') => t.tags.iter().any(|y| *y == x[1..]),
            Some(x) => t.people.iter().any(|y| *y == x[1..]),
            None => true,
        })
        .collect();

    // Groups: a title, its tasks, and for files how many are done.
    type Row = (PathBuf, String, TaskItem);
    let mut groups: Vec<(String, Vec<&Row>)> = Vec::new();
    match group() {
        Group::File => {
            for t in &shown {
                let rel =
                    t.0.strip_prefix(&root)
                        .unwrap_or(&t.0)
                        .to_string_lossy()
                        .into_owned();
                let title = match &t.2.section {
                    Some(s) => format!("{rel} › {s}"),
                    None => rel,
                };
                match groups.iter_mut().find(|g| g.0 == title) {
                    Some(g) => g.1.push(t),
                    None => groups.push((title, vec![t])),
                }
            }
        }
        Group::Date => {
            let names = [
                T::DueOverdue,
                T::DueToday,
                T::DueWeek,
                T::DueLater,
                T::DueNone,
            ];
            for (k, name) in names.iter().enumerate() {
                let items: Vec<_> = shown
                    .iter()
                    .copied()
                    .filter(|t| {
                        let bucket = match t.2.due {
                            Some(d) if d < now => 0,
                            Some(d) if d == now => 1,
                            Some(d) if d - now < 7 => 2,
                            Some(_) => 3,
                            None => 4,
                        };
                        bucket == k
                    })
                    .collect();
                if !items.is_empty() {
                    groups.push((app.t(*name).to_string(), items));
                }
            }
        }
    }
    let header = fill(
        app.t(T::TasksSummary),
        &[
            ("pending", &pending),
            ("done", &done),
            ("files", &data.files.len()),
        ],
    );
    let pct = if all.is_empty() {
        0.0
    } else {
        done as f64 / all.len() as f64 * 100.0
    };

    rsx! {
        main { class: "main tasks-view",
            div { class: "toolbar",
                div { class: "crumbs", span { class: "cur", {app.t(T::CmdTasks)} } }
                div { class: "spacer" }
                label { class: "graph-search",
                    Icon { name: "search" }
                    input {
                        placeholder: app.t(T::TasksSearch),
                        "aria-label": app.t(T::TasksSearch),
                        initial_value: "{query}",
                        spellcheck: "false",
                        oninput: move |e| query.set(e.value()),
                    }
                }
                button {
                    class: "ib",
                    title: app.t(T::CloseView),
                    "aria-label": app.t(T::CloseView),
                    onclick: move |_| app.show_main(MainView::Doc),
                    Icon { name: "x" }
                }
            }
            div { class: "tasks-head",
                div { class: "summary",
                    b { "{header}" }
                    div { class: "read-bar", div { style: "width: {pct:.1}%" } }
                }
                div { class: "graph-controls",
                    div { class: "scope",
                        button { class: if group() == Group::File { "on" } else { "" }, onclick: move |_| group.set(Group::File), {app.t(T::ByFile)} }
                        button { class: if group() == Group::Date { "on" } else { "" }, onclick: move |_| group.set(Group::Date), {app.t(T::ByDate)} }
                    }
                    div { class: "scope",
                        button { class: if show() == Show::Pending { "on" } else { "" }, onclick: move |_| show.set(Show::Pending), {app.t(T::ShowPending)} }
                        button { class: if show() == Show::Done { "on" } else { "" }, onclick: move |_| show.set(Show::Done), {app.t(T::ShowDone)} }
                        button { class: if show() == Show::All { "on" } else { "" }, onclick: move |_| show.set(Show::All), {app.t(T::FilterAll)} }
                    }
                    if !tags.is_empty() {
                        span { class: "tags",
                            for t in tags {
                                {
                                    let on = tag().as_deref() == Some(t.as_str());
                                    let t2 = t.clone();
                                    rsx! {
                                        button { key: "{t}", class: if on { "chip on" } else { "chip" }, onclick: move |_| tag.set(if on { None } else { Some(t2.clone()) }), "{t}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "tasks-list",
                if groups.is_empty() {
                    div { class: "empty", {app.t(T::NoTasksHere)} }
                }
                for (title, items) in groups {
                    {
                        let n_done = items.iter().filter(|t| t.2.done).count();
                        let n = items.len();
                        rsx! {
                            section { key: "{title}", class: "task-group",
                                div { class: "tg-head",
                                    b { "{title}" }
                                    span { "{n_done}/{n}" }
                                }
                                for (path, sha, t) in items.into_iter().cloned() {
                                    {
                                        let due = t.due.map(|d| due_label(&app, d, now));
                                        let pad = 14 + t.depth * 22;
                                        let (p1, p2, s1) = (path.clone(), path.clone(), sha.clone());
                                        let line = t.line;
                                        let checked = t.done;
                                        rsx! {
                                            div { key: "{path.display()}:{line}", class: if checked { "task done" } else { "task" }, style: "padding-left: {pad}px",
                                                input {
                                                    r#type: "checkbox",
                                                    checked,
                                                    "aria-label": "{t.text}",
                                                    onchange: move |_| app.write_task(None, p1.clone(), Some(s1.clone()), line, !checked, true),
                                                }
                                                span { class: "txt", "{shown_text(&t.text)}" }
                                                if let Some((label, class)) = due {
                                                    span { class, "{label}" }
                                                }
                                                button {
                                                    class: "open",
                                                    title: app.t(T::OpenInDocument),
                                                    onclick: move |_| app.open_at_line(p2.clone(), line),
                                                    {format!("L{line}")}
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                p { class: "hp-hint", {app.t(T::TasksHint)} }
            }
        }
    }
}

/// A task's text without its due date, with links as their labels.
fn shown_text(text: &str) -> String {
    let re = regex::Regex::new(r"\s*(?:📅\s*|\bdue:\s*)\d{4}-\d{2}-\d{2}").expect("valid regex");
    mdr_core::links::plain(&re.replace_all(text, ""))
}
