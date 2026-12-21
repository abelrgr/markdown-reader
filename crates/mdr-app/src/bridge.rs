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
        /// Task list items can be ticked.
        tasks: bool,
        table_labels: TableLabels,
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
    /// Show the block that starts on this line.
    ScrollToLine {
        line: usize,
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
    /// Mark the blocks that changed (an empty list clears the marks).
    Changes {
        items: Vec<mdr_core::diff::Change>,
        labels: ChangeLabels,
        /// Dim what did not change.
        only: bool,
    },
    /// Start or stop showing the document as slides.
    Present {
        on: bool,
    },
    /// Go to another slide: `step` slides on, or slide `to`.
    Slide {
        step: i32,
        to: Option<usize>,
    },
    /// Show or hide all the slides at once.
    Overview {
        on: bool,
    },
    /// Split the document into sentences for reading aloud.
    SpeechCollect,
    /// Highlight the sentence being read (-1: none).
    Speak {
        index: i64,
    },
    /// A side document is (or is no longer) shown; scroll it in step with the main one.
    Side {
        on: bool,
        sync: bool,
    },
    /// The side document's HTML changed.
    SideRendered {
        mermaid: bool,
    },
    /// Draw these highlights.
    Highlights {
        items: Vec<crate::highlights::HlItem>,
    },
    /// Highlight the selected text.
    HighlightHere,
    /// Put copies of the notes beside their blocks for printing, then say when ready.
    PrintNotes,
    /// Printing finished: remove the copies.
    PrintDone,
    /// Go to the next (1) or previous (-1) change.
    ChangeStep {
        step: i32,
    },
}

/// Words for the tools the page adds to tables.
#[derive(Debug, Clone, Serialize)]
pub struct TableLabels {
    pub filter: &'static str,
    pub rows: &'static str,
    pub sort: &'static str,
}

impl TableLabels {
    pub fn new(lang: mdr_core::Lang) -> Self {
        use mdr_core::T;
        Self {
            filter: T::TableFilter.get(lang),
            rows: T::TableRows.get(lang),
            sort: T::TableSort.get(lang),
        }
    }
}

/// Words the page shows next to changes.
#[derive(Debug, Clone, Serialize)]
pub struct ChangeLabels {
    pub added: &'static str,
    pub changed: &'static str,
    pub removed: &'static str,
    pub before: &'static str,
    pub show: &'static str,
    pub hide: &'static str,
}

