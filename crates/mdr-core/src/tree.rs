//! The Markdown files of a folder, as a tree.

use crate::document::is_markdown;
use std::cmp::Ordering;
use std::path::{Path, PathBuf};

/// At most this many files are listed.
pub const MAX_FILES: usize = 5000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub name: String,
    pub path: PathBuf,
    /// `None` for a file; the children of a folder.
    pub children: Option<Vec<TreeNode>>,
}

impl TreeNode {
    pub fn is_dir(&self) -> bool {
        self.children.is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub struct FolderTree {
    pub root: PathBuf,
    pub nodes: Vec<TreeNode>,
    /// Every Markdown file, in tree order.
    pub files: Vec<PathBuf>,
    pub truncated: bool,
}

/// Lists the Markdown files under `root`, skipping hidden entries and, if asked,
/// whatever `.gitignore` excludes. Folders without Markdown files are left out.
pub fn scan(root: &Path, respect_gitignore: bool) -> std::io::Result<FolderTree> {
    if !root.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "not a folder",
        ));
    }
    let mut files = Vec::new();
    let mut truncated = false;
    for entry in walker(root, respect_gitignore).build().flatten() {
        if entry.file_type().is_some_and(|t| t.is_file()) && is_markdown(entry.path()) {
            if files.len() >= MAX_FILES {
                truncated = true;
                break;
            }
            files.push(entry.into_path());
        }
    }
    let mut nodes = Vec::new();
    for f in &files {
        if let Ok(rel) = f.strip_prefix(root) {
            insert(&mut nodes, root, rel);
        }
    }
    sort(&mut nodes);
    let mut ordered = Vec::with_capacity(files.len());
    flatten(&nodes, &mut ordered);
    Ok(FolderTree {
        root: root.to_path_buf(),
        nodes,
        files: ordered,
        truncated,
    })
}

pub(crate) fn walker(root: &Path, respect_gitignore: bool) -> ignore::WalkBuilder {
    let mut w = ignore::WalkBuilder::new(root);
    w.hidden(true)
        .git_ignore(respect_gitignore)
        .git_global(respect_gitignore)
        .git_exclude(respect_gitignore)
        .ignore(respect_gitignore)
        .require_git(false)
        .follow_links(false)
        .filter_entry(|e| {
            let n = e.file_name();
            n != "node_modules" && n != "target"
        });
    w
}

fn insert(nodes: &mut Vec<TreeNode>, parent: &Path, rel: &Path) {
    let mut comps = rel.components();
    let Some(first) = comps.next() else { return };
    let name = first.as_os_str().to_string_lossy().into_owned();
    let path = parent.join(first);
    let rest = comps.as_path();
    if rest.as_os_str().is_empty() {
        nodes.push(TreeNode {
            name,
            path,
            children: None,
        });
        return;
    }
    let idx = match nodes.iter().position(|n| n.is_dir() && n.name == name) {
        Some(i) => i,
        None => {
            nodes.push(TreeNode {
                name,
                path: path.clone(),
                children: Some(Vec::new()),
            });
            nodes.len() - 1
        }
    };
    if let Some(children) = nodes[idx].children.as_mut() {
        insert(children, &path, rest);
    }
}

fn sort(nodes: &mut [TreeNode]) {
    nodes.sort_by(|a, b| match (a.is_dir(), b.is_dir()) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        _ => natural_cmp(&a.name, &b.name),
    });
    for n in nodes {
        if let Some(c) = n.children.as_mut() {
            sort(c);
        }
    }
}

fn flatten(nodes: &[TreeNode], out: &mut Vec<PathBuf>) {
    for n in nodes {
        match &n.children {
            Some(c) => flatten(c, out),
            None => out.push(n.path.clone()),
        }
    }
}

/// Case-insensitive comparison where digit runs compare by value ("2" < "10").
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let mut na = String::new();
                while let Some(c) = a.peek().copied().filter(char::is_ascii_digit) {
                    na.push(c);
                    a.next();
                }
                let mut nb = String::new();
                while let Some(c) = b.peek().copied().filter(char::is_ascii_digit) {
                    nb.push(c);
                    b.next();
                }
                let (ta, tb) = (na.trim_start_matches('0'), nb.trim_start_matches('0'));
                let ord = ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(x), Some(y)) => {
                let ord = x.to_lowercase().cmp(y.to_lowercase());
                if ord != Ordering::Equal {
                    return ord;
                }
                a.next();
                b.next();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn builds_sorted_tree_of_markdown_files() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        fs::create_dir_all(r.join("notas/sub")).unwrap();
        fs::create_dir_all(r.join("vacía")).unwrap();
        fs::create_dir_all(r.join(".oculta")).unwrap();
        for f in [
            "b.md",
            "a10.md",
            "a2.md",
            "notas/x.md",
            "notas/sub/y.markdown",
            "vacía/foto.png",
            ".oculta/z.md",
            "ignorada.md",
        ] {
            fs::write(r.join(f), "x").unwrap();
        }
        fs::write(r.join(".gitignore"), "ignorada.md\n").unwrap();
        let t = scan(r, true).unwrap();
        let names: Vec<_> = t.nodes.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["notas", "a2.md", "a10.md", "b.md"]);
        assert_eq!(t.files.len(), 5);
        assert!(t.files[0].ends_with("notas/sub/y.markdown"));
        let all = scan(r, false).unwrap();
        assert_eq!(all.files.len(), 6);
    }

    #[test]
    fn natural_order() {
        assert_eq!(natural_cmp("file2", "file10"), Ordering::Less);
        assert_eq!(natural_cmp("B", "a"), Ordering::Greater);
        assert_eq!(natural_cmp("01-x", "1-x"), Ordering::Equal);
    }
}
