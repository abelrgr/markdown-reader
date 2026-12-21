//! Code highlighting with syntect. Output uses CSS classes (`hl-…`) so the
//! colours come from the app's light and dark themes.

use std::sync::LazyLock;
use syntect::html::{ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

/// Blocks larger than this are shown without colours, to keep rendering fast.
const MAX_HIGHLIGHT_BYTES: usize = 256 * 1024;

const CLASS_STYLE: ClassStyle = ClassStyle::SpacedPrefixed { prefix: "hl-" };

/// Loads the syntax definitions in the background so the first document renders fast.
pub fn warm_up() {
    LazyLock::force(&SYNTAXES);
}

fn find_syntax(lang: &str) -> Option<&'static SyntaxReference> {
    let lang = lang.trim().to_ascii_lowercase();
    if lang.is_empty() {
        return None;
    }
    let alias = match lang.as_str() {
        "sh" | "shell" | "zsh" | "console" => "bash",
        "ts" | "tsx" => "typescript",
        "js" | "jsx" | "mjs" | "cjs" => "javascript",
        "yml" => "yaml",
        "py" => "python",
        "rs" => "rust",
        "md" => "markdown",
        "c++" => "cpp",
        "cs" | "csharp" => "c#",
        "ps1" | "pwsh" => "powershell",
        "dockerfile" => "Dockerfile",
        other => other,
    };
    SYNTAXES
        .find_syntax_by_token(alias)
        .or_else(|| SYNTAXES.find_syntax_by_name(alias))
        .or_else(|| {
            SYNTAXES
                .syntaxes()
                .iter()
                .find(|s| s.name.eq_ignore_ascii_case(alias))
        })
}

/// Returns highlighted HTML (spans only, no `<pre>`), or escaped text when the
/// language is unknown or the block too large.
pub fn highlight(code: &str, lang: &str) -> String {
    let syntax = match find_syntax(lang) {
        Some(s) if code.len() <= MAX_HIGHLIGHT_BYTES => s,
        _ => return crate::escape_html(code),
    };
    let mut generator = ClassedHTMLGenerator::new_with_class_style(syntax, &SYNTAXES, CLASS_STYLE);
    for line in LinesWithEndings::from(code) {
        if generator
            .parse_html_for_line_which_includes_newline(line)
            .is_err()
        {
            return crate::escape_html(code);
        }
    }
    generator.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_known_languages_with_classes() {
        let html = highlight("fn main() {}\n", "rust");
        assert!(
            html.contains("hl-storage") || html.contains("hl-keyword"),
            "{html}"
        );
        let toml = highlight("[a]\nb = \"c\"\n", "toml");
        assert!(toml.contains("hl-string"), "{toml}");
    }

    #[test]
    fn escapes_unknown_languages() {
        assert_eq!(highlight("<b>&</b>", "nope"), "&lt;b&gt;&amp;&lt;/b&gt;");
        assert_eq!(highlight("<x>", ""), "&lt;x&gt;");
    }
}
