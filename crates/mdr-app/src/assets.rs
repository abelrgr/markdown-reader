//! Files compiled into the binary (styles, fonts, Mermaid) and the handlers
//! that serve them, plus local images, to the webview.

use dioxus::desktop::wry::http::{Response, StatusCode};
use dioxus::desktop::{AssetRequest, RequestAsyncResponder};
use std::borrow::Cow;

pub const CSS: &str = include_str!("../../../assets/app.css");
pub const BRIDGE_JS: &str = include_str!("../../../assets/bridge.js");

/// URL prefix of local files referenced by documents (see [`serve_local`]).
pub const LOCAL_PREFIX: &str = "/local";

const FILES: &[(&str, &str, &[u8])] = &[
    (
        "fonts/InterVariable.woff2",
        "font/woff2",
        include_bytes!("../../../assets/fonts/InterVariable.woff2"),
    ),
    (
        "fonts/Literata.ttf",
        "font/ttf",
        include_bytes!("../../../assets/fonts/Literata.ttf"),
    ),
    (
        "fonts/Literata-Italic.ttf",
        "font/ttf",
        include_bytes!("../../../assets/fonts/Literata-Italic.ttf"),
    ),
    (
        "fonts/JetBrainsMono.ttf",
        "font/ttf",
        include_bytes!("../../../assets/fonts/JetBrainsMono.ttf"),
    ),
    (
        "mermaid.min.js",
        "text/javascript",
        include_bytes!("../../../assets/vendor/mermaid.min.js"),
    ),
];

/// Extra `<head>` content: the stylesheet.
pub fn head() -> String {
    format!("<meta name=\"color-scheme\" content=\"light dark\"><style>{CSS}</style>")
}

/// Serves `/app/<file>` from the embedded files.
pub fn serve_app(req: AssetRequest, responder: RequestAsyncResponder) {
    let path = req.uri().path().trim_start_matches('/');
    let name = path.strip_prefix("app/").unwrap_or(path);
    match FILES.iter().find(|(n, _, _)| *n == name) {
        Some((_, mime, bytes)) => responder.respond(
            Response::builder()
                .header("Content-Type", *mime)
                .header("Cache-Control", "max-age=31536000, immutable")
                .body(Cow::Borrowed(*bytes))
                .expect("valid response"),
        ),
        None => responder.respond(not_found()),
    }
}

/// Serves `/local/<absolute path>`: images and media next to documents. Only
/// media file types are served, so a document cannot read other local files.
pub fn serve_local(req: AssetRequest, responder: RequestAsyncResponder) {
    let raw = req.uri().path();
    let encoded = raw.strip_prefix(LOCAL_PREFIX).unwrap_or(raw);
    let path = mdr_core::localurl::decode_path(encoded);
    let Some(mime) = media_type(&path) else {
        responder.respond(not_found());
        return;
    };
    tokio::task::spawn_blocking(move || {
        let response = match std::fs::read(&path) {
            Ok(bytes) => Response::builder()
                .header("Content-Type", mime)
                .header("Cache-Control", "no-cache")
                .body(Cow::Owned(bytes))
                .expect("valid response"),
            Err(_) => not_found(),
        };
        responder.respond(response);
    });
}

fn not_found() -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Cow::Borrowed(&b"not found"[..]))
        .expect("valid response")
}

fn media_type(path: &std::path::Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        _ => return None,
    })
}

/// The window icon, drawn in code: an ink-coloured rounded square with a
/// paper-coloured downward arrow (the "↓" of "M↓").
pub fn window_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    const N: u32 = 64;
    let mut rgba = vec![0u8; (N * N * 4) as usize];
    let ink = [0x1D, 0x1C, 0x1A];
    let paper = [0xF4, 0xF3, 0xF0];
    let radius = 14.0f32;
    for y in 0..N {
        for x in 0..N {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // Rounded-square coverage.
            let cx = fx.clamp(radius, N as f32 - radius);
            let cy = fy.clamp(radius, N as f32 - radius);
            let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            let alpha = (radius + 0.5 - d).clamp(0.0, 1.0);
            if alpha == 0.0 {
                continue;
            }
            // Arrow: a vertical bar and a chevron.
            let bar = (fx - 32.0).abs() < 4.0 && (14.0..44.0).contains(&fy);
            let t = fy - 30.0;
            let chevron = (0.0..20.0).contains(&t) && ((fx - 32.0).abs() - (20.0 - t)).abs() < 4.0;
            let base = (fy - 52.0).abs() < 3.0 && (fx - 32.0).abs() < 16.0;
            let c = if bar || chevron || base { paper } else { ink };
            let i = ((y * N + x) * 4) as usize;
            rgba[i..i + 3].copy_from_slice(&c);
            rgba[i + 3] = (alpha * 255.0) as u8;
        }
    }
    dioxus::desktop::tao::window::Icon::from_rgba(rgba, N, N).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_only_media_types() {
        assert_eq!(
            media_type(std::path::Path::new("/a/b.PNG")),
            Some("image/png")
        );
        assert_eq!(media_type(std::path::Path::new("/etc/passwd")), None);
        assert_eq!(media_type(std::path::Path::new("/a/notes.md")), None);
    }

    #[test]
    fn embedded_files_are_present() {
        assert!(FILES.iter().all(|(_, _, b)| b.len() > 1000));
        assert!(CSS.contains("--accent"));
        assert!(BRIDGE_JS.contains("dioxus.recv"));
    }

    #[test]
    fn icon_builds() {
        assert!(window_icon().is_some());
    }
}
