//! Local files referenced by a document (images) are served to the webview
//! through the app's own URL scheme. These helpers turn an absolute path into
//! the path part of such a URL and back.

use percent_encoding::{AsciiSet, CONTROLS, percent_decode_str, utf8_percent_encode};
use std::path::{Path, PathBuf};

/// Characters escaped in a path segment.
pub const PATH_SEGMENT: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}')
    .add(b'\\')
    .add(b'^')
    .add(b'|')
    .add(b'[')
    .add(b']')
    .add(b'\'');

/// Encodes an absolute path as a URL path starting with `/`.
/// On Windows, `C:\a\b.png` becomes `/C:/a/b.png`.
pub fn encode_path(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let mut out = String::with_capacity(s.len() + 8);
    if !s.starts_with('/') {
        out.push('/');
    }
    for (i, seg) in s.split('/').enumerate() {
        if i > 0 {
            out.push('/');
        }
        out.extend(utf8_percent_encode(seg, PATH_SEGMENT));
    }
    out
}

/// Decodes a URL path produced by [`encode_path`].
pub fn decode_path(url_path: &str) -> PathBuf {
    let decoded = percent_decode_str(url_path)
        .decode_utf8_lossy()
        .into_owned();
    // "/C:/x" -> "C:/x" on Windows.
    let bytes = decoded.as_bytes();
    if cfg!(windows) && bytes.len() > 3 && bytes[0] == b'/' && bytes[2] == b':' {
        return PathBuf::from(&decoded[1..]);
    }
    PathBuf::from(decoded)
}

/// Decodes percent escapes in a link or image destination written in Markdown.
pub fn decode_component(s: &str) -> String {
    percent_decode_str(s).decode_utf8_lossy().into_owned()
}

/// Resolves a link destination relative to the folder of the current document.
/// Returns `None` for URLs with a scheme (http:, mailto:, …) and bare fragments.
pub fn resolve_relative(base_dir: &Path, dest: &str) -> Option<PathBuf> {
    let dest = dest.split('#').next().unwrap_or("");
    let dest = dest.split('?').next().unwrap_or("");
    if dest.is_empty() || has_scheme(dest) {
        if let Some(rest) = dest.strip_prefix("file://") {
            return Some(decode_path(rest));
        }
        return None;
    }
    let decoded = decode_component(dest);
    let p = Path::new(&decoded);
    Some(if p.is_absolute() {
        p.to_path_buf()
    } else {
        normalize(&base_dir.join(p))
    })
}

/// True for `scheme:` prefixes such as `https:` (but not a Windows drive `C:`).
pub fn has_scheme(s: &str) -> bool {
    match s.find(':') {
        Some(i) if i > 1 => s[..i]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.'),
        _ => false,
    }
}

/// Removes `.` and `..` components without touching the file system.
pub fn normalize(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_paths_with_spaces_and_accents() {
        let p = Path::new("/home/ana/My Notes - Café/img #1.png");
        let enc = encode_path(p);
        assert_eq!(enc, "/home/ana/My%20Notes%20-%20Caf%C3%A9/img%20%231.png");
        assert_eq!(decode_path(&enc), p);
    }

    #[test]
    fn resolves_relative_destinations() {
        let base = Path::new("/docs/notes");
        assert_eq!(
            resolve_relative(base, "../img/a%20b.png#x"),
            Some(PathBuf::from("/docs/img/a b.png"))
        );
        assert_eq!(
            resolve_relative(base, "./other.md"),
            Some(PathBuf::from("/docs/notes/other.md"))
        );
        assert_eq!(resolve_relative(base, "https://example.com/a.png"), None);
        assert_eq!(resolve_relative(base, "#heading"), None);
        assert_eq!(
            resolve_relative(base, "file:///tmp/x.png"),
            Some(PathBuf::from("/tmp/x.png"))
        );
    }

    #[test]
    fn detects_schemes() {
        assert!(has_scheme("https://x"));
        assert!(has_scheme("mailto:a@b"));
        assert!(!has_scheme("C:/x"));
        assert!(!has_scheme("notes/a.md"));
    }
}
