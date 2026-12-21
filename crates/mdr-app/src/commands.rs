//! Everything the user can trigger from a shortcut, the palette or a button.

use crate::bridge::BridgeCmd;
use crate::state::{AppState, Overlay, PaletteMode, Section};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::settings::{Panel, Theme, ZOOM_RANGE};
use mdr_core::{T, i18n::fill};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Palette,
    PaletteCommands,
    OpenFile,
    OpenFolder,
    CloseFolder,
    Find,
    FindNext,
    FindPrev,
    SearchFolder,
    CloseTab,
    NextTab,
    PrevTab,
    ToggleSidebar,
    FocusMode,
    Print,
    ExportHtml,
    Settings,
    Shortcuts,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Reload,
    ToggleTheme,
    ThemeLight,
    ThemeDark,
    ThemeSystem,
    CopyPath,
    Reveal,
    NewNote,
    ToggleNotes,
    ExportNotes,
    ReadAloud,
    Present,
    History,
    Graph,
    HighlightSelection,
    Review,
    Epub,
    Tasks,
    SearchNotes,
    Quit,
}

/// Shortcuts, as `assets/bridge.js` reports them ("mod" is Ctrl, or Cmd on macOS).
const SHORTCUTS: &[(&str, Cmd)] = &[
    ("mod+k", Cmd::Palette),
    ("mod+shift+p", Cmd::PaletteCommands),
    ("mod+o", Cmd::OpenFile),
    ("mod+shift+o", Cmd::OpenFolder),
    ("mod+f", Cmd::Find),
    ("f3", Cmd::FindNext),
    ("mod+g", Cmd::FindNext),
    ("shift+f3", Cmd::FindPrev),
    ("mod+shift+g", Cmd::FindPrev),
    ("mod+shift+f", Cmd::SearchFolder),
    ("mod+w", Cmd::CloseTab),
    ("mod+tab", Cmd::NextTab),
    ("mod+pagedown", Cmd::NextTab),
    ("mod+shift+tab", Cmd::PrevTab),
    ("mod+pageup", Cmd::PrevTab),
    ("mod+b", Cmd::ToggleSidebar),
    ("f11", Cmd::FocusMode),
    ("mod+p", Cmd::Print),
    ("mod+e", Cmd::ExportHtml),
    ("mod+,", Cmd::Settings),
    ("f1", Cmd::Shortcuts),
    ("mod+=", Cmd::ZoomIn),
    ("mod++", Cmd::ZoomIn),
    ("mod+-", Cmd::ZoomOut),
    ("mod+0", Cmd::ZoomReset),
    ("mod+r", Cmd::Reload),
    ("f5", Cmd::Reload),
    ("mod+shift+l", Cmd::ToggleTheme),
    ("mod+shift+n", Cmd::NewNote),
    ("mod+shift+s", Cmd::ReadAloud),
    ("mod+shift+enter", Cmd::Present),
    ("mod+shift+h", Cmd::History),
    ("mod+shift+m", Cmd::Graph),
    ("mod+shift+u", Cmd::HighlightSelection),
    ("mod+shift+r", Cmd::Review),
    ("mod+shift+t", Cmd::Tasks),
    ("mod+q", Cmd::Quit),
];

pub fn for_shortcut(combo: &str) -> Option<Cmd> {
    SHORTCUTS
        .iter()
        .find(|(c, _)| *c == combo)
        .map(|(_, cmd)| *cmd)
}

