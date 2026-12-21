//! Presentation mode: the document as full-screen slides, split at `---` lines (or else at
//! level-2 headings). The bridge groups the page into slides and moves between them; this shows
//! the counter and the controls.

use super::Icon;
use crate::bridge::BridgeCmd;
use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::T;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Present {
    pub at: usize,
    pub count: usize,
    pub overview: bool,
}

#[component]
pub fn PresentControls() -> Element {
    let app = use_context::<AppState>();
    let Some(p) = *app.present.read() else {
        return rsx! {};
    };
    let n = p.count.max(1);
    rsx! {
        div { class: "present-bar", role: "toolbar", "aria-label": app.t(T::CmdPresent),
            button {
                class: "ib",
                title: app.t(T::SlidePrev),
                "aria-label": app.t(T::SlidePrev),
                onclick: move |_| app.send(BridgeCmd::Slide { step: -1, to: None }),
                Icon { name: "chevron-left" }
            }
            span { class: "count", "aria-live": "polite", "{p.at + 1} / {n}" }
            button {
                class: "ib",
                title: app.t(T::SlideNext),
                "aria-label": app.t(T::SlideNext),
                onclick: move |_| app.send(BridgeCmd::Slide { step: 1, to: None }),
                Icon { name: "chevron-right" }
            }
            button {
                class: if p.overview { "ib on" } else { "ib" },
                title: app.t(T::SlideOverview),
                "aria-label": app.t(T::SlideOverview),
                "aria-pressed": "{p.overview}",
                onclick: move |_| app.send(BridgeCmd::Overview { on: !p.overview }),
                Icon { name: "grid" }
            }
            button {
                class: "ib",
                title: app.t(T::ExitPresent),
                "aria-label": app.t(T::ExitPresent),
                onclick: move |_| app.stop_present(),
                Icon { name: "x" }
            }
        }
        div { class: "present-progress",
            div { style: "width: {(p.at + 1) as f64 / n as f64 * 100.0:.1}%" }
        }
    }
}

impl AppState {
    pub fn start_present(mut self) {
        if self.active_tab().is_none() || self.present.peek().is_some() {
            return;
        }
        self.stop_speech();
        self.aids_open.set(false);
        self.present.set(Some(Present::default()));
        dioxus::desktop::window().set_fullscreen(true);
        self.send(BridgeCmd::Present { on: true });
    }

    pub fn stop_present(mut self) {
        if self.present.peek().is_none() {
            return;
        }
        self.present.set(None);
        dioxus::desktop::window().set_fullscreen(false);
        self.send(BridgeCmd::Present { on: false });
    }

    /// What the page reports: the slide on screen, how many there are and whether the overview
    /// is open.
    pub fn slide_shown(mut self, at: usize, count: usize, overview: bool) {
        let next = Present {
            at,
            count,
            overview,
        };
        if self.present.peek().is_some_and(|p| p != next) {
            self.present.set(Some(next));
        }
    }
}
