//! What the reader has read: for each document, how far they got and where they left off, and
//! the document as it was when they last marked it read, to show what changed since.
//!
//! Stored in `reads.json` next to the settings; nothing leaves the computer.

use crate::diff::OldBlock;
use crate::render::{Rendered, TocEntry};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// At most this many documents are remembered; the ones opened longest ago are dropped.
pub const MAX_RECORDS: usize = 400;

/// Progress from which a document counts as read.
pub const READ_AT: f64 = 0.95;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReadRecord {
    /// SHA-256 of the source when last marked read.
    pub sha: String,
    /// Its blocks then.
    pub blocks: Vec<OldBlock>,
    /// Seconds since the Unix epoch when it was last marked read.
    pub marked_at: u64,
    /// File modification time and size then, to tell cheaply that it has not changed.
    pub stamp: (u64, u64),
    /// Furthest point reached, 0 to 1.
    pub progress: f64,
    /// Last scroll position, in pixels.
    pub top: f64,
    /// Heading at the last position.
    pub heading: String,
    /// Text of that heading, for "you left off at".
    pub heading_text: String,
    /// Furthest heading reached.
    pub furthest: String,
    /// When it was last opened.
    pub opened_at: u64,
    pub title: Option<String>,
    pub words: usize,
}

impl ReadRecord {
    pub fn state(&self, changed: bool) -> ReadState {
        if changed {
            ReadState::Changed
        } else if self.progress >= READ_AT {
            ReadState::Read
        } else {
            ReadState::Partial((self.progress * 100.0).round().clamp(1.0, 99.0) as u8)
        }
    }

    /// Records the reading position. Returns whether anything worth saving changed.
    pub fn position(&mut self, toc: &[TocEntry], progress: f64, top: f64, heading: &str) -> bool {
        let mut changed = false;
        if progress > self.progress + 0.02 || (progress >= READ_AT && self.progress < READ_AT) {
            self.progress = progress.clamp(0.0, 1.0);
            changed = true;
        }
        if (top - self.top).abs() >= 40.0 {
            self.top = top;
            changed = true;
        }
        if self.heading != heading {
            self.heading = heading.to_string();
            self.heading_text = toc
                .iter()
                .find(|e| e.id == heading)
                .map(|e| e.text.clone())
                .unwrap_or_default();
            changed = true;
        }
        let at = |h: &str| toc.iter().position(|e| e.id == h);
        if at(heading).is_some() && at(heading) > at(&self.furthest) {
            self.furthest = heading.to_string();
            changed = true;
        }
        changed
    }

