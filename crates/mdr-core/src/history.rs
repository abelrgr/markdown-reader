//! A document's git history, read with the `git` command (nothing happens when the file is not in
//! a repository or git is not installed).

use std::path::Path;
use std::process::{Command, Stdio};

/// At most this many commits are listed.
pub const MAX_COMMITS: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    pub short: String,
    /// Seconds since the Unix epoch.
    pub time: u64,
    pub author: String,
    pub subject: String,
    /// The file's path in the repository at that commit (it may have been renamed since).
    pub path: String,
}

fn git(dir: &Path) -> Command {
    let mut c = Command::new("git");
    c.arg("-C")
        .arg(dir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .env("GIT_TERMINAL_PROMPT", "0");
    c
}

/// The commits that changed `file`, newest first, following renames.
pub fn log(file: &Path) -> Vec<Commit> {
    let (Some(dir), Some(name)) = (file.parent(), file.file_name()) else {
        return Vec::new();
    };
    let out = git(dir)
        .args([
            "log",
            "--follow",
            "--name-only",
            &format!("--max-count={MAX_COMMITS}"),
            "--format=%x1e%H%x1f%h%x1f%at%x1f%an%x1f%s",
            "--",
        ])
        .arg(name)
        .output();
    let Some(out) = out.ok().filter(|o| o.status.success()) else {
        return Vec::new();
    };
    parse_log(&String::from_utf8_lossy(&out.stdout))
}

fn parse_log(text: &str) -> Vec<Commit> {
    text.split('\u{1e}')
        .filter_map(|chunk| {
            let mut lines = chunk.lines();
            let head: Vec<&str> = lines.next()?.split('\u{1f}').collect();
            let path = lines.map(str::trim).find(|l| !l.is_empty())?.to_string();
            if head.len() < 5 {
                return None;
            }
            Some(Commit {
                hash: head[0].to_string(),
                short: head[1].to_string(),
                time: head[2].parse().unwrap_or(0),
                author: head[3].to_string(),
                subject: head[4].to_string(),
                path,
            })
        })
        .collect()
}

/// The file's text at a commit.
pub fn show(file: &Path, commit: &Commit) -> Option<String> {
    let dir = file.parent()?;
    let out = git(dir)
        .arg("show")
        .arg(format!("{}:{}", commit.hash, commit.path))
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(crate::document::decode(&out.stdout).0)
}

/// The current branch of the repository the file is in.
pub fn branch(file: &Path) -> Option<String> {
    let out = git(file.parent()?)
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let b = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!b.is_empty()).then_some(b)
}

/// Whether the file has changes not yet committed.
pub fn uncommitted(file: &Path) -> bool {
    let (Some(dir), Some(name)) = (file.parent(), file.file_name()) else {
        return false;
    };
    git(dir)
        .args(["status", "--porcelain", "--"])
        .arg(name)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .is_some_and(|o| !o.stdout.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_git_log_output() {
        let text = "\u{1e}abc123\u{1f}abc\u{1f}1700000000\u{1f}Ana\u{1f}Fix typo\n\ndocs/a.md\n\
                    \u{1e}def456\u{1f}def\u{1f}1690000000\u{1f}Ana\u{1f}Add a\n\nold/a.md\n";
        let c = parse_log(text);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].subject, "Fix typo");
        assert_eq!(c[0].time, 1_700_000_000);
        assert_eq!(c[1].path, "old/a.md");
    }

    #[test]
    fn files_outside_a_repository_have_no_history() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a.md");
        std::fs::write(&f, "x").unwrap();
        assert!(log(&f).is_empty());
    }
}
