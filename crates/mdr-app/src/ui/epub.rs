//! Exporting a document or the whole folder as an EPUB book.

use super::Icon;
use crate::state::{AppState, Overlay, ToastAction};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::epub::{Book, Chapter};
use mdr_core::{T, i18n::fill};
use std::path::PathBuf;

const COVERS: [&str; 4] = ["#2B57D6", "#1D7A4B", "#8A3FB8", "#1D1C1A"];

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Doc,
    Folder,
}

#[component]
pub fn EpubDialog() -> Element {
    let mut app = use_context::<AppState>();
    let folder_files: Vec<PathBuf> = app
        .folder
        .read()
        .as_ref()
        .map(|f| f.tree.files.clone())
        .unwrap_or_default();
    let active = app.active_tab().map(|t| t.path);
    let start_scope = if active.is_some() || folder_files.is_empty() {
        Scope::Doc
    } else {
        Scope::Folder
    };
    let mut scope = use_signal(|| start_scope);
    let files_init = folder_files.clone();
    let mut chapters = use_signal(move || {
        files_init
            .into_iter()
            .map(|p| (p, true))
            .collect::<Vec<_>>()
    });
    let default_title = match (&active, app.folder.read().as_ref()) {
        (Some(p), _) if start_scope == Scope::Doc => app
            .active_tab()
            .and_then(|t| t.loaded.as_ref().and_then(|l| l.rendered.title.clone()))
            .unwrap_or_else(|| mdr_core::document::file_name(p)),
        (_, Some(f)) => mdr_core::document::file_name(&f.tree.root),
        _ => String::new(),
    };
    let mut title = use_signal(move || default_title);
    let mut author = use_signal(String::new);
    let lang = app.lang().code().to_string();
    let mut book_lang = use_signal(move || lang);
    let mut cover = use_signal(|| 0usize);
    let mut with_notes = use_signal(|| true);

    let included: Vec<PathBuf> = match scope() {
        Scope::Doc => active.clone().into_iter().collect(),
        Scope::Folder => chapters
            .read()
            .iter()
            .filter(|(_, on)| *on)
            .map(|(p, _)| p.clone())
            .collect(),
    };
    let slug: String = title()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let file_name = format!("{}.epub", if slug.is_empty() { "book" } else { &slug });
    let root = app.folder.read().as_ref().map(|f| f.tree.root.clone());
    let n_folder = folder_files.len();
    let count_label = fill(app.t(T::EpubChapters), &[("n", &included.len())]);

    let export = {
        let included = included.clone();
        let file_name = file_name.clone();
        move |_| {
            app.overlay.set(Overlay::None);
            let lang = app.lang();
            let opts: Vec<(PathBuf, mdr_core::render::RenderOptions)> = included
                .iter()
                .map(|p| {
                    let mut o = app.render_options(p);
                    o.wiki = app.wiki_for(p);
                    (p.clone(), o)
                })
                .collect();
            let notes: Vec<Vec<(String, String)>> = included
                .iter()
                .map(|p| {
                    if !with_notes() {
                        return Vec::new();
                    }
                    app.notes
                        .peek()
                        .of(p)
                        .iter()
                        .filter(|n| !n.text.trim().is_empty())
                        .map(|n| {
                            let about = n
                                .quote
                                .as_ref()
                                .map(|q| q.exact.clone())
                                .or_else(|| n.block.as_ref().map(|b| b.excerpt.clone()))
                                .unwrap_or_default();
                            (about, n.text.clone())
                        })
                        .collect()
                })
                .collect();
            let (t, a, l, c) = (title(), author(), book_lang(), COVERS[cover()].to_string());
            let dir = included
                .first()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()));
            let name = file_name.clone();
            spawn_forever(async move {
                let mut dialog = rfd::AsyncFileDialog::new()
                    .set_file_name(name)
                    .add_filter("EPUB", &["epub"]);
                if let Some(d) = dir {
                    dialog = dialog.set_directory(d);
                }
                let Some(target) = dialog.save_file().await else {
                    return;
                };
                let out = target.path().to_path_buf();
                let o2 = out.clone();
                let res = tokio::task::spawn_blocking(move || {
                    let chapters = opts
                        .into_iter()
                        .zip(notes)
                        .filter_map(|((p, o), notes)| {
                            let doc = mdr_core::document::load(&p).ok()?;
                            let r = mdr_core::render::render(&doc.text, &o);
                            Some(Chapter {
                                title: r
                                    .title
                                    .clone()
                                    .unwrap_or_else(|| mdr_core::document::file_name(&p)),
                                html: r.html,
                                source: p,
                                notes,
                            })
                        })
                        .collect();
                    let book = Book {
                        title: t,
                        author: a,
                        lang: l,
                        cover: c,
                        chapters,
                        local_prefix: crate::assets::LOCAL_PREFIX.to_string(),
                        notes_title: T::Notes.get(lang).to_string(),
                    };
                    mdr_core::epub::write(&book, &o2)
                })
                .await;
                match res {
                    Ok(Ok(_)) => {
                        let name = mdr_core::document::file_name(&out);
                        app.toast_with(
                            fill(T::Exported.get(lang), &[("name", &name)]),
                            ToastAction::Reveal { path: out },
                        );
                    }
                    Ok(Err(e)) => app.toast(fill(T::ErrSave.get(lang), &[("detail", &e)]), true),
                    Err(e) => app.toast(fill(T::ErrSave.get(lang), &[("detail", &e)]), true),
                }
            });
        }
    };

    rsx! {
        div { class: "scrim", onclick: move |_| app.overlay.set(Overlay::None) }
        div { class: "dialog export-notes epub-dialog", role: "dialog", "aria-label": app.t(T::CmdEpub),
            div { class: "ed-head",
                h2 { {app.t(T::CmdEpub)} }
                p { {app.t(T::EpubSub)} }
            }
            div { class: "epub-cols",
                div { class: "epub-left",
                    div { class: "scope",
                        button { class: if scope() == Scope::Doc { "on" } else { "" }, disabled: active.is_none(), onclick: move |_| scope.set(Scope::Doc), {app.t(T::EpubThisDoc)} }
                        button {
                            class: if scope() == Scope::Folder { "on" } else { "" },
                            disabled: n_folder == 0,
                            onclick: move |_| scope.set(Scope::Folder),
                            {fill(app.t(T::EpubWholeFolder), &[("n", &n_folder)])}
                        }
                    }
                    div { class: "group-label spaced", span { "{count_label}" } }
                    div { class: "epub-chapters",
                        if scope() == Scope::Doc {
                            if let Some(p) = active.clone() {
                                div { class: "epub-ch on", span { class: "num", "1" } span { class: "name", "{mdr_core::document::file_name(&p)}" } }
                            }
                        } else {
                            for (k, (p, on)) in chapters.read().clone().into_iter().enumerate() {
                                {
                                    let name = match &root {
                                        Some(r) => p.strip_prefix(r).unwrap_or(&p).to_string_lossy().into_owned(),
                                        None => mdr_core::document::file_name(&p),
                                    };
                                    let len = n_folder;
                                    rsx! {
                                        div { key: "{p.display()}", class: if on { "epub-ch on" } else { "epub-ch" },
                                            input { r#type: "checkbox", checked: on, "aria-label": "{name}", onchange: move |e| chapters.write()[k].1 = e.checked() }
                                            span { class: "name", "{name}" }
                                            button { class: "ib sm", disabled: k == 0, title: app.t(T::MoveUp), "aria-label": app.t(T::MoveUp), onclick: move |_| chapters.write().swap(k, k - 1), Icon { name: "chevron-up" } }
                                            button { class: "ib sm", disabled: k + 1 >= len, title: app.t(T::MoveDown), "aria-label": app.t(T::MoveDown), onclick: move |_| chapters.write().swap(k, k + 1), Icon { name: "chevron-down" } }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    p { class: "hp-hint", {app.t(T::EpubLinksHint)} }
                }
                div { class: "epub-right",
                    div { class: "epub-cover", style: "background: {COVERS[cover()]}",
                        b { "{title}" }
                        small { "{author}" }
                    }
                    div { class: "swatches",
                        for (k, c) in COVERS.iter().enumerate() {
                            button { key: "{c}", class: if cover() == k { "sw on" } else { "sw" }, style: "background: {c}", "aria-label": "{c}", onclick: move |_| cover.set(k) }
                        }
                    }
                    label { class: "field", span { {app.t(T::EpubTitle)} } input { initial_value: "{title}", oninput: move |e| title.set(e.value()) } }
                    label { class: "field", span { {app.t(T::EpubAuthor)} } input { initial_value: "{author}", oninput: move |e| author.set(e.value()) } }
                    label { class: "field", span { {app.t(T::EpubLanguage)} } input { initial_value: "{book_lang}", oninput: move |e| book_lang.set(e.value()) } }
                    label { class: "check", input { r#type: "checkbox", checked: with_notes(), onchange: move |e| with_notes.set(e.checked()) } {app.t(T::EpubWithNotes)} }
                }
            }
            div { class: "ed-foot",
                span { class: "saved-as", {app.t(T::SavedAs)} " " b { "{file_name}" } }
                button { class: "btn", onclick: move |_| app.overlay.set(Overlay::None), {app.t(T::Cancel)} }
                button { class: "btn primary", disabled: included.is_empty() || title().trim().is_empty(), onclick: export, {app.t(T::ExportAction)} }
            }
        }
    }
}
