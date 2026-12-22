//! Preferences, the session (open tabs) and recent files, saved as JSON in the
//! user's configuration folder.

use crate::i18n::Lang;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Surface {
    #[default]
    Paper,
    Sepia,
    Contrast,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FontFamily {
    #[default]
    Serif,
    Sans,
    Mono,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LangChoice {
    #[default]
    Auto,
    En,
    Es,
}

impl LangChoice {
    pub fn resolve(self) -> Lang {
        match self {
            LangChoice::Auto => Lang::detect(),
            LangChoice::En => Lang::En,
            LangChoice::Es => Lang::Es,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Panel {
    #[default]
    Toc,
    Files,
    Search,
    Links,
}

pub const FONT_SIZE_RANGE: (u8, u8) = (13, 26);
pub const LINE_HEIGHT_RANGE: (f32, f32) = (1.3, 2.1);
pub const WIDTH_RANGE: (u16, u16) = (50, 120);
pub const ZOOM_RANGE: (f32, f32) = (0.6, 2.0);
pub const RULER_LINES_RANGE: (u8, u8) = (1, 5);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub surface: Surface,
    pub font: FontFamily,
    pub font_size: u8,
    pub line_height: f32,
    /// Column width in characters (`ch`).
    pub width: u16,
    pub zoom: f32,
    pub language: LangChoice,
    pub restore_session: bool,
    pub live_reload: bool,
    pub block_remote_images: bool,
    pub respect_gitignore: bool,
    pub wrap_code: bool,
    pub sidebar_visible: bool,
    pub notes_visible: bool,
    /// Mark what changed in a document since it was last marked read.
    pub track_changes: bool,
    /// Reading minutes beside each heading of the table of contents.
    pub section_minutes: bool,
    /// Ticking a task list item saves it in the file.
    pub edit_tasks: bool,
    /// A band that follows the pointer to keep the place in the line.
    pub ruler: bool,
    /// The band's height in lines.
    pub ruler_lines: u8,
    /// Dim the page above and below the band.
    pub dim_rest: bool,
    /// A font designed for readers with dyslexia.
    pub dyslexic_font: bool,
    /// More space between letters, words and lines.
    pub wide_spacing: bool,
    /// Reading aloud: speed (1 is normal) and voice (the system's default when `None`).
    pub speech_speed: f32,
    pub speech_voice: Option<String>,
    /// Show `![[Note]]` as a link instead of the embedded note.
    pub embeds_as_links: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            surface: Surface::Paper,
            font: FontFamily::Serif,
            font_size: 17,
            line_height: 1.7,
            width: 70,
            zoom: 1.0,
            language: LangChoice::Auto,
            restore_session: true,
            live_reload: true,
            block_remote_images: false,
            respect_gitignore: true,
            wrap_code: true,
            sidebar_visible: true,
            notes_visible: true,
            track_changes: true,
            section_minutes: true,
            edit_tasks: true,
            ruler: false,
            ruler_lines: 2,
            dim_rest: false,
            dyslexic_font: false,
            wide_spacing: false,
            speech_speed: 1.0,
            speech_voice: None,
            embeds_as_links: false,
        }
    }
}

impl Settings {
    /// Brings values edited by hand back into range.
    pub fn clamped(mut self) -> Self {
        self.font_size = self.font_size.clamp(FONT_SIZE_RANGE.0, FONT_SIZE_RANGE.1);
        self.line_height =
            finite_or(self.line_height, 1.7).clamp(LINE_HEIGHT_RANGE.0, LINE_HEIGHT_RANGE.1);
        self.width = self.width.clamp(WIDTH_RANGE.0, WIDTH_RANGE.1);
        self.zoom = finite_or(self.zoom, 1.0).clamp(ZOOM_RANGE.0, ZOOM_RANGE.1);
        self.speech_speed = finite_or(self.speech_speed, 1.0).clamp(0.5, 2.0);
        self.ruler_lines = self
            .ruler_lines
            .clamp(RULER_LINES_RANGE.0, RULER_LINES_RANGE.1);
        self
    }
}

fn finite_or(v: f32, d: f32) -> f32 {
    if v.is_finite() { v } else { d }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionTab {
    pub path: PathBuf,
    pub scroll: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub tabs: Vec<SessionTab>,
    pub active: usize,
    pub folder: Option<PathBuf>,
    pub panel: Panel,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecentKind {
    #[default]
    File,
    Folder,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentItem {
    pub path: PathBuf,
    pub kind: RecentKind,
    pub pinned: bool,
    /// Seconds since the Unix epoch.
    pub opened_at: u64,
}

pub const MAX_RECENTS: usize = 20;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recents {
    pub items: Vec<RecentItem>,
}

impl Recents {
    /// Moves `path` to the top, keeping its pin, and drops the oldest unpinned entries.
    pub fn touch(&mut self, path: &Path, kind: RecentKind) {
        let pinned = self.items.iter().any(|i| i.path == path && i.pinned);
        self.items.retain(|i| i.path != path);
        self.items.insert(
            0,
            RecentItem {
                path: path.to_path_buf(),
                kind,
                pinned,
                opened_at: now(),
            },
        );
        let mut unpinned = 0;
        self.items.retain(|i| {
            if i.pinned {
                return true;
            }
            unpinned += 1;
            unpinned <= MAX_RECENTS
        });
    }

    pub fn toggle_pin(&mut self, path: &Path) {
        if let Some(i) = self.items.iter_mut().find(|i| i.path == path) {
            i.pinned = !i.pinned;
        }
    }

    pub fn remove(&mut self, path: &Path) {
        self.items.retain(|i| i.path != path);
    }

    /// Removes every unpinned entry.
    pub fn clear(&mut self) {
        self.items.retain(|i| i.pinned);
    }

    /// Pinned entries first, then by most recent.
    pub fn sorted(&self) -> Vec<RecentItem> {
        let mut v = self.items.clone();
        v.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.opened_at.cmp(&a.opened_at)));
        v
    }
}

/// The calendar day (days since 1970-01-01) of a Unix time in the computer's time zone, so that
/// "today", "yesterday" and due dates change at local midnight.
pub fn local_day(secs: u64) -> i64 {
    use chrono::{Offset, TimeZone};
    let offset = chrono::Local
        .timestamp_opt(secs as i64, 0)
        .single()
        .map(|d| d.offset().fix().local_minus_utc() as i64)
        .unwrap_or(0);
    (secs as i64 + offset).div_euclid(86_400)
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Where the JSON files live.
#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// The per-user configuration folder, for example `~/.config/markdown-reader`.
    pub fn default_location() -> Option<Store> {
        directories::ProjectDirs::from("com", "abelgallo", "markdown-reader").map(|d| Store {
            dir: d.config_dir().to_path_buf(),
        })
    }

    pub fn at(dir: impl Into<PathBuf>) -> Store {
        Store { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn load_settings(&self) -> Settings {
        self.load::<Settings>("settings.json").clamped()
    }

    pub fn save_settings(&self, s: &Settings) -> std::io::Result<()> {
        self.save("settings.json", s)
    }

    pub fn load_session(&self) -> Session {
        self.load("session.json")
    }

    pub fn save_session(&self, s: &Session) -> std::io::Result<()> {
        self.save("session.json", s)
    }

    pub fn load_recents(&self) -> Recents {
        self.load("recents.json")
    }

    pub fn save_recents(&self, r: &Recents) -> std::io::Result<()> {
        self.save("recents.json", r)
    }

    /// Notes are the user's own writing: a file that cannot be read is kept aside as
    /// `notes.json.unreadable-<time>` instead of being replaced on the next save.
    pub fn load_notes(&self) -> crate::notes::Notes {
        let path = self.dir.join("notes.json");
        let Ok(bytes) = std::fs::read(&path) else {
            return Default::default();
        };
        match serde_json::from_slice(&bytes) {
            Ok(notes) => notes,
            Err(_) => {
                let aside = self.dir.join(format!("notes.json.unreadable-{}", now()));
                let _ = std::fs::rename(&path, aside);
                Default::default()
            }
        }
    }

    pub fn save_notes(&self, n: &crate::notes::Notes) -> std::io::Result<()> {
        self.save("notes.json", n)
    }

    pub fn load_review(&self) -> crate::review::Review {
        self.load("review.json")
    }

    pub fn save_review(&self, r: &crate::review::Review) -> std::io::Result<()> {
        self.save("review.json", r)
    }

    pub fn load_highlights(&self) -> crate::notes::Notes {
        self.load("highlights.json")
    }

    pub fn save_highlights(&self, h: &crate::notes::Notes) -> std::io::Result<()> {
        self.save("highlights.json", h)
    }

    pub fn load_block_links(&self) -> crate::links::BlockLinks {
        self.load("block-links.json")
    }

    pub fn save_block_links(&self, b: &crate::links::BlockLinks) -> std::io::Result<()> {
        self.save("block-links.json", b)
    }

    pub fn load_reads(&self) -> crate::reads::Reads {
        self.load("reads.json")
    }

    pub fn save_reads(&self, r: &crate::reads::Reads) -> std::io::Result<()> {
        self.save("reads.json", r)
    }

    fn load<V: DeserializeOwned + Default>(&self, name: &str) -> V {
        std::fs::read(self.dir.join(name))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// Writes to a temporary file and renames it, so a crash never leaves half a file.
    fn save<V: Serialize>(&self, name: &str, value: &V) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let json = serde_json::to_vec_pretty(value).map_err(std::io::Error::other)?;
        let tmp = self.dir.join(format!(".{name}.tmp"));
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, self.dir.join(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreadable_notes_are_kept_aside() {
        use crate::notes::{NoteColor, Notes};
        let d = tempfile::tempdir().unwrap();
        let store = Store::at(d.path());
        let mut notes = Notes::default();
        let r = crate::render::render("Hello.\n", &Default::default());
        notes.add(
            Path::new("/a.md"),
            (&r.blocks, &r.sha),
            0,
            None,
            NoteColor::Pink,
            1,
        );
        store.save_notes(&notes).unwrap();
        assert_eq!(store.load_notes(), notes);

        std::fs::write(d.path().join("notes.json"), b"{ broken").unwrap();
        assert_eq!(store.load_notes(), Notes::default());
        let kept: Vec<_> = std::fs::read_dir(d.path())
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.starts_with("notes.json.unreadable-"))
            .collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(std::fs::read(d.path().join(&kept[0])).unwrap(), b"{ broken");
    }

    #[test]
    fn settings_round_trip_and_tolerate_bad_files() {
        let d = tempfile::tempdir().unwrap();
        let store = Store::at(d.path().join("cfg"));
        assert_eq!(store.load_settings(), Settings::default());
        let s = Settings {
            theme: Theme::Dark,
            font_size: 20,
            ..Default::default()
        };
        store.save_settings(&s).unwrap();
        assert_eq!(store.load_settings(), s);
        std::fs::write(d.path().join("cfg/settings.json"), "{ not json").unwrap();
        assert_eq!(store.load_settings(), Settings::default());
        std::fs::write(
            d.path().join("cfg/settings.json"),
            r#"{"font_size": 99, "theme": "light"}"#,
        )
        .unwrap();
        let s = store.load_settings();
        assert_eq!(
            (s.font_size, s.theme, s.wrap_code),
            (26, Theme::Light, true)
        );
    }

    #[test]
    fn recents_keep_pins_and_cap_size() {
        let mut r = Recents::default();
        for i in 0..30 {
            r.touch(Path::new(&format!("/f{i}.md")), RecentKind::File);
        }
        r.toggle_pin(Path::new("/f15.md"));
        r.touch(Path::new("/new.md"), RecentKind::File);
        assert_eq!(r.items.len(), MAX_RECENTS + 1);
        assert!(
            r.items
                .iter()
                .any(|i| i.path == Path::new("/f15.md") && i.pinned)
        );
        r.clear();
        assert_eq!(r.items.len(), 1);
        r.touch(Path::new("/f15.md"), RecentKind::File);
        assert!(r.items[0].pinned, "touching keeps the pin");
    }
}
