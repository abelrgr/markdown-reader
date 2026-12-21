//! Standalone HTML export.

use crate::escape_html;
use crate::i18n::Lang;

/// Builds a self-contained HTML page. `body_html` is the rendered article
/// (already sanitized, diagrams already drawn) and `css` the reader styles.
pub fn standalone_html(title: &str, body_html: &str, css: &str, lang: Lang) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"generator\" content=\"Markdown Reader {version}\">\n<title>{title}</title>\n\
         <style>\n{css}\n.copy-code{{display:none!important}}\n</style>\n</head>\n\
         <body class=\"export light surface-paper font-serif\">\n<main class=\"export-page\">\n<article class=\"markdown-body\">\n{body_html}\n</article>\n</main>\n</body>\n</html>\n",
        lang = lang.code(),
        version = env!("CARGO_PKG_VERSION"),
        title = escape_html(title),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_body_and_escapes_title() {
        let html = standalone_html("<Notes>", "<p>hello</p>", "p{color:red}", Lang::Es);
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("<html lang=\"es\">"));
        assert!(html.contains("<title>&lt;Notes&gt;</title>"));
        assert!(html.contains("<p>hello</p>"));
        assert!(html.contains("p{color:red}"));
    }
}