    /// Whether the section with heading `id` has been read, going by the furthest heading reached.
    pub fn section_read(&self, toc: &[TocEntry], id: &str) -> bool {
        if self.progress >= READ_AT {
            return true;
        }
        let at = |h: &str| toc.iter().position(|e| e.id == h);
        match (at(&self.furthest), at(id)) {
            (Some(f), Some(i)) => i < f,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadState {
    Unread,
    /// Percent read.
    Partial(u8),
    Read,
    /// The file changed since it was last marked read.
    Changed,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reads {
    pub files: BTreeMap<PathBuf, ReadRecord>,
}

/// Modification time (seconds) and size of a file.
pub fn stamp(path: &Path) -> Option<(u64, u64)> {
    let m = std::fs::metadata(path).ok()?;
    let t = m
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some((t, m.len()))
}

/// Whether the file differs from what was last marked read: its stamp changed and so did its
/// content.
pub fn changed_since(path: &Path, rec: &ReadRecord) -> bool {
    match stamp(path) {
        Some(s) if s == rec.stamp => false,
        Some(_) => crate::document::load(path)
            .map(|d| crate::render::sha256_hex(&d.text) != rec.sha)
            .unwrap_or(false),
        None => false,
    }
}

impl Reads {
    pub fn get(&self, path: &Path) -> Option<&ReadRecord> {
        self.files.get(path)
    }

    pub fn state(&self, path: &Path, changed: bool) -> ReadState {
        self.get(path)
            .map(|r| r.state(changed))
            .unwrap_or(ReadState::Unread)
    }

    /// Remembers the document as it is now as read.
    pub fn mark_read(&mut self, path: &Path, r: &Rendered, stamp: Option<(u64, u64)>, now: u64) {
        let rec = self.files.entry(path.to_path_buf()).or_default();
        rec.sha = r.sha.clone();
        rec.blocks = r.blocks.iter().map(OldBlock::from).collect();
        rec.marked_at = now;
        rec.stamp = stamp.unwrap_or_default();
        rec.title = r.title.clone();
        rec.words = r.words;
    }

    /// Notes that the document was opened, remembering it as read the first time.
    /// Returns whether it was new.
    pub fn opened(
        &mut self,
        path: &Path,
        r: &Rendered,
        stamp: Option<(u64, u64)>,
        now: u64,
    ) -> bool {
        let new = !self.files.contains_key(path);
        if new {
            self.mark_read(path, r, stamp, now);
        }
        let rec = self.files.get_mut(path).expect("just added");
        rec.opened_at = now;
        rec.title = r.title.clone();
        rec.words = r.words;
        self.trim();
        new
    }

    /// Records the reading position. Returns whether anything worth saving changed.
    pub fn position(
        &mut self,
        path: &Path,
        toc: &[TocEntry],
        progress: f64,
        top: f64,
        heading: &str,
    ) -> bool {
        self.files
            .get_mut(path)
            .is_some_and(|rec| rec.position(toc, progress, top, heading))
    }

    /// Documents being read (started, not finished), most recently opened first.
    pub fn in_progress(&self) -> Vec<(&PathBuf, &ReadRecord)> {
        let mut v: Vec<_> = self
            .files
            .iter()
            .filter(|(_, r)| r.progress > 0.02 && r.progress < READ_AT)
            .collect();
        v.sort_by_key(|(_, r)| std::cmp::Reverse(r.opened_at));
        v
    }

    fn trim(&mut self) {
        if self.files.len() <= MAX_RECORDS {
            return;
        }
        let mut by_age: Vec<(u64, PathBuf)> = self
            .files
            .iter()
            .map(|(p, r)| (r.opened_at, p.clone()))
            .collect();
        by_age.sort();
        let extra = self.files.len() - MAX_RECORDS;
        for (_, p) in by_age.into_iter().take(extra) {
            self.files.remove(&p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::render;

    #[test]
    fn tracks_progress_and_sections() {
        let r = render(
            "# A\n\ntext\n\n## B\n\nmore\n\n## C\n\nend\n",
            &Default::default(),
        );
        let p = Path::new("/doc.md");
        let mut reads = Reads::default();
        assert_eq!(reads.state(p, false), ReadState::Unread);
        assert!(reads.opened(p, &r, Some((1, 2)), 10));
        assert!(!reads.opened(p, &r, Some((1, 2)), 11));
        assert!(reads.position(p, &r.toc, 0.5, 300.0, "b"));
        assert_eq!(reads.state(p, false), ReadState::Partial(50));
        let rec = reads.get(p).unwrap();
        assert_eq!(rec.heading_text, "B");
        assert!(rec.section_read(&r.toc, "a"));
        assert!(!rec.section_read(&r.toc, "b"));
        // Going back does not lose the furthest point.
        assert!(reads.position(p, &r.toc, 0.1, 0.0, "a"));
        assert_eq!(reads.get(p).unwrap().furthest, "b");
        reads.position(p, &r.toc, 1.0, 900.0, "c");
        assert_eq!(reads.state(p, false), ReadState::Read);
        assert_eq!(reads.state(p, true), ReadState::Changed);
    }

    #[test]
    fn keeps_a_bounded_number_of_records() {
        let r = render("x\n", &Default::default());
        let mut reads = Reads::default();
        for i in 0..(MAX_RECORDS + 5) {
            reads.opened(Path::new(&format!("/{i}.md")), &r, None, i as u64);
        }
        assert_eq!(reads.files.len(), MAX_RECORDS);
        assert!(reads.get(Path::new("/0.md")).is_none());
    }
}
