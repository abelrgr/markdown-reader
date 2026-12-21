//! Settings dialog.

use crate::commands::{self, Cmd};
use crate::state::{AppState, Overlay, Section};
use dioxus::prelude::*;
use mdr_core::settings::{
    FONT_SIZE_RANGE, FontFamily, LINE_HEIGHT_RANGE, LangChoice, Settings, Surface, Theme,
    WIDTH_RANGE,
};
use mdr_core::{T, i18n::fill};

#[component]
pub fn SettingsDialog(section: Section) -> Element {
    let mut app = use_context::<AppState>();
    let sections = [
        (Section::Appearance, T::Appearance),
        (Section::Behavior, T::Behavior),
        (Section::Shortcuts, T::Shortcuts),
        (Section::About, T::About),
    ];
    rsx! {
        div { class: "scrim", onclick: move |_| app.overlay.set(Overlay::None) }
        div { class: "dialog settings", role: "dialog", "aria-label": app.t(T::SettingsTitle),
            nav { "aria-label": app.t(T::SettingsTitle),
                h2 { {app.t(T::SettingsTitle)} }
                for (s, label) in sections {
                    button {
                        key: "{label:?}",
                        class: if s == section { "on" } else { "" },
                        "aria-current": if s == section { "page" } else { "false" },
                        onclick: move |_| app.overlay.set(Overlay::Settings(s)),
                        {app.t(label)}
                    }
                }
            }
            div { class: "settings-main",
                div { class: "settings-body",
                    match section {
                        Section::Appearance => rsx! { Appearance {} },
                        Section::Behavior => rsx! { Behavior {} },
                        Section::Shortcuts => rsx! { Shortcuts {} },
                        Section::About => rsx! { About {} },
                    }
                }
                div { class: "settings-foot",
                    button {
                        class: "btn",
                        onclick: move |_| app.update_settings(|s| {
                            let keep_sidebar = s.sidebar_visible;
                            *s = Settings { sidebar_visible: keep_sidebar, ..Default::default() };
                        }),
                        {app.t(T::Reset)}
                    }
                    button { class: "btn primary", onclick: move |_| app.overlay.set(Overlay::None), {app.t(T::Done)} }
                }
            }
        }
    }
}

#[component]
fn Appearance() -> Element {
    let app = use_context::<AppState>();
    let s = app.settings.read().clone();
    let themes = [
        (Theme::Light, T::ThemeLight, "#F4F3F0", "#EAE8E3", "#FFFFFF"),
        (Theme::Dark, T::ThemeDark, "#141413", "#252522", "#1C1C1A"),
        (
            Theme::System,
            T::ThemeSystem,
            "linear-gradient(90deg,#F4F3F0 50%,#141413 50%)",
            "#C9C6BF",
            "#8A8780",
        ),
    ];
    let surfaces = [
        (Surface::Paper, T::SurfacePaper, "#FFFFFF", "#1D1C1A"),
        (Surface::Sepia, T::SurfaceSepia, "#F6EEDC", "#3B2F1E"),
        (Surface::Contrast, T::SurfaceContrast, "#000000", "#FFFFFF"),
    ];
    let fonts = [
        (FontFamily::Serif, T::FontSerif, "var(--font-serif)"),
        (FontFamily::Sans, T::FontSans, "var(--font-ui)"),
        (FontFamily::Mono, T::FontMono, "var(--font-mono)"),
    ];
    rsx! {
        section {
            h3 { {app.t(T::Theme)} }
            div { class: "theme-cards",
                for (t, label, bg, side, page) in themes {
                    button {
                        key: "{label:?}",
                        class: if s.theme == t { "theme-card on" } else { "theme-card" },
                        "aria-pressed": "{s.theme == t}",
                        onclick: move |_| app.update_settings(|s| s.theme = t),
                        span { class: "sw", style: "background: {bg}",
                            i { style: "background: {side}" }
                            i { style: "background: {page}" }
                        }
                        {app.t(label)}
                    }
                }
            }
        }
        section {
            h3 { {app.t(T::ReadingSurface)} }
            div { class: "choices",
                for (v, label, bg, fg) in surfaces {
                    button {
                        key: "{label:?}",
                        class: "choice surface-choice",
                        style: if s.surface == v { "background: {bg}; color: {fg}; border: 1.5px solid var(--accent)" } else { "background: {bg}; color: {fg}" },
                        "aria-pressed": "{s.surface == v}",
                        onclick: move |_| app.update_settings(|s| s.surface = v),
                        {app.t(label)}
                    }
                }
            }
        }
        section {
            h3 { {app.t(T::DocumentType)} }
            div { class: "choices", style: "margin-bottom: 18px",
                for (v, label, family) in fonts {
                    button {
                        key: "{label:?}",
                        class: if s.font == v { "choice on" } else { "choice" },
                        style: "font-family: {family}",
                        "aria-pressed": "{s.font == v}",
                        onclick: move |_| app.update_settings(|s| s.font = v),
                        {app.t(label)}
                    }
                }
            }
            label { class: "slider",
                span { {app.t(T::FontSize)} }
                input {
                    r#type: "range",
                    min: "{FONT_SIZE_RANGE.0}",
                    max: "{FONT_SIZE_RANGE.1}",
                    step: "1",
                    value: "{s.font_size}",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<u8>() {
                            app.update_settings(|s| s.font_size = v);
                        }
                    },
                }
                output { "{s.font_size} px" }
            }
            label { class: "slider",
                span { {app.t(T::LineHeight)} }
                input {
                    r#type: "range",
                    min: "{LINE_HEIGHT_RANGE.0}",
                    max: "{LINE_HEIGHT_RANGE.1}",
                    step: "0.05",
                    value: "{s.line_height}",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<f32>() {
                            app.update_settings(|s| s.line_height = (v * 100.0).round() / 100.0);
                        }
                    },
                }
                output { {format_decimal(s.line_height, app.lang())} }
            }
            label { class: "slider",
                span { {app.t(T::ColumnWidth)} }
                input {
                    r#type: "range",
                    min: "{WIDTH_RANGE.0}",
                    max: "{WIDTH_RANGE.1}",
                    step: "5",
                    value: "{s.width}",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<u16>() {
                            app.update_settings(|s| s.width = v);
                        }
                    },
                }
                output { "{s.width} ch" }
            }
        }
    }
}

