//! Reading Markdown files from disk with encoding detection.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Files larger than this are refused.
pub const MAX_FILE_MB: u64 = 50;

pub const MARKDOWN_EXTENSIONS: &[&str] = &[
    "md", "markdown", "mdown", "mkd", "mkdn", "mdwn", "mdtxt", "mdtext", "mdx",
];

pub fn is_markdown(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        MARKDOWN_EXTENSIONS
            .iter()
            .any(|m| m.eq_ignore_ascii_case(e))
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    CrLf,
    Mixed,
    None,
}

impl LineEnding {
    pub fn label(self) -> &'static str {
        match self {
            LineEnding::Lf | LineEnding::None => "LF",
            LineEnding::CrLf => "CRLF",
            LineEnding::Mixed => "LF/CRLF",
        }
    }

    fn detect(text: &str) -> LineEnding {
        let crlf = text.matches("\r\n").count();
        let lf = text.matches('\n').count();
        match (crlf, lf) {
            (_, 0) => LineEnding::None,
            (0, _) => LineEnding::Lf,
            (c, l) if c == l => LineEnding::CrLf,
            _ => LineEnding::Mixed,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Document {
    pub path: PathBuf,
    pub text: String,
    pub encoding: &'static str,
    pub line_ending: LineEnding,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

impl Document {
    pub fn file_name(&self) -> String {
        file_name(&self.path)
    }
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum LoadError {
    #[error("not found")]
    NotFound,
    #[error("too large")]
    TooLarge,
    #[error("not a markdown file")]
    NotMarkdown,
    #[error("{0}")]
    Io(String),
}

/// Reads a Markdown file. Text in UTF-8 (with or without BOM), UTF-16 with BOM
/// and legacy encodings (detected with chardetng) is supported.
pub fn load(path: &Path) -> Result<Document, LoadError> {
    if !is_markdown(path) {
        return Err(LoadError::NotMarkdown);
    }
    let meta = std::fs::metadata(path).map_err(io_err)?;
    if meta.is_dir() {
        return Err(LoadError::NotMarkdown);
    }
    if meta.len() > MAX_FILE_MB * 1024 * 1024 {
        return Err(LoadError::TooLarge);
    }
    let bytes = std::fs::read(path).map_err(io_err)?;
    let (text, encoding) = decode(&bytes);
    Ok(Document {
        path: path.to_path_buf(),
        line_ending: LineEnding::detect(&text),
        text,
        encoding,
        size: meta.len(),
        modified: meta.modified().ok(),
    })
}

fn io_err(e: std::io::Error) -> LoadError {
    if e.kind() == std::io::ErrorKind::NotFound {
        LoadError::NotFound
    } else {
        LoadError::Io(e.to_string())
    }
}

pub fn decode(bytes: &[u8]) -> (String, &'static str) {
    if let Some((enc, bom_len)) = encoding_rs::Encoding::for_bom(bytes) {
        let (text, _) = enc.decode_without_bom_handling(&bytes[bom_len..]);
        return (text.into_owned(), enc.name());
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return (s.to_string(), "UTF-8");
    }
    let mut det = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
    det.feed(bytes, true);
    let enc = det.guess(None, chardetng::Utf8Detection::Allow);
    let (text, _, _) = enc.decode(bytes);
    (text.into_owned(), enc.name())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf8_bom_and_latin1() {
        assert_eq!(decode(b"\xEF\xBB\xBFhello"), ("hello".into(), "UTF-8"));
        let (t, e) = decode("naïve café, jalapeño and façade".as_bytes());
        assert_eq!(
            (t.as_str(), e),
            ("naïve café, jalapeño and façade", "UTF-8")
        );
        let latin1 = b"Caf\xe9 au lait, jalape\xf1o and a fa\xe7ade in the na\xefve style";
        let (t, e) = decode(latin1);
        assert!(t.starts_with("Café au lait, jalapeño"), "{t} {e}");
        assert_ne!(e, "UTF-8");
    }

    #[test]
    fn detects_line_endings() {
        assert_eq!(LineEnding::detect("a\nb\n"), LineEnding::Lf);
        assert_eq!(LineEnding::detect("a\r\nb\r\n"), LineEnding::CrLf);
        assert_eq!(LineEnding::detect("a\r\nb\n"), LineEnding::Mixed);
    }

    #[test]
    fn loads_markdown_and_refuses_others() {
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("a.md");
        std::fs::write(&md, "# Hello\r\n").unwrap();
        let doc = load(&md).unwrap();
        assert_eq!(doc.text, "# Hello\r\n");
        assert_eq!(doc.line_ending, LineEnding::CrLf);
        assert_eq!(
            load(&dir.path().join("x.md")).unwrap_err(),
            LoadError::NotFound
        );
        let txt = dir.path().join("a.txt");
        std::fs::write(&txt, "x").unwrap();
        assert_eq!(load(&txt).unwrap_err(), LoadError::NotMarkdown);
        assert!(is_markdown(Path::new("A.MARKDOWN")));
    }
}
