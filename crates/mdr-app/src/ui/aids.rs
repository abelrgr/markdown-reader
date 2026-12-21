//! Reading aids: a ruler that follows the pointer, dimming the rest of the page, a font for
//! readers with dyslexia and wider spacing. The toolbar's "Aa" button opens them.

use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::T;
use mdr_core::settings::{RULER_LINES_RANGE, Settings};

type Get = fn(&Settings) -> bool;
type Set = fn(&mut Settings, bool);

#[component]
pub fn AidsPopover() -> Element {
    let app = use_context::<AppState>();
    let mut open = app.aids_open;
    let s = app.settings.read().clone();
    let aids: [(T, T, Get, Set); 4] = [
        (
            T::AidRuler,
            T::AidRulerHelp,
            |s| s.ruler,
            |s, v| s.ruler = v,
        ),
        (
            T::AidDim,
            T::AidDimHelp,
            |s| s.dim_rest,
            |s, v| s.dim_rest = v,
        ),
        (
            T::AidDyslexic,
            T::AidDyslexicHelp,
            |s| s.dyslexic_font,
            |s, v| s.dyslexic_font = v,
        ),
        (
            T::AidSpacing,
            T::AidSpacingHelp,
            |s| s.wide_spacing,
            |s, v| s.wide_spacing = v,
        ),
    ];
    let lines = s.ruler_lines;
    let lines_label = if lines == 1 {
        app.t(T::OneLine).to_string()
    } else {
        mdr_core::i18n::fill(app.t(T::NLines), &[("n", &lines)])
    };
    rsx! {
        div { class: "aids-scrim", onclick: move |_| open.set(false) }
        div { class: "aids-pop", role: "dialog", "aria-label": app.t(T::ReadingAids),
            h3 { {app.t(T::ReadingAids)} }
            for (label, help, get, set) in aids {
                {
                    let on = get(&s);
                    rsx! {
                        div { key: "{label:?}", class: "toggle-row",
                            span { class: "txt",
                                b { {app.t(label)} }
                                small { {app.t(help)} }
                            }
                            button {
                                class: if on { "switch on" } else { "switch" },
                                role: "switch",
                                "aria-checked": "{on}",
                                "aria-label": app.t(label),
                                onclick: move |_| app.update_settings(|s| set(s, !on)),
                                i {}
                            }
                        }
                    }
                }
            }
            label { class: "slider",
                span { {app.t(T::RulerHeight)} }
                input {
                    r#type: "range",
                    min: "{RULER_LINES_RANGE.0}",
                    max: "{RULER_LINES_RANGE.1}",
                    step: "1",
                    value: "{lines}",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<u8>() {
                            app.update_settings(|s| s.ruler_lines = v);
                        }
                    },
                }
                output { "{lines_label}" }
            }
        }
    }
}

/// The band that follows the pointer; the bridge moves it.
#[component]
pub fn ReadingRuler() -> Element {
    let app = use_context::<AppState>();
    let s = app.settings.read();
    if !(s.ruler || s.dim_rest) {
        return rsx! {};
    }
    let mut class = String::from("ruler-layer");
    if s.ruler {
        class.push_str(" band");
    }
    if s.dim_rest {
        class.push_str(" dim");
    }
    let style = format!("--ruler-lines: {}", s.ruler_lines);
    rsx! {
        div { class: "ruler-clip", "aria-hidden": "true",
            div { class, style,
                div { class: "shade top" }
                div { class: "ruler" }
                div { class: "shade bottom" }
            }
        }
    }
}
