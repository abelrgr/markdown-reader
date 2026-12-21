//! EPUB 3 books from rendered documents: one chapter per document (or per section), with their
//! local images, links between chapters kept and a generated cover.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct Chapter {
    pub title: String,
    /// The rendered, sanitized HTML of the chapter.
    pub html: String,
    /// The document it comes from (for its images and links to it).
    pub source: PathBuf,
    /// Notes to put at its end (anchor, note text).
    pub notes: Vec<(String, String)>,
}

pub struct Book {
    pub title: String,
    pub author: String,
    /// Language code, for example `en`.
    pub lang: String,
    /// Cover colour, `#RRGGBB`.
    pub cover: String,
    pub chapters: Vec<Chapter>,
    /// The URL prefix the renderer used for local files (`/local`).
    pub local_prefix: String,
    /// Heading for the notes at the end of each chapter.
    pub notes_title: String,
}

/// Writes the book to `out` and returns its size in bytes.
pub fn write(book: &Book, out: &Path) -> std::io::Result<u64> {
    let mut zip = Zip::default();
    zip.add("mimetype", b"application/epub+zip");
    zip.add(
        "META-INF/container.xml",
        br#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>
"#,
    );
    // Chapter file of each source document, for links between them.
    let files: HashMap<PathBuf, String> = book
        .chapters
        .iter()
        .enumerate()
        .map(|(i, c)| (c.source.clone(), format!("ch{:02}.xhtml", i + 1)))
        .collect();
    let mut images: Vec<(String, String)> = Vec::new(); // (zip name, media type)
    let mut image_of: HashMap<PathBuf, String> = HashMap::new();
    let mut manifest = String::new();
    let mut spine = String::new();
    let mut nav = String::new();
    for (i, c) in book.chapters.iter().enumerate() {
        let name = format!("ch{:02}.xhtml", i + 1);
        let mut body = xhtml(&c.html);
        body = rewrite_images(&body, &book.local_prefix, |path| {
            if let Some(n) = image_of.get(path) {
                return Some(n.clone());
            }
            let ext = path.extension()?.to_str()?.to_ascii_lowercase();
            let media = match ext.as_str() {
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                "gif" => "image/gif",
                "svg" => "image/svg+xml",
                "webp" => "image/webp",
                _ => return None,
            };
            let bytes = std::fs::read(path).ok()?;
            let n = format!("images/img{:03}.{ext}", images.len() + 1);
            zip.add(&format!("OEBPS/{n}"), &bytes);
            images.push((n.clone(), media.to_string()));
            image_of.insert(path.to_path_buf(), n.clone());
            Some(n)
        });
        body = rewrite_links(&body, c.source.parent(), &files);
        let mut notes = String::new();
        if !c.notes.is_empty() {
            notes.push_str(&format!(
                "<section class=\"book-notes\"><h2>{}</h2><ol>",
                esc(&book.notes_title)
            ));
            for (about, text) in &c.notes {
                notes.push_str(&format!(
                    "<li><blockquote>{}</blockquote><p>{}</p></li>",
                    esc(about),
                    esc(text).replace('\n', "<br/>")
                ));
            }
            notes.push_str("</ol></section>");
        }
        let page = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"{lang}\" xml:lang=\"{lang}\"><head><meta charset=\"utf-8\"/><title>{title}</title><link rel=\"stylesheet\" href=\"style.css\"/></head><body><section epub:type=\"chapter\">{body}{notes}</section></body></html>\n",
            lang = esc(&book.lang),
            title = esc(&c.title),
        );
        let math = if page.contains("<math") {
            " properties=\"mathml\""
        } else {
            ""
        };
        zip.add(&format!("OEBPS/{name}"), page.as_bytes());
        manifest.push_str(&format!(
            "<item id=\"c{n}\" href=\"{name}\" media-type=\"application/xhtml+xml\"{math}/>\n",
            n = i + 1
        ));
        spine.push_str(&format!("<itemref idref=\"c{}\"/>\n", i + 1));
        nav.push_str(&format!(
            "<li><a href=\"{name}\">{}</a></li>\n",
            esc(&c.title)
        ));
    }
    for (k, (n, media)) in images.iter().enumerate() {
        manifest.push_str(&format!(
            "<item id=\"i{}\" href=\"{n}\" media-type=\"{media}\"/>\n",
            k + 1
        ));
    }
    zip.add("OEBPS/style.css", STYLE.as_bytes());
    zip.add("OEBPS/cover.xhtml", cover(book).as_bytes());
    zip.add(
        "OEBPS/nav.xhtml",
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"{lang}\" xml:lang=\"{lang}\"><head><meta charset=\"utf-8\"/><title>{t}</title></head><body><nav epub:type=\"toc\" id=\"toc\"><h1>{t}</h1><ol>\n{nav}</ol></nav></body></html>\n",
            lang = esc(&book.lang),
            t = esc(&book.title)
        )
        .as_bytes(),
    );
    let id = crate::render::sha256_hex(&format!(
        "{}{}{}",
        book.title,
        book.author,
        crate::settings::now()
    ));
    let modified = modified_stamp(crate::settings::now());
    let opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid" xml:lang="{lang}">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="bookid">urn:uuid:{u1}-{u2}-{u3}-{u4}-{u5}</dc:identifier>