impl ChangeLabels {
    pub fn new(lang: mdr_core::Lang) -> Self {
        use mdr_core::T;
        Self {
            added: T::ChangeAdded.get(lang),
            changed: T::ChangeChanged.get(lang),
            removed: T::ChangeRemovedN.get(lang),
            before: T::ChangeBefore.get(lang),
            show: T::Show.get(lang),
            hide: T::Hide.get(lang),
        }
    }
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
    /// An image (or diagram) was clicked: it, and every image of the document to go through.
    Image {
        src: String,
        #[serde(default)]
        items: Vec<crate::ui::lightbox::GalleryItem>,
        #[serde(default)]
        index: usize,
    },
    Link {
        href: String,
        #[serde(default)]
        new_tab: bool,
        /// Followed in the side document.
        #[serde(default)]
        side: bool,
        /// Ctrl+Alt+click: open beside.
        #[serde(default)]
        beside: bool,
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
    /// The slide on screen.
    Slide {
        at: usize,
        count: usize,
        #[serde(default)]
        overview: bool,
    },
    /// The document's sentences, and the first one on screen.
    Sentences {
        texts: Vec<String>,
        #[serde(default)]
        start: usize,
    },
    /// The notes are in place for printing.
    #[serde(rename = "printReady")]
    PrintReady,
    /// Highlight selected text.
    Highlight {
        pos: String,
        exact: String,
        #[serde(default)]
        prefix: String,
        color: String,
    },
    /// A highlight was clicked.
    #[serde(rename = "hlClick")]
    HlClick {
        id: u64,
        #[serde(default)]
        x: f64,
        #[serde(default)]
        y: f64,
    },
    /// The link button beside a block was pressed.
    #[serde(rename = "blockLink")]
    BlockLink {
        pos: String,
        #[serde(default)]
        x: f64,
        #[serde(default)]
        y: f64,
    },
    /// A task list item was ticked or unticked.
    Task {
        pos: String,
        checked: bool,
    },
    /// The change now in view (1-based).
    Change {
        current: usize,
    },
    /// The pointer rests on a link to a document (`None`: it left).
    Preview {
        #[serde(default)]
        href: Option<String>,
        #[serde(default)]
        x: f64,
        #[serde(default)]
        y: f64,
        #[serde(default)]
        above: bool,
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
        BridgeMsg::Image { src, items, index } => {
            let gallery = if items.is_empty() {
                crate::ui::lightbox::Gallery {
                    items: vec![crate::ui::lightbox::GalleryItem {
                        src,
                        caption: String::new(),
                    }],
                    index: 0,
                }
            } else {
                let index = index.min(items.len() - 1);
                crate::ui::lightbox::Gallery { items, index }
            };
            app.lightbox.set(Some(gallery));
        }
        BridgeMsg::Link {
            href,
            new_tab,
            side,
            beside,
        } => {
            if side {
                app.follow_side_link(&href);
            } else if beside {
                open_link_beside(app, &href);
            } else {
                follow_link(app, &href, new_tab);
            }
        }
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
                    app.views.write().insert(id, pos.clone());
                }
                app.reading_at(pos.progress, pos.top, &pos.heading);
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
        BridgeMsg::Task { pos, checked } => app.set_task(&pos, checked),
        BridgeMsg::BlockLink { pos, x, y } => app.show_block_link(pos, x, y),
        BridgeMsg::Highlight {
            pos,
            exact,
            prefix,
            color,
        } => app.add_highlight(&pos, &exact, &prefix, &color),
        BridgeMsg::HlClick { id, x, y } => {
            app.hl_pop
                .clone()
                .set(Some(crate::highlights::HlPop { id, x, y }))
        }
        BridgeMsg::Sentences { texts, start } => app.speech_sentences(texts, start),
        BridgeMsg::Slide {
            at,
            count,
            overview,
        } => app.slide_shown(at, count, overview),
        BridgeMsg::PrintReady => {
            dioxus::desktop::window().print();
            app.send(BridgeCmd::PrintDone);
        }
        BridgeMsg::Change { current } => {
            if *app.change_at.peek() != current {
                app.change_at.set(current);
            }
        }
        BridgeMsg::Preview { href, x, y, above } => app.preview_link(href, x, y, above),
        BridgeMsg::System { dark } => {
            if crate::system_theme::use_webview() && *app.system_dark.peek() != dark {
                app.system_dark.set(dark);
            }
        }
    }
}

/// Escape closes the topmost thing that is open.
fn escape(mut app: AppState) {
    if app.hl_pop.peek().is_some() {
        app.hl_pop.set(None);
    } else if app.block_link.peek().is_some() {
        app.block_link.set(None);
    } else if app.present.peek().is_some_and(|p| p.overview) {
        app.send(BridgeCmd::Overview { on: false });
    } else if app.present.peek().is_some() {
        app.stop_present();
    } else if app.speech.peek().is_some() {
        app.stop_speech();
    } else if *app.aids_open.peek() {
        app.aids_open.set(false);
    } else if app.preview.peek().is_some() {
        app.preview.set(None);
    } else if app.note_moving.peek().is_some() {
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
    if let Some(anchor) = href.strip_prefix('#') {
        let anchor = mdr_core::localurl::decode_component(anchor);
        app.go_to_anchor(&current, &anchor);
        return;
    }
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
                app.go_to_anchor(&current, &a);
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

/// Ctrl+Alt+click on a link to a document: show it beside the active one.
fn open_link_beside(app: AppState, href: &str) {
    let Some(current) = app.active_tab() else {
        return;
    };
    let Some(base) = current.path.parent() else {
        return;
    };
    if let Some(target) = mdr_core::localurl::resolve_relative(base, href)
        && mdr_core::document::is_markdown(&target)
        && target.is_file()
    {
        app.open_beside(target);
    } else {
        follow_link(app, href, false);
    }
}
