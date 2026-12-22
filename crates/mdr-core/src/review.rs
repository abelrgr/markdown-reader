//! Flashcards from the user's own Markdown, reviewed with spaced repetition. Stored in
//! `review.json`; nothing leaves the computer.
//!
//! A card is a line `Question :: Answer`, or a heading tagged `#card` (or `#tarjeta`): the heading
//! is the question and its section the answer.

use crate::render::sha256_hex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// Fingerprint of the question, so the card keeps its schedule when the answer is edited.
    pub id: String,
    /// Markdown.
    pub question: String,
    pub answer: String,
    /// 1-based line.
    pub line: usize,
    /// From a `Q :: A` line (else from a tagged heading).
    pub inline: bool,
}

static INLINE: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"^\s*(?:[-*+]\s+)?(.+?)\s+::\s+(.+?)\s*$").expect("valid"));
static CODE: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"`[^`]*`").expect("valid"));
static TAG: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"\s#(?:card|tarjeta|flashcard)\b").expect("valid"));

/// The cards of a Markdown source, outside fenced code.
pub fn cards(text: &str) -> Vec<Card> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut fence: Option<&str> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let t = line.trim_start();
        if let Some(f) = fence {
            if t.starts_with(f) {
                fence = None;
            }
            i += 1;
            continue;
        }
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = Some(&t[..3]);
            i += 1;
            continue;
        }
        let level = line.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&level) && line[level..].starts_with(' ') && TAG.is_match(line) {
            let question = TAG.replace_all(line[level..].trim(), "").trim().to_string();
            let mut j = i + 1;
            let mut inner_fence: Option<&str> = None;
            while j < lines.len() {
                let lt = lines[j].trim_start();
                if let Some(f) = inner_fence {
                    if lt.starts_with(f) {
                        inner_fence = None;
                    }
                } else if lt.starts_with("```") || lt.starts_with("~~~") {
                    inner_fence = Some(&lt[..3]);
                } else {
                    let l = lines[j].chars().take_while(|&c| c == '#').count();
                    if (1..=level).contains(&l) && lines[j][l..].starts_with(' ') {
                        break;
                    }
                }
                j += 1;
            }
            let answer = lines[i + 1..j].join("\n").trim().to_string();
            out.push(card(question, answer, i + 1, false));
            i = j;
            continue;
        }
        let outside_code = CODE.replace_all(line, "");
        if !t.starts_with('|')
            && outside_code.contains(" :: ")
            && let Some(c) = INLINE.captures(line)
        {
            out.push(card(c[1].to_string(), c[2].to_string(), i + 1, true));
        }
        i += 1;
    }
    out
}

fn card(question: String, answer: String, line: usize, inline: bool) -> Card {
    Card {
        id: sha256_hex(&crate::render::normalize_space(&question))[..16].to_string(),
        question,
        answer,
        line,
        inline,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Again,
    Hard,
    Good,
    Easy,
}

impl Grade {
    pub const ALL: [Grade; 4] = [Grade::Again, Grade::Hard, Grade::Good, Grade::Easy];
}

/// Where a card is in its schedule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CardState {
    /// When it is due, in seconds since the Unix epoch.
    pub due: u64,
    /// Days between reviews (0 while still being learned).
    pub interval: f64,
    pub ease: f64,
    pub reps: u32,
    pub lapses: u32,
}

impl Default for CardState {
    fn default() -> Self {
        Self {
            due: 0,
            interval: 0.0,
            ease: 2.5,
            reps: 0,
            lapses: 0,
        }
    }
}

const MIN: u64 = 60;
const DAY: u64 = 86_400;

impl CardState {
    /// The schedule after answering with `g` at `now`.
    pub fn answer(&self, g: Grade, now: u64) -> CardState {
        let mut s = self.clone();
        let (wait, interval) = if self.interval < 1.0 {
            // New or being learned: short steps, then days.
            match g {
                Grade::Again => (MIN, 0.0),
                Grade::Hard => (6 * MIN, 0.0),
                Grade::Good => (DAY, 1.0),
                Grade::Easy => (4 * DAY, 4.0),
            }
        } else {
            match g {
                Grade::Again => {
                    s.lapses += 1;
                    s.ease = (s.ease - 0.2).max(1.3);
                    (10 * MIN, 0.0)
                }
                Grade::Hard => {
                    s.ease = (s.ease - 0.15).max(1.3);
                    let i = (self.interval * 1.2).max(self.interval + 1.0);
                    ((i * DAY as f64) as u64, i)
                }
                Grade::Good => {
                    let i = (self.interval * self.ease).max(self.interval + 1.0);
                    ((i * DAY as f64) as u64, i)
                }
                Grade::Easy => {
                    s.ease += 0.15;
                    let i = (self.interval * self.ease * 1.3).max(self.interval + 2.0);
                    ((i * DAY as f64) as u64, i)
                }
            }
        };
        s.reps += 1;
        s.interval = interval.round().max(if interval > 0.0 { 1.0 } else { 0.0 });
        s.due = now + wait;
        s
    }