<dc:title>{title}</dc:title>
<dc:creator>{author}</dc:creator>
<dc:language>{lang}</dc:language>
<meta property="dcterms:modified">{modified}</meta>
</metadata>
<manifest>
<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
<item id="cover" href="cover.xhtml" media-type="application/xhtml+xml" properties="svg"/>
<item id="css" href="style.css" media-type="text/css"/>
{manifest}</manifest>
<spine>
<itemref idref="cover"/>
{spine}</spine>
</package>
"#,
        lang = esc(&book.lang),
        title = esc(&book.title),
        author = esc(&book.author),
        u1 = &id[0..8],
        u2 = &id[8..12],
        u3 = &id[12..16],
        u4 = &id[16..20],
        u5 = &id[20..32],
    );
    zip.add("OEBPS/content.opf", opf.as_bytes());
    let bytes = zip.finish();
    std::fs::File::create(out)?.write_all(&bytes)?;
    Ok(bytes.len() as u64)
}

const STYLE: &str = "body { font-family: serif; line-height: 1.55; margin: 0 5%; }\n\
h1, h2, h3, h4 { font-family: sans-serif; line-height: 1.25; }\n\
pre { white-space: pre-wrap; font-size: .85em; background: #f4f3f0; padding: .6em .8em; }\n\
code { font-family: monospace; }\n\
table { border-collapse: collapse; } td, th { border: 1px solid #ccc; padding: .2em .5em; }\n\
img { max-width: 100%; }\n\
blockquote { margin: .5em 0 .5em 1em; color: #555; }\n\
.book-notes { margin-top: 2em; border-top: 1px solid #ccc; font-size: .9em; }\n";

fn cover(book: &Book) -> String {
    // A plain colour block with the title and author, as an SVG page.
    let lines = wrap(&book.title, 18);
    let mut text = String::new();
    for (i, l) in lines.iter().enumerate() {
        text.push_str(&format!(
            "<text x=\"60\" y=\"{}\" font-family=\"sans-serif\" font-size=\"64\" font-weight=\"700\" fill=\"#FFFFFF\">{}</text>",
            260 + i * 78,
            esc(l)
        ));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><meta charset=\"utf-8\"/><title>{t}</title><style>body{{margin:0}} svg{{width:100%;height:100%}}</style></head><body epub:type=\"cover\"><svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 800 1200\" preserveAspectRatio=\"xMidYMid meet\"><rect width=\"800\" height=\"1200\" fill=\"{c}\"/>{text}<text x=\"60\" y=\"1100\" font-family=\"sans-serif\" font-size=\"34\" fill=\"#FFFFFF\" opacity=\"0.85\">{a}</text></svg></body></html>\n",
        t = esc(&book.title),
        c = esc(&book.cover),
        a = esc(&book.author),
    )
}

fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for w in s.split_whitespace() {
        let last = lines.last_mut().expect("one line");
        if !last.is_empty() && last.chars().count() + 1 + w.chars().count() > width {
            lines.push(w.to_string());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(w);
        }
    }
    lines.truncate(7);
    lines
}

fn esc(s: &str) -> String {
    crate::escape_html(s)
}

/// HTML as the sanitizer writes it, made into well-formed XHTML.
pub fn xhtml(html: &str) -> String {
    let buttons = regex::Regex::new(r"(?s)<button\b[^>]*>.*?</button>").expect("valid");
    let void = regex::Regex::new(
        r"<(br|hr|img|input|col|source|wbr|area|meta|link|track|embed)\b([^>]*?)\s*/?>",
    )
    .expect("valid");
    let s = buttons.replace_all(html, "");
    let s = void.replace_all(&s, "<$1$2/>");
    let s = s.replace("&nbsp;", "&#160;");
    let math = regex::Regex::new(r"<math(\s|>)").expect("valid");
    math.replace_all(&s, |c: &regex::Captures| {
        format!(
            "<math xmlns=\"http://www.w3.org/1998/Math/MathML\"{}",
            &c[1]
        )
    })
    .replace(
        "xmlns=\"http://www.w3.org/1998/Math/MathML\" xmlns=\"http://www.w3.org/1998/Math/MathML\"",
        "xmlns=\"http://www.w3.org/1998/Math/MathML\"",
    )
}

