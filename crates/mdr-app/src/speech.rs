//! Reading the document aloud, sentence by sentence, with `spd-say`. The page splits the text into
//! sentences and highlights the one being read; this side speaks them in turn.

use crate::bridge::BridgeCmd;
use crate::state::AppState;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::speech::Voice;
use mdr_core::{Lang, T};
use std::process::{Child, Stdio};
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// Increases whenever what is being spoken changes; a speaking loop stops when it no longer
/// matches the value it started with.
static TURN: AtomicU64 = AtomicU64::new(0);
static CHILD: Mutex<Option<Child>> = Mutex::new(None);

#[derive(Clone, Debug, PartialEq)]
pub struct Speech {
    pub sentences: Rc<Vec<String>>,
    pub at: usize,
    pub playing: bool,
    pub lang: Lang,
    pub voices: Rc<Vec<Voice>>,
}

pub const SPEEDS: [f32; 6] = [0.75, 1.0, 1.25, 1.5, 1.75, 2.0];

fn stop_child() {
    if let Ok(mut c) = CHILD.lock()
        && let Some(mut child) = c.take()
    {
        let _ = child.kill();
        let _ = child.wait();
    }
    mdr_core::speech::cancel();
}

/// Speaks one sentence and waits until it is done (or stopped).
fn say(text: &str, lang: Lang, speed: f32, voice: Option<&str>) -> bool {
    let mdr_core::speech::Utterance { mut command, stdin } =
        mdr_core::speech::utterance(text, lang, speed, voice);
    command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        use std::io::Write;
        let _ = pipe.write_all(text.as_bytes());
        // Dropping the pipe ends the input, so the program starts speaking.
    }
    let id = child.id();
    if let Ok(mut c) = CHILD.lock() {
        *c = Some(child);
    }
    // Wait without holding the lock, so stopping can kill it.
    loop {
        std::thread::sleep(std::time::Duration::from_millis(40));
        let Ok(mut c) = CHILD.lock() else {
            return false;
        };
        match c.as_mut() {
            Some(ch) if ch.id() == id => match ch.try_wait() {
                Ok(Some(status)) => {
                    c.take();
                    return status.success();
                }
                Ok(None) => continue,
                Err(_) => return false,
            },
            _ => return false,
        }
    }
}

impl AppState {
    /// Starts reading the active document aloud from what is on screen, or stops.
    pub fn toggle_read_aloud(self) {
        if self.speech.peek().is_some() {
            self.stop_speech();
            return;
        }
        let lang = self.lang();
        spawn_forever(async move {
            let ok = tokio::task::spawn_blocking(mdr_core::speech::available)
                .await
                .unwrap_or(false);
            if ok {
                self.send(BridgeCmd::SpeechCollect);
            } else {
                self.toast(T::SpeechMissing.get(lang).to_string(), true);
            }
        });
    }

    /// The page's sentences, and the first one on screen.
    pub fn speech_sentences(mut self, texts: Vec<String>, start: usize) {
        if texts.is_empty() {
            return;
        }
        let lang = mdr_core::speech::guess_lang(&texts.join(" "));
        self.speech.set(Some(Speech {
            at: start.min(texts.len() - 1),
            sentences: Rc::new(texts),
            playing: true,
            lang,
            voices: Rc::new(Vec::new()),
        }));
        self.speak();
        spawn_forever(async move {
            let voices = tokio::task::spawn_blocking(move || mdr_core::speech::voices(lang))
                .await
                .unwrap_or_default();
            if let Some(s) = self.speech.write().as_mut() {
                s.voices = Rc::new(voices);
            }
        });
    }

    /// Speaks from the current sentence on, while playing.
    fn speak(mut self) {
        let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
        spawn_forever(async move {
            loop {
                let next = self.speech.peek().as_ref().and_then(|s| {
                    (s.playing && s.at < s.sentences.len())
                        .then(|| (s.sentences[s.at].clone(), s.at, s.lang))
                });
                let Some((text, at, lang)) = next else {
                    return;
                };
                self.send(BridgeCmd::Speak { index: at as i64 });
                let (speed, voice) = {
                    let s = self.settings.peek();
                    (s.speech_speed, s.speech_voice.clone())
                };
                tokio::task::spawn_blocking(move || say(&text, lang, speed, voice.as_deref()))
                    .await
                    .ok();
                if TURN.load(Ordering::SeqCst) != turn {
                    return;
                }
                let mut sp = self.speech.write();
                let Some(s) = sp.as_mut() else { return };
                if s.at + 1 >= s.sentences.len() {
                    drop(sp);
                    self.stop_speech();
                    return;
                }
                s.at += 1;
            }
        });
    }

    pub fn pause_speech(mut self) {
        TURN.fetch_add(1, Ordering::SeqCst);
        stop_child();
        if let Some(s) = self.speech.write().as_mut() {
            s.playing = false;
        }
    }

    pub fn play_speech(mut self) {
        if let Some(s) = self.speech.write().as_mut() {
            s.playing = true;
        }
        self.speak();
    }

    /// Goes to the next (1) or previous (-1) sentence.
    pub fn step_speech(mut self, step: i64) {
        let playing = {
            let mut sp = self.speech.write();
            let Some(s) = sp.as_mut() else { return };
            let last = s.sentences.len() as i64 - 1;
            s.at = (s.at as i64 + step).clamp(0, last) as usize;
            s.playing
        };
        TURN.fetch_add(1, Ordering::SeqCst);
        stop_child();
        if playing {
            self.speak();
        } else if let Some(s) = self.speech.peek().as_ref() {
            self.send(BridgeCmd::Speak { index: s.at as i64 });
        }
    }

    /// Settings changed while speaking: start the current sentence again with them.
    pub fn restart_sentence(self) {
        if self.speech.peek().as_ref().is_some_and(|s| s.playing) {
            TURN.fetch_add(1, Ordering::SeqCst);
            stop_child();
            self.speak();
        }
    }

    pub fn stop_speech(mut self) {
        TURN.fetch_add(1, Ordering::SeqCst);
        let was = self.speech.peek().is_some();
        if was {
            self.speech.set(None);
            self.send(BridgeCmd::Speak { index: -1 });
            std::thread::spawn(stop_child);
        }
    }
}
