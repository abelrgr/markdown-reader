//! Ticking task list items (`- [ ]` / `- [x]`) from the reader: the one character between the
//! brackets changes in the file and nothing else does.

use crate::render::sha256_hex;
use std::path::Path;
use std::sync::LazyLock;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TaskError {
    /// The file is no longer the version on screen.
    #[error("the file changed")]
    Changed,
    #[error("not a task")]
    NotATask,
    /// Text in UTF-16 is not written back.
    #[error("unsupported encoding")]
    Encoding,
    #[error("{0}")]
    Io(String),
}

static TASK: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"^(?:[ \t]*>[ \t]?)*[ \t]*(?:[-*+]|\d{1,9}[.)])[ \t]+\[([ xX])\]")
        .expect("valid")
});

/// Byte offset (in `text`) of the mark between the brackets of the task on 1-based `line`, and
/// whether it is ticked.
pub fn find(text: &str, line: usize) -> Option<(usize, bool)> {
    let mut start = 0;
    for (i, l) in text.split_inclusive('\n').enumerate() {
        if i + 1 == line {
            let c = TASK.captures(l)?;
            let m = c.get(1)?;
            return Some((start + m.start(), m.as_str() != " "));
        }
        start += l.len();
    }
    None
}

/// Ticks or unticks the task on `line` of the file, if the file is still the version whose
/// SHA-256 is `sha`.
pub fn set(path: &Path, sha: &str, line: usize, checked: bool) -> Result<(), TaskError> {
    let bytes = std::fs::read(path).map_err(|e| TaskError::Io(e.to_string()))?;
    let (text, encoding) = crate::document::decode(&bytes);
    if sha256_hex(&text) != sha {
        return Err(TaskError::Changed);
    }
    let (at, now) = find(&text, line).ok_or(TaskError::NotATask)?;
    if now == checked {
        return Ok(());
    }
    let mark = if checked { "x" } else { " " };
    let out = if encoding == "UTF-8" {
        // Same bytes, but the one mark: the offset in the text plus a byte order mark, if any.
        let bom = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            3
        } else {
            0
        };
        let mut b = bytes;
        b[bom + at] = mark.as_bytes()[0];
        b
    } else {
        let enc =
            encoding_rs::Encoding::for_label(encoding.as_bytes()).ok_or(TaskError::Encoding)?;
        if enc == encoding_rs::UTF_16LE || enc == encoding_rs::UTF_16BE {
            return Err(TaskError::Encoding);
        }
        let mut t = text;
        t.replace_range(at..at + 1, mark);
        enc.encode(&t).0.into_owned()
    };
    std::fs::write(path, out).map_err(|e| TaskError::Io(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_task_marks() {
        let t = "# T\n\n- [ ] one\n  - [x] two\n> 3. [X] quoted\n- not a task\n";
        assert_eq!(find(t, 3), Some((8, false)));
        assert!(find(t, 4).is_some_and(|(_, on)| on));
        assert!(find(t, 5).is_some_and(|(_, on)| on));
        assert_eq!(find(t, 6), None);
        assert_eq!(find(t, 99), None);
    }

    #[test]
    fn ticks_in_place_and_refuses_stale_versions() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("t.md");
        let text = "Café\r\n\r\n- [ ] grind\r\n- [x] boil\r\n";
        std::fs::write(&p, text).unwrap();
        let sha = sha256_hex(text);
        set(&p, &sha, 3, true).unwrap();
        let after = std::fs::read_to_string(&p).unwrap();
        assert_eq!(after, "Café\r\n\r\n- [x] grind\r\n- [x] boil\r\n");
        assert_eq!(set(&p, &sha, 4, false), Err(TaskError::Changed));
        set(&p, &sha256_hex(&after), 4, false).unwrap();
        assert!(
            std::fs::read_to_string(&p)
                .unwrap()
                .ends_with("- [ ] boil\r\n")
        );
        assert_eq!(set(&p, &sha256_hex("x"), 1, true), Err(TaskError::Changed));
    }
}

/// A task list item found in a document's source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskItem {
    /// 1-based line.
    pub line: usize,
    pub done: bool,
    /// The text after the brackets.
    pub text: String,
    /// Nesting level (0 for a top-level item).
    pub depth: usize,
    /// The heading it is under.
    pub section: Option<String>,
    /// A due date written as `📅 2026-12-24` or `due:2026-12-24`, in days since 1970-01-01.
    pub due: Option<i64>,
    pub tags: Vec<String>,
    pub people: Vec<String>,
}

