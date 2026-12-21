//! The window: layout, background tasks and overlays.

mod aids;
mod changes;
mod chrome;
mod epub;
mod graph;
mod history;
mod icons;
pub mod notes;
mod palette;
pub mod present;
mod review;
mod settings;
mod sidebar;
mod speech;
mod tasks;
pub mod viewer;
mod welcome;

use crate::bridge::{self, BridgeCmd};
use crate::state::{AppState, MainView, Overlay};
use crate::watch::Watcher;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::settings::{FontFamily, Surface, Theme};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub use icons::Icon;

/// Paths given on the command line, opened at startup.
pub static STARTUP_PATHS: std::sync::OnceLock<Vec<PathBuf>> = std::sync::OnceLock::new();

#[component]
pub fn Root() -> Element {
    let app = use_hook(AppState::new);
    use_context_provider(|| app);
    dioxus::desktop::use_asset_handler("app", crate::assets::serve_app);
    dioxus::desktop::use_asset_handler("local", crate::assets::serve_local);

    let bridge_handle = use_coroutine(move |rx| bridge::run(app, rx));
    use_hook(move || {
        let mut b = app.bridge;
        b.set(Some(bridge_handle));
    });

    // Startup, periodic session saving and the clock for "reloaded … ago".
    use_hook(move || {
        let args = STARTUP_PATHS.get().cloned().unwrap_or_default();
        spawn(async move { app.startup(args) });
        spawn(async move {
            let mut last = String::new();
            loop {
                tokio::time::sleep(Duration::from_secs(3)).await;
                let json = serde_json::to_string(&app.session()).unwrap_or_default();
                if json != last {
                    app.save_session();
                    last = json;
                }
                app.flush_notes();
            }
        });
        spawn(async move {
            let mut clock = app.clock;
            loop {
                tokio::time::sleep(Duration::from_secs(5)).await;
                clock.set(Instant::now());
            }
        });
    });

    // The platform's light or dark preference.
    use_hook(move || {
        spawn_forever(crate::system_theme::watch(move |dark| {
            let mut system_dark = app.system_dark;
            if *system_dark.peek() != dark {
                system_dark.set(dark);
            }
        }));
    });

    // File watching.
    let watcher = use_hook(move || {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<PathBuf>();
        spawn(async move {
            while let Some(first) = rx.recv().await {
                let mut batch = HashSet::from([first]);
                tokio::time::sleep(Duration::from_millis(150)).await;
                while let Ok(p) = rx.try_recv() {
                    batch.insert(p);
                }
                app.on_fs_changes(batch);
            }
        });
        Rc::new(RefCell::new(Watcher::new(tx)))
    });
    use_effect(move || {
        let paths: Vec<PathBuf> = app
            .tabs
            .read()
            .iter()
            .flat_map(|t| {
                let mut v = vec![t.path.clone()];
                if let Some(l) = &t.loaded {
                    v.extend(l.rendered.embeds.iter().cloned());
                }
                v
            })
            .collect();
        let folder = app.folder.read().as_ref().map(|f| f.tree.root.clone());
        watcher.borrow_mut().sync(&paths, folder.as_deref());
    });

    // Window title.
    use_effect(move || {
        let title = match app.active_tab() {
            Some(t) => format!("{} — Markdown Reader", t.name()),
            None => "Markdown Reader".to_string(),
        };
        dioxus::desktop::window().set_title(&title);
    });

    // Focus mode fills the screen: the window is maximized on entry and, if it was not maximized
    // before, given back its size on exit. Every way in and out goes through this signal.
    let was_maximized = use_hook(|| Rc::new(Cell::new(None::<bool>)));
    use_effect(move || {
        let on = *app.focus_mode.read();
        let desktop = dioxus::desktop::window();
        let window = &desktop.window;
        if on {
            if was_maximized.get().is_none() {
                was_maximized.set(Some(window.is_maximized()));
            }
            window.set_maximized(true);
        } else if let Some(before) = was_maximized.take()
            && !before
        {
            window.set_maximized(false);
        }
    });

    // Redraw diagrams when the colour scheme changes.
    let dark = use_memo(move || app.is_dark());
    let first_theme = use_hook(|| Rc::new(Cell::new(true)));
    use_effect(move || {
        let _ = dark();
        if first_theme.replace(false) {
            return;
        }
        app.send(BridgeCmd::Theme);
    });

    let s = app.settings.read();
    let focus = *app.focus_mode.read();
    // "System" resolves here, so the stylesheet needs no media query that the webview may get wrong.
    let theme = match s.theme {
        Theme::Light => "light",
        Theme::Dark => "dark",
        Theme::System if *app.system_dark.read() => "dark",
        Theme::System => "light",
    };
    let surface = match s.surface {
        Surface::Paper => "paper",
        Surface::Sepia => "sepia",
        Surface::Contrast => "contrast",
    };
    let font = match s.font {
        FontFamily::Serif => "serif",
        FontFamily::Sans => "sans",
        FontFamily::Mono => "mono",
    };
    let mut class = format!("app theme-{theme} surface-{surface} font-{font}");
    if !s.wrap_code {
        class.push_str(" nowrap");
    }
    if focus {
        class.push_str(" focus");
    }
    if app.present.read().is_some() {
        class.push_str(" presenting");
    }
    if s.dyslexic_font {
        class.push_str(" aid-dyslexic");
    }
    if s.wide_spacing {
        class.push_str(" aid-spacing");
    }
    let style = format!(
        "--doc-size:{}px;--doc-lh:{};--doc-width:{}ch;--doc-zoom:{}",
        s.font_size, s.line_height, s.width, s.zoom
    );
    let has_tab = app.active.read().is_some();
    let main_view = *app.main_view.read();
    let show_sidebar = s.sidebar_visible && !focus && (has_tab || app.folder.read().is_some());
    drop(s);
    let lang = app.lang().code();
    let overlay = *app.overlay.read();
    let dragging = *app.dragging.read();
    let lightbox = app.lightbox.read().clone();

    rsx! {
        div {
            class,
            style,
            lang,
            onmounted: move |_| {
                let mut ready = app.page_ready;
                ready.set(true);
            },
            ondragover: move |e| {
                e.prevent_default();
                if !*app.dragging.peek() {
                    let mut d = app.dragging;
                    d.set(true);
                }
            },
            ondragleave: move |_| {
                let mut d = app.dragging;
                d.set(false);
            },
            ondrop: move |e| {
                e.prevent_default();
                let mut d = app.dragging;
                d.set(false);
                // A drag that did not come from the file manager has nameless entries; the desktop
                // layer turns those into the last path dropped from outside.
                let paths: Vec<PathBuf> = e
                    .data_transfer()
                    .files()
                    .iter()
                    .map(|f| f.path())
                    .filter(|p| p.is_absolute())
                    .collect();
                app.open_paths(paths);
            },
            chrome::Header {}
            div { class: "body",
                if show_sidebar {
                    sidebar::Sidebar {}
                }
                match main_view {
                    MainView::Graph => rsx! { graph::GraphView {} },
                    MainView::Tasks => rsx! { tasks::TasksView {} },
                    MainView::Review => rsx! { review::ReviewView {} },
                    _ if has_tab => rsx! { viewer::Viewer {} },
                    _ => rsx! { welcome::Welcome {} },
                }
            }
            chrome::StatusBar {}
            match overlay {
                Overlay::Palette(mode) => rsx! { palette::Palette { key: "{mode:?}", mode } },
                Overlay::Settings(section) => rsx! { settings::SettingsDialog { section } },
                Overlay::ExportNotes => rsx! { notes::ExportNotesDialog {} },
                Overlay::Epub => rsx! { epub::EpubDialog {} },
                Overlay::None => rsx! {},
            }
            if dragging {
                div { class: "drop-overlay", {app.t(mdr_core::T::DropNow)} }
            }
            if let Some(src) = lightbox {
                div {
                    class: "lightbox",
                    onclick: move |_| {
                        let mut l = app.lightbox;
                        l.set(None);
                    },
                    img { src, alt: "" }
                }
            }
            chrome::Toasts {}
        }
    }
}
