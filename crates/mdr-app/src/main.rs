//! Markdown Reader: a fast, safe Markdown reader for the desktop.

#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod assets;
mod bridge;
mod commands;
mod edit;
mod highlights;
mod history;
mod links;
mod notes;
mod reading;
mod side;
mod speech;
mod state;
mod system_theme;
mod ui;
mod watch;

use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use std::path::PathBuf;

fn main() {
    let args: Vec<PathBuf> = std::env::args_os()
        .skip(1)
        .filter(|a| !a.to_string_lossy().starts_with('-'))
        .map(PathBuf::from)
        .collect();
    let _ = ui::STARTUP_PATHS.set(args);
    // Load the syntax definitions while the window opens.
    std::thread::spawn(mdr_core::highlight::warm_up);

    let mut window = WindowBuilder::new()
        .with_title("Markdown Reader")
        .with_inner_size(LogicalSize::new(1200.0, 820.0))
        .with_min_inner_size(LogicalSize::new(520.0, 360.0));
    if let Some(icon) = assets::window_icon() {
        window = window.with_window_icon(Some(icon));
    }

    let mut cfg = Config::new()
        .with_window(window)
        .with_custom_head(assets::head())
        .with_background_color(if starts_dark() {
            (20, 20, 19, 255)
        } else {
            (244, 243, 240, 255)
        })
        .with_disable_context_menu(!cfg!(debug_assertions));
    if let Some(dir) = state::store().map(|s| s.dir().join("webview")) {
        cfg = cfg.with_data_directory(dir);
    }
    #[cfg(not(target_os = "macos"))]
    {
        cfg = cfg.with_menu(None);
    }

    dioxus::LaunchBuilder::desktop()
        .with_cfg(cfg)
        .launch(ui::Root);
}

/// Whether the window opens dark, so it does not flash light before the page paints.
fn starts_dark() -> bool {
    use mdr_core::settings::Theme;
    let theme = state::store()
        .map(|s| s.load_settings().theme)
        .unwrap_or(Theme::System);
    match theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::System => system_theme::initial() == Some(true),
    }
}