/// The shortcut shown next to a command.
pub fn key_label(cmd: Cmd) -> Option<String> {
    let combo = SHORTCUTS.iter().find(|(_, c)| *c == cmd)?.0;
    let mod_key = if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl"
    };
    Some(
        combo
            .split('+')
            .filter(|p| !p.is_empty())
            .map(|p| match p {
                "mod" => mod_key.to_string(),
                "shift" => "⇧".to_string(),
                "pagedown" => "PgDn".to_string(),
                "pageup" => "PgUp".to_string(),
                "tab" => "Tab".to_string(),
                "=" => "+".to_string(),
                other => other.to_uppercase(),
            })
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// Commands listed in the palette: group, command, label, detail.
pub fn palette_commands(app: &AppState) -> Vec<(T, Cmd, T, Option<T>)> {
    let mut v = vec![
        (T::GroupView, Cmd::ThemeLight, T::CmdThemeLight, None),
        (T::GroupView, Cmd::ThemeDark, T::CmdThemeDark, None),
        (T::GroupView, Cmd::ThemeSystem, T::CmdThemeSystem, None),
        (T::GroupView, Cmd::ToggleSidebar, T::CmdToggleSidebar, None),
        (T::GroupView, Cmd::FocusMode, T::FocusMode, None),
        (T::GroupView, Cmd::ZoomIn, T::CmdZoomIn, None),
        (T::GroupView, Cmd::ZoomOut, T::CmdZoomOut, None),
        (T::GroupView, Cmd::ZoomReset, T::CmdZoomReset, None),
        (T::GroupFile, Cmd::OpenFile, T::OpenFile, None),
        (T::GroupFile, Cmd::OpenFolder, T::OpenFolder, None),
    ];
    if app.folder.peek().is_some() {
        v.push((T::GroupFile, Cmd::SearchFolder, T::SearchInFolder, None));
        v.push((T::GroupFile, Cmd::CloseFolder, T::CloseFolder, None));
        v.push((T::GroupFile, Cmd::Graph, T::CmdGraph, None));
        v.push((T::GroupFile, Cmd::Tasks, T::CmdTasks, None));
    }
    {
        v.push((T::GroupFile, Cmd::Review, T::CmdReview, None));
        v.push((T::GroupFile, Cmd::Epub, T::CmdEpub, None));
    }
    if app.active.peek().is_some() {
        v.extend([
            (T::GroupDocument, Cmd::NewNote, T::CmdNewNote, None),
            (T::GroupDocument, Cmd::ToggleNotes, T::CmdToggleNotes, None),
            (T::GroupDocument, Cmd::ExportNotes, T::CmdExportNotes, None),
            (T::GroupDocument, Cmd::ReadAloud, T::CmdReadAloud, None),
            (T::GroupDocument, Cmd::Present, T::CmdPresent, None),
            (T::GroupDocument, Cmd::History, T::CmdHistory, None),
            (T::GroupDocument, Cmd::Find, T::FindInDocument, None),
            (T::GroupDocument, Cmd::ExportHtml, T::CmdExportHtml, None),
            (T::GroupDocument, Cmd::Print, T::CmdPrint, None),
            (T::GroupDocument, Cmd::Reload, T::CmdReload, None),
            (T::GroupDocument, Cmd::CopyPath, T::CmdCopyPath, None),
            (T::GroupDocument, Cmd::Reveal, T::CmdRevealFile, None),
            (T::GroupDocument, Cmd::CloseTab, T::CloseTab, None),
        ]);
    }
    v.extend([
        (T::GroupView, Cmd::SearchNotes, T::CmdSearchNotes, None),
        (T::GroupView, Cmd::Settings, T::Settings, None),
        (T::GroupView, Cmd::Shortcuts, T::CmdShortcuts, None),
        (T::GroupView, Cmd::Quit, T::CmdQuit, None),
    ]);
    v
}

pub fn run(mut app: AppState, cmd: Cmd) {
    let has_doc = app.active.peek().is_some();
    match cmd {
        Cmd::Palette => toggle_overlay(app, Overlay::Palette(PaletteMode::Files)),
        Cmd::PaletteCommands => toggle_overlay(app, Overlay::Palette(PaletteMode::Commands)),
        Cmd::Settings => toggle_overlay(app, Overlay::Settings(Section::Appearance)),
        Cmd::Shortcuts => toggle_overlay(app, Overlay::Settings(Section::Shortcuts)),
        Cmd::OpenFile => open_file_dialog(app),
        Cmd::OpenFolder => open_folder_dialog(app),
        Cmd::CloseFolder => app.close_folder(),
        Cmd::Find if has_doc => {
            app.overlay.set(Overlay::None);
            let mut f = app.find.write();
            f.open = true;
        }
        Cmd::FindNext | Cmd::FindPrev if has_doc => {
            let q = app.find.peek().query.clone();
            if !app.find.peek().open || q.is_empty() {
                app.find.write().open = true;
            } else {
                app.send(BridgeCmd::Find {
                    query: q,
                    step: if cmd == Cmd::FindNext { 1 } else { -1 },
                });
            }
        }
        Cmd::SearchFolder => {
            if app.folder.peek().is_some() {
                app.overlay.set(Overlay::None);
                app.focus_mode.set(false);
                app.update_settings(|s| s.sidebar_visible = true);
                app.panel.set(Panel::Search);
            } else {
                open_folder_dialog(app);
            }
        }
        Cmd::CloseTab => {
            let active = *app.active.peek();
            if let Some(id) = active {
                app.close_tab(id);
            }
        }
        Cmd::NextTab => app.cycle_tab(1),
        Cmd::PrevTab => app.cycle_tab(-1),
        Cmd::ToggleSidebar => {
            app.focus_mode.set(false);
            app.update_settings(|s| s.sidebar_visible = !s.sidebar_visible);
        }
        Cmd::FocusMode if has_doc => {
            let on = !*app.focus_mode.peek();
            app.focus_mode.set(on);
        }
        Cmd::Print if has_doc => dioxus::desktop::window().print(),
        Cmd::ExportHtml if has_doc => app.send(BridgeCmd::GetHtml),
        Cmd::ZoomIn => app.update_settings(|s| s.zoom = ((s.zoom + 0.1) * 10.0).round() / 10.0),
        Cmd::ZoomOut => app
            .update_settings(|s| s.zoom = ((s.zoom - 0.1).max(ZOOM_RANGE.0) * 10.0).round() / 10.0),
        Cmd::ZoomReset => app.update_settings(|s| s.zoom = 1.0),
        Cmd::Reload => app.reload_active(),
        Cmd::ToggleTheme => {
            let dark = app.is_dark();
            app.update_settings(|s| s.theme = if dark { Theme::Light } else { Theme::Dark });
        }
        Cmd::ThemeLight => app.update_settings(|s| s.theme = Theme::Light),
        Cmd::ThemeDark => app.update_settings(|s| s.theme = Theme::Dark),
        Cmd::ThemeSystem => app.update_settings(|s| s.theme = Theme::System),
        Cmd::CopyPath => {
            if let Some(tab) = app.active_tab()
                && let Ok(mut cb) = arboard::Clipboard::new()
            {
                let _ = cb.set_text(tab.path.to_string_lossy().into_owned());
                app.toast(app.t(T::PathCopied).to_string(), false);
            }
        }
        Cmd::Reveal => {
            if let Some(tab) = app.active_tab() {
                let _ = opener::reveal(&tab.path);
            }
        }
        Cmd::NewNote if has_doc => app.new_note_here(),
        Cmd::ToggleNotes if has_doc => app.toggle_notes(),
        Cmd::ReadAloud if has_doc => app.toggle_read_aloud(),
        Cmd::History if has_doc => app.toggle_history(),
        Cmd::Epub => app.overlay.set(Overlay::Epub),
        Cmd::Review => {
            let on = *app.main_view.peek() == crate::state::MainView::Review;
            app.show_main(if on {
                crate::state::MainView::Doc
            } else {
                crate::state::MainView::Review
            });
        }
        Cmd::HighlightSelection if has_doc => app.send(BridgeCmd::HighlightHere),
        Cmd::Tasks => {
            let on = *app.main_view.peek() == crate::state::MainView::Tasks;
            app.show_main(if on {
                crate::state::MainView::Doc
            } else {
                crate::state::MainView::Tasks
            });
        }
        Cmd::Graph => {
            let on = *app.main_view.peek() == crate::state::MainView::Graph;
            app.show_main(if on {
                crate::state::MainView::Doc
            } else {
                crate::state::MainView::Graph
            });
        }
        Cmd::Present if has_doc => {
            if app.present.peek().is_some() {
                app.stop_present();
            } else {
                app.focus_mode.set(false);
                app.start_present();
            }
        }
        Cmd::ExportNotes if has_doc => app.overlay.set(Overlay::ExportNotes),
        Cmd::SearchNotes => {
            app.overlay.set(Overlay::None);
            app.focus_mode.set(false);
            app.update_settings(|s| s.sidebar_visible = true);
            app.search_scope.set(crate::state::SearchScope::Notes);
            app.panel.set(Panel::Search);
        }
        Cmd::Quit => {
            app.save_session();
            app.save_notes_now();
            app.save_reads_now();
            dioxus::desktop::window().close();
        }
        _ => {}
    }
}

fn toggle_overlay(mut app: AppState, o: Overlay) {
    let cur = *app.overlay.peek();
    let same = match (cur, o) {
        (Overlay::Palette(_), Overlay::Palette(_)) => true,
        (a, b) => a == b,
    };
    app.overlay.set(if same { Overlay::None } else { o });
}

pub fn close_find(mut app: AppState) {
    app.find.set(Default::default());
    app.send(BridgeCmd::FindClear);
}

pub fn open_file_dialog(app: AppState) {
    let title = app.t(T::OpenFile).trim_end_matches('…').to_string();
    spawn_forever(async move {
        let files = rfd::AsyncFileDialog::new()
            .set_title(title)
            .add_filter("Markdown", mdr_core::document::MARKDOWN_EXTENSIONS)
            .pick_files()
            .await;
        if let Some(files) = files {
            app.open_paths(files.into_iter().map(|f| f.path().to_path_buf()).collect());
        }
    });
}

pub fn open_folder_dialog(app: AppState) {
    let title = app.t(T::OpenFolder).trim_end_matches('…').to_string();
    spawn_forever(async move {
        if let Some(dir) = rfd::AsyncFileDialog::new()
            .set_title(title)
            .pick_folder()
            .await
        {
            app.open_folder(dir.path().to_path_buf());
        }
    });
}

/// Saves the article HTML the bridge sent as a standalone page.
pub fn export_html(app: AppState, body: String) {
    let Some(tab) = app.active_tab() else { return };
    let lang = app.lang();
    let title = tab
        .loaded
        .as_ref()
        .and_then(|l| l.rendered.title.clone())
        .unwrap_or_else(|| tab.name());
    let stem = tab
        .path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "document".into());
    let dir = tab.path.parent().map(|p| p.to_path_buf());
    spawn_forever(async move {
        let mut dialog = rfd::AsyncFileDialog::new()
            .set_file_name(format!("{stem}.html"))
            .add_filter("HTML", &["html", "htm"]);
        if let Some(d) = dir {
            dialog = dialog.set_directory(d);
        }
        let Some(target) = dialog.save_file().await else {
            return;
        };
        let html = mdr_core::export::standalone_html(&title, &body, crate::assets::CSS, lang);
        let path = target.path().to_path_buf();
        match std::fs::write(&path, html) {
            Ok(()) => {
                let name = mdr_core::document::file_name(&path);
                app.toast(fill(T::Exported.get(lang), &[("name", &name)]), false);
            }
            Err(e) => app.toast(fill(T::ErrSave.get(lang), &[("detail", &e)]), true),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_resolve_and_have_labels() {
        assert_eq!(for_shortcut("mod+k"), Some(Cmd::Palette));
        assert_eq!(for_shortcut("mod+shift+o"), Some(Cmd::OpenFolder));
        assert_eq!(for_shortcut("mod+x"), None);
        let label = key_label(Cmd::OpenFolder).unwrap();
        assert!(label.ends_with("⇧ O"), "{label}");
        assert_eq!(
            key_label(Cmd::ZoomIn).unwrap().split(' ').next_back(),
            Some("+")
        );
    }

    #[test]
    fn every_shortcut_in_the_bridge_is_mapped() {
        let js = crate::assets::BRIDGE_JS;
        for (combo, _) in SHORTCUTS {
            assert!(
                js.contains(&format!("'{combo}'")),
                "bridge does not forward {combo}"
            );
        }
    }
}
