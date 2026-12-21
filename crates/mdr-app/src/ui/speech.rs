//! The floating player shown while the document is read aloud.

use super::Icon;
use crate::speech::SPEEDS;
use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::{T, i18n::fill};

#[component]
pub fn SpeechPlayer() -> Element {
    let app = use_context::<AppState>();
    let Some(sp) = app.speech.read().clone() else {
        return rsx! {};
    };
    let (speed, voice) = {
        let s = app.settings.read();
        (s.speech_speed, s.speech_voice.clone())
    };
    let pos = fill(
        app.t(T::SpeechSentence),
        &[("i", &(sp.at + 1)), ("n", &sp.sentences.len())],
    );
    let playing = sp.playing;
    let voices = sp.voices.clone();
    let current_voice = voice
        .clone()
        .filter(|v| voices.iter().any(|x| &x.name == v))
        .unwrap_or_default();
    rsx! {
        div { class: "speech-player", role: "region", "aria-label": app.t(T::CmdReadAloud),
            span { class: "sp-wave", class: if playing { "on" } else { "" }, i {} i {} i {} }
            div { class: "sp-text",
                b { {app.t(T::CmdReadAloud)} }
                small { "{pos}" }
            }
            button {
                class: "ib",
                title: app.t(T::SpeechPrev),
                "aria-label": app.t(T::SpeechPrev),
                onclick: move |_| app.step_speech(-1),
                Icon { name: "skip-back" }
            }
            button {
                class: "ib play",
                title: if playing { app.t(T::SpeechPause) } else { app.t(T::SpeechPlay) },
                "aria-label": if playing { app.t(T::SpeechPause) } else { app.t(T::SpeechPlay) },
                onclick: move |_| if playing { app.pause_speech() } else { app.play_speech() },
                if playing { Icon { name: "pause" } } else { Icon { name: "play" } }
            }
            button {
                class: "ib",
                title: app.t(T::SpeechNext),
                "aria-label": app.t(T::SpeechNext),
                onclick: move |_| app.step_speech(1),
                Icon { name: "skip-forward" }
            }
            select {
                "aria-label": app.t(T::SpeechSpeed),
                title: app.t(T::SpeechSpeed),
                onchange: move |e| {
                    if let Ok(v) = e.value().parse::<f32>() {
                        app.update_settings(|s| s.speech_speed = v);
                        app.restart_sentence();
                    }
                },
                for v in SPEEDS {
                    option { key: "{v}", value: "{v}", selected: (v - speed).abs() < 0.01, "{v}×" }
                }
            }
            select {
                class: "sp-voice",
                "aria-label": app.t(T::SpeechVoice),
                title: app.t(T::SpeechVoice),
                onchange: move |e| {
                    let v = e.value();
                    app.update_settings(|s| s.speech_voice = (!v.is_empty()).then_some(v));
                    app.restart_sentence();
                },
                option { value: "", selected: current_voice.is_empty(), {app.t(T::SpeechDefaultVoice)} }
                for v in voices.iter() {
                    option { key: "{v.name}", value: "{v.name}", selected: v.name == current_voice, "{v.name}" }
                }
            }
            button {
                class: "ib",
                title: app.t(T::SpeechStop),
                "aria-label": app.t(T::SpeechStop),
                onclick: move |_| app.stop_speech(),
                Icon { name: "x" }
            }
        }
    }
}