    /// How long until the card comes back after each answer, in seconds.
    pub fn waits(&self, now: u64) -> [u64; 4] {
        Grade::ALL.map(|g| self.answer(g, now).due - now)
    }
}

/// The schedule of every card, by document.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Review {
    pub decks: BTreeMap<String, BTreeMap<String, CardState>>,
}

impl Review {
    pub fn state(&self, path: &Path, id: &str) -> Option<&CardState> {
        self.decks
            .get(&path.to_string_lossy().into_owned())?
            .get(id)
    }

    pub fn answer(&mut self, path: &Path, id: &str, g: Grade, now: u64) {
        let deck = self
            .decks
            .entry(path.to_string_lossy().into_owned())
            .or_default();
        let next = deck.get(id).cloned().unwrap_or_default().answer(g, now);
        deck.insert(id.to_string(), next);
    }

    /// Cards due now (new cards included), and how many of them are new.
    pub fn due<'a>(&self, path: &Path, cards: &'a [Card], now: u64) -> (Vec<&'a Card>, usize) {
        let mut due = Vec::new();
        let mut new = 0;
        for c in cards {
            match self.state(path, &c.id) {
                None => {
                    new += 1;
                    due.push(c);
                }
                Some(s) if s.due <= now => due.push(c),
                _ => {}
            }
        }
        (due, new)
    }

    /// How many cards come due on each of the next `days` days (today first).
    pub fn upcoming(&self, decks: &[(PathBuf, Vec<Card>)], now: u64, days: usize) -> Vec<usize> {
        let today = crate::settings::local_day(now);
        let mut v = vec![0; days];
        for (p, cards) in decks {
            for c in cards {
                let d = self
                    .state(p, &c.id)
                    .map(|s| crate::settings::local_day(s.due).max(today))
                    .unwrap_or(today);
                if let Some(slot) = v.get_mut((d - today) as usize) {
                    *slot += 1;
                }
            }
        }
        v
    }
}

/// The cards of each Markdown file of a folder (files without cards are left out).
pub fn folder_cards(files: &[PathBuf]) -> Vec<(PathBuf, Vec<Card>)> {
    use rayon::prelude::*;
    let mut v: Vec<(PathBuf, Vec<Card>)> = files
        .par_iter()
        .filter_map(|f| {
            let doc = crate::document::load(f).ok()?;
            let c = cards(&doc.text);
            (!c.is_empty()).then(|| (f.clone(), c))
        })
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_inline_and_heading_cards() {
        let t = "# Glossary\n\nWrite `Q :: A` lines.\n\nBloom :: Gas leaving fresh coffee.\n- TDS :: Total dissolved solids\n\n## What is crema? #card\n\nFoam on espresso.\n\nMore.\n\n## Next\n\n```\nA :: B\n```\n| a :: b |\n";
        let c = cards(t);
        assert_eq!(c.len(), 3);
        assert_eq!(
            (c[0].question.as_str(), c[0].answer.as_str()),
            ("Bloom", "Gas leaving fresh coffee.")
        );
        assert_eq!(c[1].question, "TDS");
        assert_eq!(c[2].question, "What is crema?");
        assert_eq!(c[2].answer, "Foam on espresso.\n\nMore.");
        assert!(!c[2].inline);
        assert_eq!(c[0].line, 5);
    }

    #[test]
    fn schedules_cards() {
        let s = CardState::default();
        assert_eq!(s.waits(0), [60, 360, 86_400, 4 * 86_400]);
        let good = s.answer(Grade::Good, 0);
        assert_eq!(good.interval, 1.0);
        let next = good.answer(Grade::Good, good.due);
        assert!(next.interval >= 2.0);
        let lapse = next.answer(Grade::Again, next.due);
        assert_eq!((lapse.lapses, lapse.interval), (1, 0.0));
        let mut r = Review::default();
        let p = Path::new("/g.md");
        let deck = cards("A :: 1\nB :: 2\n");
        assert_eq!(r.due(p, &deck, 0).1, 2);
        r.answer(p, &deck[0].id, Grade::Good, 0);
        let (due, new) = r.due(p, &deck, 10);
        assert_eq!((due.len(), new), (1, 1));
        assert_eq!(r.upcoming(&[(p.to_path_buf(), deck)], 0, 3), vec![1, 1, 0]);
    }
}
