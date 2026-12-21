//! Full-text search across the Markdown files of a folder.

use rayon::prelude::*;
use std::path::{Path, PathBuf};

const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
const MAX_HITS_PER_FILE: usize = 20;
const MAX_TOTAL_HITS: usize = 2000;
const SNIPPET_BEFORE: usize = 36;
const SNIPPET_AFTER: usize = 90;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// 1-based line number.
    pub line: usize,
    pub before: String,
    pub matched: String,
    pub after: String,
}

#[derive(Clone, Debug)]
pub struct FileHits {
    pub path: PathBuf,
    pub hits: Vec<Hit>,
    /// Matches in the file, which may exceed `hits.len()`.
    pub count: usize,
}

#[derive(Clone, Debug, Default)]
pub struct SearchResult {
    pub files: Vec<FileHits>,
    pub total: usize,
    pub truncated: bool,
}

/// Searches `files` for `query` (literal text). Results keep the order of `files`.
pub fn search(files: &[PathBuf], query: &str, case_sensitive: bool) -> SearchResult {
    let query = query.trim();
    if query.is_empty() {
        return SearchResult::default();
    }
    let pattern = format!(
        "{}{}",
        if case_sensitive { "" } else { "(?i)" },
        regex::escape(query)
    );
    let Ok(re) = regex::Regex::new(&pattern) else {
        return SearchResult::default();
    };

    let mut files: Vec<FileHits> = files
        .par_iter()
        .filter_map(|p| search_file(p, &re))
        .collect();
    // par_iter + collect keeps order already; this keeps it explicit and stable.
    files.retain(|f| f.count > 0);

    let mut total = 0;
    let mut truncated = false;
    let mut kept = Vec::new();
    for f in files {
        if total >= MAX_TOTAL_HITS {
            truncated = true;
            break;
        }
        total += f.count;
        truncated |= f.count > f.hits.len();
        kept.push(f);
    }
    SearchResult {
        files: kept,
        total,
        truncated,
    }
}

fn search_file(path: &Path, re: &regex::Regex) -> Option<FileHits> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > MAX_FILE_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let (text, _) = crate::document::decode(&bytes);
    let mut hits = Vec::new();
    let mut count = 0;
    for (i, line) in text.lines().enumerate() {
        for m in re.find_iter(line) {
            count += 1;
            if hits.len() < MAX_HITS_PER_FILE {
                hits.push(Hit {
                    line: i + 1,
                    before: tail_chars(&line[..m.start()], SNIPPET_BEFORE),
                    matched: m.as_str().to_string(),
                    after: head_chars(&line[m.end()..], SNIPPET_AFTER),
                });
            }
        }
    }
    Some(FileHits {
        path: path.to_path_buf(),
        hits,
        count,
    })
}

fn tail_chars(s: &str, n: usize) -> String {
    let s = s.trim_start();
    let count = s.chars().count();
    if count <= n {
        return s.to_string();
    }
    let skip = s.char_indices().nth(count - n).map(|(i, _)| i).unwrap_or(0);
    format!("…{}", &s[skip..])
}

fn head_chars(s: &str, n: usize) -> String {
    match s.char_indices().nth(n) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_matches_with_snippets_case_insensitively() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a.md");
        let b = d.path().join("b.md");
        std::fs::write(
            &a,
            "The ROAST changes it.\nAnother line\nsecond roast and roast",
        )
        .unwrap();
        std::fs::write(&b, "nothing here").unwrap();
        let r = search(&[a.clone(), b], "roast", false);
        assert_eq!(r.total, 3);
        assert_eq!(r.files.len(), 1);
        let f = &r.files[0];
        assert_eq!(f.path, a);
        assert_eq!(
            f.hits[0],
            Hit {
                line: 1,
                before: "The ".into(),
                matched: "ROAST".into(),
                after: " changes it.".into()
            }
        );
        assert_eq!(f.hits[2].line, 3);
        assert_eq!(search(std::slice::from_ref(&a), "roast", true).total, 2);
        assert_eq!(search(&[a], "  ", false).total, 0);
    }

    #[test]
    fn treats_query_literally_and_trims_long_snippets() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a.md");
        let long = format!("{}a.b{}", "x".repeat(100), "y".repeat(200));
        std::fs::write(&a, &long).unwrap();
        let r = search(&[a], "a.b", false);
        assert_eq!(r.total, 1);
        let h = &r.files[0].hits[0];
        assert!(h.before.starts_with('…') && h.after.ends_with('…'));
    }
}
