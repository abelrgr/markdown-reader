//! Messages to and from `assets/bridge.js`, the small script that reports
//! what happens inside the rendered document.

use crate::commands;
use crate::state::{AppState, Overlay, ViewPos};
use dioxus::prelude::*;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "cmd", rename_all = "camelCase")]
pub enum BridgeCmd {
    /// The document HTML changed: restore the scroll, draw diagrams.
    Rendered {
        scroll: f64,
        mermaid: bool,
        anchor: Option<String>,
        version: String,
        /// Positions (`data-sourcepos`) of the blocks notes can be attached to.
        blocks: Vec<String>,
    },
    /// The notes changed: place them, their numbers and highlights again.
    Notes,
    /// Add a note on the selected text, or else on the block being read.
    NoteHere,
    /// Start or stop choosing a block with the mouse.
    Pick {
        on: bool,
    },
    ScrollToBlock {
        pos: String,
    },
    ScrollToNote {
        id: u64,
    },
    /// The colour scheme changed: redraw diagrams.
    Theme,
    ScrollTo {
        id: String,
    },
    Find {
        query: String,
        step: i32,
    },
    FindClear,
    /// Ask for the article's current HTML (diagrams included) to export it.
    GetHtml,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum BridgeMsg {
    Key {
        combo: String,
    },
    Copy {
        text: String,
    },
    Image {
        src: String,
    },
    Link {
        href: String,
        #[serde(default)]
        new_tab: bool,
    },
    Scroll {
        top: f64,
        progress: f64,
        active: String,
    },
    Find {
        current: usize,
        total: usize,
    },
    Html {
        html: String,
    },
    System {
        dark: bool,
    },
    Log {
        text: String,
    },
    /// Add a note on a block, on the selected text inside it if any.
    #[serde(rename = "addNote")]
    AddNote {
        pos: String,
        #[serde(default)]
        exact: Option<String>,
        #[serde(default)]
        prefix: String,
    },
    /// The block chosen for a note being moved (`None`: cancelled).
    Pick {
        #[serde(default)]
        pos: Option<String>,
    },
}

/// Runs for the life of the window: forwards commands to the script and
/// handles what it reports.
pub async fn run(app: AppState, mut rx: UnboundedReceiver<BridgeCmd>) {
    // The page must be loaded before the script can open its channel back.
    while !*app.page_ready.peek() {
        tokio::time::sleep(std::time::Duration::from_millis(16)).await;
    }
    let mut eval = document::eval(crate::assets::BRIDGE_JS);
    loop {
        tokio::select! {
            cmd = rx.next() => match cmd {
                Some(cmd) => { let _ = eval.send(cmd); }
                None => break,
            },
            msg = eval.recv::<serde_json::Value>() => match msg {
                Ok(v) => match serde_json::from_value::<BridgeMsg>(v) {
                    Ok(m) => handle(app, m),
                    Err(_) => continue,
                },
                Err(_) => break,
            },
        }
    }
}

fn handle(mut app: AppState, msg: BridgeMsg) {
    match msg {
        BridgeMsg::Key { combo } => {
            if combo == "escape" {
                escape(app);
            } else if let Some(cmd) = commands::for_shortcut(&combo) {
                commands::run(app, cmd);
            }
        }
        BridgeMsg::Copy { text } => {
            if let Ok(mut cb) = arboard::Clipboard::new() {
                let _ = cb.set_text(text);
            }
        }
        BridgeMsg::Image { src } => app.lightbox.set(Some(src)),
        BridgeMsg::Link { href, new_tab } => follow_link(app, &href, new_tab),
        BridgeMsg::Scroll {
            top,
            progress,
            active,
        } => {
            let current = *app.active.peek();
            if let Some(id) = current {
                let pos = ViewPos {
                    top,
                    progress,
                    heading: active,
                };
                if app.views.peek().get(&id) != Some(&pos) {
                    app.views.write().insert(id, pos);
                }
            }
        }
        BridgeMsg::Find { current, total } => {
            let mut f = app.find.write();
            f.current = current;
            f.total = total;
        }
        BridgeMsg::Html { html } => crate::commands::export_html(app, html),
        BridgeMsg::Log { text } => {
            if cfg!(debug_assertions) {
                eprintln!("[bridge] {text}");
            }
        }
        BridgeMsg::AddNote { pos, exact, prefix } => {
            app.add_note_at(&pos, exact.map(|e| (e, prefix)));
        }
        BridgeMsg::Pick { pos } => app.pick_block(pos),
        BridgeMsg::System { dark } => {
            if crate::system_theme::use_webview() && *app.system_dark.peek() != dark {
                app.system_dark.set(dark);
            }
        }
    }
}

/// Escape closes the topmost thing that is open.
fn escape(mut app: AppState) {
    if app.note_moving.peek().is_some() {
        app.cancel_moving_note();
    } else if app.lightbox.peek().is_some() {
        app.lightbox.set(None);
    } else if *app.overlay.peek() != Overlay::None {
        app.overlay.set(Overlay::None);
    } else if app.find.peek().open {
        commands::close_find(app);
    } else if *app.focus_mode.peek() {
        app.focus_mode.set(false);
    }
}

fn follow_link(app: AppState, href: &str, new_tab: bool) {
    let lower = href.trim().to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
    {
        let _ = opener::open(href.trim());
        return;
    }
    let Some(current) = app.active_tab() else {
        return;
    };
    let base = current
        .path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let Some(target) = mdr_core::localurl::resolve_relative(&base, href) else {
        return;
    };
    let anchor = href
        .split_once('#')
        .map(|(_, a)| mdr_core::localurl::decode_component(a))
        .filter(|a| !a.is_empty());
    if target.is_dir() {
        app.open_folder(target);
    } else if mdr_core::document::is_markdown(&target) {
        if target == current.path {
            if let Some(a) = anchor {
                app.send(BridgeCmd::ScrollTo { id: a });
            }
        } else {
            app.open_at(
                target,
                anchor,
                if new_tab { None } else { Some(current.id) },
            );
        }
    } else if target.exists() {
        let _ = opener::open(&target);
    } else {
        let name = mdr_core::document::file_name(&target);
        app.toast(
            mdr_core::i18n::fill(app.t(mdr_core::T::ErrNotFound), &[("name", &name)]),
            true,
        );
    }
}