static DUE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"(?:📅\s*|\bdue:\s*)(\d{4})-(\d{2})-(\d{2})").expect("valid")
});
static TAG: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"(?:^|\s)#([\p{L}\p{N}_-]+)").expect("valid"));
static PERSON: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"(?:^|\s)@([\p{L}\p{N}_-]+)").expect("valid"));
static ITEM: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"^((?:[ \t]*>[ \t]?)*)([ \t]*)(?:[-*+]|\d{1,9}[.)])[ \t]+\[([ xX])\][ \t]+(.*)$",
    )
    .expect("valid")
});

/// The task list items of a Markdown source, outside fenced code.
pub fn scan(text: &str) -> Vec<TaskItem> {
    let mut out = Vec::new();
    let mut fence: Option<String> = None;
    let mut section = None;
    for (i, line) in text.lines().enumerate() {
        let t = line.trim_start();
        if let Some(f) = &fence {
            if t.starts_with(f.as_str()) {
                fence = None;
            }
            continue;
        }
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = Some(t[..3].to_string());
            continue;
        }
        if let Some(h) = line.strip_prefix('#') {
            let h = h.trim_start_matches('#');
            if h.starts_with(' ') {
                section = Some(h.trim().to_string());
                continue;
            }
        }
        let Some(c) = ITEM.captures(line) else {
            continue;
        };
        let indent = c[2].replace('\t', "    ").len();
        let body = c[4].trim().to_string();
        out.push(TaskItem {
            line: i + 1,
            done: &c[3] != " ",
            depth: indent / 2,
            section: section.clone(),
            due: DUE.captures(&body).and_then(|d| {
                days_from_civil(d[1].parse().ok()?, d[2].parse().ok()?, d[3].parse().ok()?)
            }),
            tags: TAG.captures_iter(&body).map(|m| m[1].to_string()).collect(),
            people: PERSON
                .captures_iter(&body)
                .map(|m| m[1].to_string())
                .collect(),
            text: body,
        });
    }
    // Indents of two to four spaces both mean one level: use the order of indents seen instead.
    let mut levels: Vec<usize> = Vec::new();
    for t in out.iter_mut() {
        while levels.last().is_some_and(|&l| l > t.depth) {
            levels.pop();
        }
        if levels.last() != Some(&t.depth) {
            levels.push(t.depth);
        }
        t.depth = levels.len() - 1;
    }
    out
}

/// Days since 1970-01-01 of a calendar date (proleptic Gregorian).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// The calendar date (year, month, day) of a day number.
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

/// The tasks of each Markdown file of a folder.
#[derive(Clone, Debug, Default)]
pub struct FolderTasks {
    /// File, SHA-256 of its source, and its tasks; only files with tasks.
    pub files: Vec<(std::path::PathBuf, String, Vec<TaskItem>)>,
}

impl FolderTasks {
    pub fn build(files: &[std::path::PathBuf]) -> Self {
        use rayon::prelude::*;
        let found: Vec<_> = files
            .par_iter()
            .filter_map(|f| {
                let doc = crate::document::load(f).ok()?;
                let items = scan(&doc.text);
                (!items.is_empty()).then(|| (f.clone(), sha256_hex(&doc.text), items))
            })
            .collect();
        Self { files: found }
    }
}

/// Ticks or unticks the task on `line` of the file as it is now (for undoing a tick).
pub fn set_now(path: &Path, line: usize, checked: bool) -> Result<(), TaskError> {
    let bytes = std::fs::read(path).map_err(|e| TaskError::Io(e.to_string()))?;
    let (text, _) = crate::document::decode(&bytes);
    set(path, &sha256_hex(&text), line, checked)
}

#[cfg(test)]
mod scan_tests {
    use super::*;

    #[test]
    fn scans_tasks_with_dates_tags_and_nesting() {
        let t = "# Plan\n\n## Permits\n\n- [ ] Ask the council #paperwork @marta due:2026-12-24\n    - [x] Fill in the form 📅 2026-12-18\n- [x] Pay\n\n```\n- [ ] not a task\n```\n";
        let items = scan(t);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].section.as_deref(), Some("Permits"));
        assert_eq!(items[0].tags, ["paperwork"]);
        assert_eq!(items[0].people, ["marta"]);
        assert_eq!(items[0].due, days_from_civil(2026, 12, 24));
        assert_eq!((items[1].depth, items[1].done), (1, true));
        assert_eq!(items[2].depth, 0);
        assert_eq!(items[1].line, 6);
    }

    #[test]
    fn converts_dates() {
        assert_eq!(days_from_civil(1970, 1, 1), Some(0));
        let d = days_from_civil(2026, 12, 21).unwrap();
        assert_eq!(civil_from_days(d), (2026, 12, 21));
        assert_eq!(
            civil_from_days(days_from_civil(2024, 2, 29).unwrap()),
            (2024, 2, 29)
        );
    }
}