/// Local images (`<prefix>/<path>`) become files in the book.
fn rewrite_images(
    html: &str,
    prefix: &str,
    mut add: impl FnMut(&Path) -> Option<String>,
) -> String {
    let re = regex::Regex::new(r#"src="([^"]*)""#).expect("valid");
    re.replace_all(html, |c: &regex::Captures| {
        let src = &c[1];
        let local = src
            .strip_prefix(prefix)
            .map(crate::localurl::decode_path)
            .and_then(|p| add(&p));
        match local {
            Some(n) => format!("src=\"{n}\""),
            None => c[0].to_string(),
        }
    })
    .into_owned()
}

/// Links to documents in the book point to their chapters; links to other local files lose
/// their address (they cannot be followed from an e-reader).
fn rewrite_links(html: &str, dir: Option<&Path>, files: &HashMap<PathBuf, String>) -> String {
    let re = regex::Regex::new(r#"href="([^"]*)""#).expect("valid");
    re.replace_all(html, |c: &regex::Captures| {
        let href = c[1].replace("&amp;", "&");
        let lower = href.to_ascii_lowercase();
        if href.starts_with('#')
            || lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("mailto:")
        {
            return c[0].to_string();
        }
        let anchor = href.split_once('#').map(|(_, a)| a).unwrap_or("");
        let target = dir.and_then(|d| crate::localurl::resolve_relative(d, &href));
        match target.and_then(|t| files.get(&t)) {
            Some(ch) if anchor.is_empty() => format!("href=\"{ch}\""),
            Some(ch) => format!("href=\"{ch}#{}\"", esc(anchor)),
            None => "data-href=\"\"".to_string(),
        }
    })
    .into_owned()
}

/// `2026-12-21T10:00:00Z` for a Unix time.
fn modified_stamp(t: u64) -> String {
    let (y, m, d) = crate::tasks::civil_from_days((t / 86_400) as i64);
    let s = t % 86_400;
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// A ZIP archive with stored (uncompressed) entries, which EPUB readers accept.
#[derive(Default)]
struct Zip {
    data: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

impl Zip {
    fn add(&mut self, name: &str, bytes: &[u8]) {
        let crc = crc32(bytes);
        let offset = self.data.len() as u32;
        let size = bytes.len() as u32;
        let n = name.as_bytes();
        // Local file header.
        self.data.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        self.data.extend_from_slice(&[20, 0, 0, 8, 0, 0, 0, 0]); // version, UTF-8 names, stored, time
        self.data.extend_from_slice(&[0x95, 0x59]); // date: 2024-12-21
        self.data.extend_from_slice(&crc.to_le_bytes());
        self.data.extend_from_slice(&size.to_le_bytes());
        self.data.extend_from_slice(&size.to_le_bytes());
        self.data.extend_from_slice(&(n.len() as u16).to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(n);
        self.data.extend_from_slice(bytes);
        // Central directory entry.
        self.central
            .extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        self.central
            .extend_from_slice(&[20, 0, 20, 0, 0, 8, 0, 0, 0, 0, 0x95, 0x59]);
        self.central.extend_from_slice(&crc.to_le_bytes());
        self.central.extend_from_slice(&size.to_le_bytes());
        self.central.extend_from_slice(&size.to_le_bytes());
        self.central
            .extend_from_slice(&(n.len() as u16).to_le_bytes());
        self.central.extend_from_slice(&[0; 12]); // extra, comment, disk, attributes
        self.central.extend_from_slice(&offset.to_le_bytes());
        self.central.extend_from_slice(n);
        self.count += 1;
    }

    fn finish(mut self) -> Vec<u8> {
        let at = self.data.len() as u32;
        let len = self.central.len() as u32;
        self.data.extend_from_slice(&self.central);
        self.data.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        self.data.extend_from_slice(&[0, 0, 0, 0]);
        self.data.extend_from_slice(&self.count.to_le_bytes());
        self.data.extend_from_slice(&self.count.to_le_bytes());
        self.data.extend_from_slice(&len.to_le_bytes());
        self.data.extend_from_slice(&at.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data
    }
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_the_standard() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn makes_well_formed_xhtml() {
        let x = xhtml(
            "<p>a<br>b <img src=\"x.png\" alt=\"\"> <input type=\"checkbox\" checked=\"\" disabled=\"\"></p><math display=\"block\"><mi>x</mi></math><pre><button type=\"button\" class=\"copy-code\">Copy</button><code>1</code></pre>",
        );
        assert!(x.contains("<br/>"));
        assert!(x.contains("<img src=\"x.png\" alt=\"\"/>"));
        assert!(x.contains("disabled=\"\"/>"));
        assert!(x.contains("<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display"));
        assert!(!x.contains("button"));
    }

    #[test]
    fn writes_a_book_with_chapters_images_and_links() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a.md");
        let b = d.path().join("b.md");
        let img = d.path().join("pic.png");
        std::fs::write(&img, [137, 80, 78, 71]).unwrap();
        let opts = crate::render::RenderOptions {
            base_dir: Some(d.path().to_path_buf()),
            local_url_prefix: "/local".into(),
            ..Default::default()
        };
        let ra = crate::render::render("# A\n\n![p](pic.png) [to b](b.md#x) [gone](c.md)\n", &opts);
        let rb = crate::render::render("# B\n\nText.\n", &opts);
        let book = Book {
            title: "My Book".into(),
            author: "Me".into(),
            lang: "en".into(),
            cover: "#2B57D6".into(),
            chapters: vec![
                Chapter {
                    title: "A".into(),
                    html: ra.html,
                    source: a,
                    notes: vec![("quote".into(), "my note".into())],
                },
                Chapter {
                    title: "B".into(),
                    html: rb.html,
                    source: b,
                    notes: Vec::new(),
                },
            ],
            local_prefix: "/local".into(),
            notes_title: "Notes".into(),
        };
        let out = d.path().join("book.epub");
        let size = write(&book, &out).unwrap();
        let bytes = std::fs::read(&out).unwrap();
        assert_eq!(bytes.len() as u64, size);
        assert_eq!(&bytes[30..38], b"mimetype");
        assert_eq!(&bytes[38..58], b"application/epub+zip");
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            text.contains("href=\"ch02.xhtml#x\""),
            "links between chapters"
        );
        assert!(text.contains("src=\"images/img001.png\""));
        assert!(text.contains("my note"));
        assert!(text.contains("<dc:title>My Book</dc:title>"));
    }
}
