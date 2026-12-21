//! Stroke icons (24×24, drawn with `currentColor`).

use dioxus::prelude::*;

fn shape(name: &str) -> &'static str {
    match name {
        "search" => r#"<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>"#,
        "moon" => r#"<path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"/>"#,
        "sun" => {
            r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>"#
        }
        "settings" => {
            r#"<path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/>"#
        }
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "alert" => r#"<path d="M12 3 2 20h20z"/><path d="M12 10v4M12 17h.01"/>"#,
        "note" => r#"<path d="M5 4h14v10l-6 6H5z"/><path d="M13 20v-6h6M9 9h6M9 13h3"/>"#,
        "trash" => r#"<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/>"#,
        "x" => r#"<path d="M6 6l12 12M18 6 6 18"/>"#,
        "file" => {
            r#"<path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z"/><path d="M14 3v6h6"/>"#
        }
        "folder" => {
            r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#
        }
        "chevron-right" => r#"<path d="m9 6 6 6-6 6"/>"#,
        "chevron-down" => r#"<path d="m6 9 6 6 6-6"/>"#,
        "chevron-up" => r#"<path d="m6 15 6-6 6 6"/>"#,
        "download" => r#"<path d="M12 3v12m-5-5 5 5 5-5M5 21h14"/>"#,
        "upload" => r#"<path d="M12 15V3m-5 5 5-5 5 5M5 21h14"/>"#,
        "focus" => r#"<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>"#,
        "minimize" => r#"<path d="M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5"/>"#,
        "printer" => {
            r#"<path d="M6 9V3h12v6M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><path d="M6 14h12v7H6z"/>"#
        }
        "refresh" => {
            r#"<path d="M20 11A8 8 0 0 0 6.3 6.3L4 8.5M4 4v4.5h4.5M4 13a8 8 0 0 0 13.7 4.7l2.3-2.2M20 20v-4.5h-4.5"/>"#
        }
        "pin" => r#"<path d="M12 17v5M9 3h6l-1 7 4 3H6l4-3z"/>"#,
        "sidebar" => r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/>"#,
        "list" => r#"<path d="M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01"/>"#,
        "command" => r#"<path d="M4 17l6-6-6-6M12 19h8"/>"#,
        "type" => r#"<path d="M4 7V5h16v2M9 19h6M12 5v14"/>"#,
        "link" => {
            r#"<path d="M10 14a5 5 0 0 0 7 0l3-3a5 5 0 0 0-7-7l-1 1M14 10a5 5 0 0 0-7 0l-3 3a5 5 0 0 0 7 7l1-1"/>"#
        }
        "copy" => {
            r#"<rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1"/>"#
        }
        "eye" => {
            r#"<path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>"#
        }
        "power" => r#"<path d="M12 2v10M18.4 6.6a9 9 0 1 1-12.8 0"/>"#,
        "keyboard" => {
            r#"<rect x="2" y="6" width="20" height="12" rx="2"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10"/>"#
        }
        "zoom-in" => r#"<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5M11 8v6M8 11h6"/>"#,
        "zoom-out" => r#"<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5M8 11h6"/>"#,
        "circle-half" => {
            r#"<circle cx="12" cy="12" r="9"/><path d="M12 3v18" /><path d="M12 3a9 9 0 0 1 0 18z" fill="currentColor"/>"#
        }
        "play" => r#"<path d="M7 4v16l13-8z"/>"#,
        "pause" => r#"<path d="M8 5v14M16 5v14"/>"#,
        "skip-back" => r#"<path d="M19 5v14L9 12zM5 5v14"/>"#,
        "skip-forward" => r#"<path d="M5 5v14l10-7zM19 5v14"/>"#,
        "volume" => {
            r#"<path d="M4 9v6h4l5 4V5L8 9z"/><path d="M16.5 8.5a5 5 0 0 1 0 7M19 6a8.5 8.5 0 0 1 0 12"/>"#
        }
        "slides" => {
            r#"<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M12 16v4M8 20h8"/>"#
        }
        "history" => r#"<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5M12 7v5l3 2"/>"#,
        "grid" => {
            r#"<rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/>"#
        }
        "chevron-left" => r#"<path d="m15 6-6 6 6 6"/>"#,
        "graph" => {
            r#"<circle cx="6" cy="6" r="2.5"/><circle cx="18" cy="8" r="2.5"/><circle cx="10" cy="18" r="2.5"/><path d="M8.3 7 15.6 7.6M7 8.3l2.2 7.3M16.6 10.1l-4.8 6"/>"#
        }
        "cards" => {
            r#"<rect x="3" y="7" width="14" height="13" rx="2"/><path d="M7 4h12a2 2 0 0 1 2 2v11"/>"#
        }
        "columns" => r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M12 4v16"/>"#,
        "swap" => r#"<path d="M7 7h13l-3-3M17 17H4l3 3"/>"#,
        "check" => r#"<path d="m5 12 5 5 9-10"/>"#,
        "arrow-left" => r#"<path d="M19 12H5m6-6-6 6 6 6"/>"#,
        _ => r#"<circle cx="12" cy="12" r="2"/>"#,
    }
}

#[component]
pub fn Icon(name: &'static str) -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            dangerous_inner_html: shape(name),
        }
    }
}