fn format_decimal(v: f32, lang: mdr_core::Lang) -> String {
    let s = format!("{v:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string();
    if lang == mdr_core::Lang::Es {
        s.replace('.', ",")
    } else {
        s
    }
}

#[component]
fn Behavior() -> Element {
    let app = use_context::<AppState>();
    let s = app.settings.read().clone();
    type Get = fn(&Settings) -> bool;
    type Set = fn(&mut Settings, bool);
    let toggles: [(T, T, Get, Set); 9] = [
        (
            T::RestoreSession,
            T::RestoreSessionHelp,
            |s| s.restore_session,
            |s, v| s.restore_session = v,
        ),
        (
            T::LiveReload,
            T::LiveReloadHelp,
            |s| s.live_reload,
            |s, v| s.live_reload = v,
        ),
        (
            T::BlockRemote,
            T::BlockRemoteHelp,
            |s| s.block_remote_images,
            |s, v| s.block_remote_images = v,
        ),
        (
            T::RespectGitignore,
            T::RespectGitignoreHelp,
            |s| s.respect_gitignore,
            |s, v| s.respect_gitignore = v,
        ),
        (
            T::WrapCode,
            T::WrapCodeHelp,
            |s| s.wrap_code,
            |s, v| s.wrap_code = v,
        ),
        (
            T::TrackChanges,
            T::TrackChangesHelp,
            |s| s.track_changes,
            |s, v| s.track_changes = v,
        ),
        (
            T::EditTasks,
            T::EditTasksHelp,
            |s| s.edit_tasks,
            |s, v| s.edit_tasks = v,
        ),
        (
            T::EmbedsAsLinks,
            T::EmbedsAsLinksHelp,
            |s| s.embeds_as_links,
            |s, v| s.embeds_as_links = v,
        ),
        (
            T::SectionMinutesSetting,
            T::SectionMinutesHelp,
            |s| s.section_minutes,
            |s, v| s.section_minutes = v,
        ),
    ];
    let langs = [
        (LangChoice::Auto, app.t(T::LanguageAuto)),
        (LangChoice::Es, "Español"),
        (LangChoice::En, "English"),
    ];
    rsx! {
        section { style: "display: flex; flex-direction: column",
            h3 { {app.t(T::FilesAndSession)} }
            for (label, help, get, set) in toggles {
                {
                    let on = get(&s);
                    rsx! {
                        div { key: "{label:?}", class: "toggle-row",
                            span { class: "txt",
                                b { {app.t(label)} }
                                small { {app.t(help)} }
                            }
                            button {
                                class: if on { "switch on" } else { "switch" },
                                role: "switch",
                                "aria-checked": "{on}",
                                "aria-label": app.t(label),
                                onclick: move |_| app.update_settings(|s| set(s, !on)),
                                i {}
                            }
                        }
                    }
                }
            }
        }
        section {
            h3 { {app.t(T::Language)} }
            div { class: "choices",
                for (v, label) in langs {
                    button {
                        key: "{label}",
                        class: if s.language == v { "choice on" } else { "choice" },
                        "aria-pressed": "{s.language == v}",
                        onclick: move |_| app.update_settings(|s| s.language = v),
                        "{label}"
                    }
                }
            }
        }
    }
}

#[component]
fn Shortcuts() -> Element {
    let app = use_context::<AppState>();
    let rows = [
        (T::KeyPalette, Cmd::Palette),
        (T::KeyOpenFile, Cmd::OpenFile),
        (T::KeyOpenFolder, Cmd::OpenFolder),
        (T::KeyFind, Cmd::Find),
        (T::KeySearchFolder, Cmd::SearchFolder),
        (T::KeyCloseTab, Cmd::CloseTab),
        (T::KeyNextTab, Cmd::NextTab),
        (T::KeyPrevTab, Cmd::PrevTab),
        (T::KeySidebar, Cmd::ToggleSidebar),
        (T::KeyFocus, Cmd::FocusMode),
        (T::KeyReload, Cmd::Reload),
        (T::KeyPrint, Cmd::Print),
        (T::KeyExport, Cmd::ExportHtml),
        (T::KeySettings, Cmd::Settings),
        (T::CmdNewNote, Cmd::NewNote),
        (T::CmdThemeDark, Cmd::ToggleTheme),
    ];
    let zoom = format!(
        "{} / {}",
        commands::key_label(Cmd::ZoomIn).unwrap_or_default(),
        commands::key_label(Cmd::ZoomOut).unwrap_or_default()
    );
    rsx! {
        section {
            h3 { {app.t(T::Shortcuts)} }
            for (label, cmd) in rows {
                div { key: "{label:?}", class: "keys-row",
                    span { {if cmd == Cmd::ToggleTheme { app.t(T::ToggleTheme) } else { app.t(label) }} }
                    kbd { {commands::key_label(cmd).unwrap_or_default()} }
                }
            }
            div { class: "keys-row",
                span { {app.t(T::KeyZoom)} }
                kbd { "{zoom}" }
            }
        }
    }
}

/// The author's links: (text, address).
const AUTHOR_LINKS: [(&str, &str); 4] = [
    ("abelgalloruiz.me", "https://abelgalloruiz.me/"),
    ("GitHub", "https://github.com/abelrgr"),
    ("LinkedIn", "https://www.linkedin.com/in/abel-gallo-ruiz/"),
    ("abelgalloruiz@gmail.com", "mailto:abelgalloruiz@gmail.com"),
];
const REPOSITORY: &str = "https://github.com/abelrgr/markdown-reader";

#[component]
fn About() -> Element {
    let app = use_context::<AppState>();
    let version = fill(app.t(T::AboutVersion), &[("v", &env!("CARGO_PKG_VERSION"))]);
    rsx! {
        section { class: "about",
            img { class: "about-icon", src: "/app/icon.png", alt: "" }
            h3 { class: "title", "Markdown Reader" }
            p { class: "dim", "{version}" }
            p { {app.t(T::AboutLine)} }
            p { class: "dim", {app.t(T::AboutLicense)} }
            div { class: "about-links",
                ExternalLink { text: app.t(T::Repository), url: REPOSITORY }
            }
            hr {}
            p { class: "dim", {app.t(T::CreatedBy)} }
            p { class: "author", "Abel Gallo Ruiz" }
            div { class: "about-links",
                for (text, url) in AUTHOR_LINKS {
                    ExternalLink { key: "{url}", text, url }
                }
            }
        }
    }
}

/// A link opened by the system (browser or mail client), not inside the app.
#[component]
fn ExternalLink(text: &'static str, url: &'static str) -> Element {
    rsx! {
        a {
            href: "{url}",
            title: "{url}",
            onclick: move |e| {
                e.prevent_default();
                let _ = opener::open(url);
            },
            "{text}"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format_decimal;
    use mdr_core::Lang;

    #[test]
    fn formats_decimals_per_language() {
        assert_eq!(format_decimal(1.7, Lang::Es), "1,7");
        assert_eq!(format_decimal(1.75, Lang::En), "1.75");
        assert_eq!(format_decimal(2.0, Lang::En), "2");
    }
}
