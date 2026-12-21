//! The operating system's light or dark preference.
//!
//! The webview's `prefers-color-scheme` is not reliable: WebKitGTK only reads the GTK theme name, so
//! desktops that announce dark mode through the XDG portal (Cinnamon's "Mint-Y-Dark-Aqua", for one) are
//! reported as light. The app asks the platform directly and only falls back to the webview when the
//! platform has no answer.

use futures_util::StreamExt;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

static INITIAL: OnceLock<Option<bool>> = OnceLock::new();
/// True while the platform gives a definite answer; the webview's report is then ignored.
static NATIVE: AtomicBool = AtomicBool::new(false);

fn to_dark(mode: dark_light::Mode) -> Option<bool> {
    match mode {
        dark_light::Mode::Dark => Some(true),
        dark_light::Mode::Light => Some(false),
        dark_light::Mode::Unspecified => None,
    }
}

/// The preference at startup, asked once. `None` when the platform does not say.
pub fn initial() -> Option<bool> {
    *INITIAL.get_or_init(|| {
        let dark = dark_light::detect().ok().and_then(to_dark);
        NATIVE.store(dark.is_some(), Ordering::Relaxed);
        dark
    })
}

/// Whether the webview's `prefers-color-scheme` should be used instead of the platform.
pub fn use_webview() -> bool {
    !NATIVE.load(Ordering::Relaxed)
}

/// Calls `on_change` with each new platform preference until the platform stops reporting.
pub async fn watch(mut on_change: impl FnMut(bool)) {
    let Ok(mut changes) = dark_light::stream() else {
        return;
    };
    while let Some(mode) = changes.next().await {
        let dark = to_dark(mode);
        NATIVE.store(dark.is_some(), Ordering::Relaxed);
        if let Some(dark) = dark {
            on_change(dark);
        }
    }
}
