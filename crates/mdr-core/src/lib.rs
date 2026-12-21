//! Core of Markdown Reader: everything that does not need a window.

pub mod diff;
pub mod document;
pub mod epub;
pub mod export;
pub mod fuzzy;
pub mod graph;
pub mod highlight;
pub mod history;
pub mod i18n;
pub mod links;
pub mod localurl;
pub mod notes;
pub mod reads;
pub mod render;
pub mod review;
pub mod search;
pub mod settings;
pub mod speech;
pub mod tasks;
pub mod tree;

pub use i18n::{Lang, T};

/// Escapes text for use in HTML content and attribute values.
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}
