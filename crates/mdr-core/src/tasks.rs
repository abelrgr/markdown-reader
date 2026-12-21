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
