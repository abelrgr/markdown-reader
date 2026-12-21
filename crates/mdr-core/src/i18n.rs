//! User interface text in English and Spanish.
//!
//! Every string the app shows is a variant of [`T`]; [`T::get`] returns it in a
//! language. Strings with placeholders use `{n}`, `{name}`, etc., filled with
//! [`fill`].

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Es,
}

impl Lang {
    /// The language of the operating system, English when it is not Spanish.
    pub fn detect() -> Lang {
        sys_locale::get_locale()
            .map(|l| Self::from_tag(&l))
            .unwrap_or_default()
    }

    pub fn from_tag(tag: &str) -> Lang {
        if tag.to_ascii_lowercase().starts_with("es") {
            Lang::Es
        } else {
            Lang::En
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
        }
    }
}

macro_rules! strings {
    ($($key:ident => $en:literal, $es:literal;)*) => {
        /// A user interface string.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum T { $($key),* }

        impl T {
            pub const ALL: &'static [T] = &[$(T::$key),*];

            pub fn get(self, lang: Lang) -> &'static str {
                match (self, lang) {
                    $((T::$key, Lang::En) => $en, (T::$key, Lang::Es) => $es,)*
                }
            }
        }
    };
}

strings! {
    AppName => "Markdown Reader", "Markdown Reader";
    // Welcome
    WelcomeTitle => "Read Markdown\nwithout distractions.", "Lee Markdown\nsin distracciones.";
    WelcomeLead => "Open a file or a whole folder. Changes on disk show up instantly.", "Abre un archivo o una carpeta entera. Los cambios en disco aparecen al instante.";
    OpenFile => "Open file…", "Abrir archivo…";
    OpenFolder => "Open folder…", "Abrir carpeta…";
    DropHint => "Drop .md files or a folder here", "Arrastra aquí archivos .md o una carpeta";
    DropNow => "Drop to open", "Suelta para abrir";
    PinnedAndRecent => "Pinned and recent", "Fijados y recientes";
    Clear => "Clear", "Limpiar";
    NoRecents => "Files you open will appear here.", "Los archivos que abras aparecerán aquí.";
    Pinned => "Pinned", "Fijado";
    Today => "Today", "Hoy";
    Yesterday => "Yesterday", "Ayer";
    DaysAgo => "{n} days ago", "hace {n} días";
    Pin => "Pin", "Fijar";
    Unpin => "Unpin", "Desfijar";
    Remove => "Remove", "Quitar";
    // Header
    SearchOrRun => "Search or run…", "Buscar o ejecutar…";
    ToggleTheme => "Toggle theme", "Cambiar tema";
    Settings => "Settings", "Ajustes";
    CloseTab => "Close tab", "Cerrar pestaña";
    NewTab => "Open file", "Abrir archivo";
    // Sidebar
    Panels => "Panels", "Paneles";
    Contents => "Contents", "Índice";
    Files => "Files", "Archivos";
    Search => "Search", "Buscar";
    InThisDocument => "In this document", "En este documento";
    NoHeadings => "This document has no headings.", "Este documento no tiene encabezados.";
    NoFolder => "No folder open", "Ninguna carpeta abierta";
    NoFolderHint => "Open a folder to browse and search its Markdown files.", "Abre una carpeta para explorar y buscar sus archivos Markdown.";
    ReloadFolder => "Reload folder", "Recargar carpeta";
    CloseFolder => "Close folder", "Cerrar carpeta";
    FolderTruncated => "The folder has more files than can be shown.", "La carpeta tiene más archivos de los que se pueden mostrar.";
    Recent => "Recent", "Recientes";
    SearchInFolder => "Search in folder", "Buscar en la carpeta";
    MatchCase => "Match case", "Distinguir mayúsculas";
    SearchMatches => "{n} matches in {files} files", "{n} coincidencias en {files} archivos";
    SearchNoMatches => "No matches", "Sin coincidencias";
    SearchTruncated => "Results were limited.", "Se limitaron los resultados.";
    Searching => "Searching…", "Buscando…";
    // Viewer
    FindInDocument => "Find in document", "Buscar en el documento";
    Export => "Export", "Exportar";
    FocusMode => "Focus mode", "Modo enfoque";
    ExitFocusMode => "Exit focus mode", "Salir del modo enfoque";
    Copy => "Copy", "Copiar";
    Copied => "Copied", "Copiado";
    MermaidDiagram => "Mermaid diagram", "Diagrama Mermaid";
    ViewSource => "view source", "ver código";
    DiagramError => "The diagram could not be rendered", "No se pudo dibujar el diagrama";
    ImageBlocked => "Remote image blocked", "Imagen remota bloqueada";
    AlertNote => "Note", "Nota";
    AlertTip => "Tip", "Consejo";
    AlertImportant => "Important", "Importante";
    AlertWarning => "Warning", "Advertencia";
    AlertCaution => "Caution", "Precaución";
    // Status bar
    ReloadedAgo => "Reloaded {t} ago", "Recargado hace {t}";
    Watching => "Watching for changes", "Vigilando cambios";
    FileDeleted => "File deleted on disk", "Archivo borrado en disco";
    Words => "{n} words", "{n} palabras";
    MinRead => "{n} min read", "{n} min de lectura";
    // Find bar
    FindPlaceholder => "Find in document", "Buscar en el documento";
    FindPrev => "Previous match", "Coincidencia anterior";
    FindNext => "Next match", "Coincidencia siguiente";
    FindClose => "Close find", "Cerrar búsqueda";
    FindNone => "No results", "Sin resultados";
    // Palette
    Palette => "Command palette", "Paleta de comandos";
    PaletteFiles => "Files", "Archivos";
    PaletteCommands => "Commands", "Comandos";
    InFolder => "In the folder", "En la carpeta";
    OpenTabs => "Open tabs", "Pestañas abiertas";
    Navigate => "navigate", "navegar";
    Open => "open", "abrir";
    CloseLower => "close", "cerrar";
    NothingFound => "Nothing found", "No se encontró nada";
    GroupView => "View", "Vista";
    GroupDocument => "Document", "Documento";
    GroupFile => "File", "Archivo";
    CmdThemeLight => "Theme: light", "Tema: claro";
    CmdThemeDark => "Theme: dark", "Tema: oscuro";
    CmdThemeSystem => "Theme: system", "Tema: sistema";
    CmdToggleSidebar => "Toggle sidebar", "Mostrar u ocultar barra lateral";
    CmdZoomIn => "Zoom in", "Aumentar tamaño";
    CmdZoomOut => "Zoom out", "Reducir tamaño";
    CmdZoomReset => "Actual size", "Tamaño real";
    CmdExportHtml => "Export as HTML…", "Exportar como HTML…";
    CmdPrint => "Print or save as PDF…", "Imprimir o guardar PDF…";
    CmdReload => "Reload document", "Recargar documento";
    CmdCopyPath => "Copy file path", "Copiar ruta del archivo";
    CmdRevealFile => "Show in file manager", "Mostrar en el gestor de archivos";
    CmdShortcuts => "Keyboard shortcuts", "Atajos de teclado";
    CmdQuit => "Quit", "Salir";
    // Settings
    SettingsTitle => "Settings", "Ajustes";
    Appearance => "Appearance", "Apariencia";
    Behavior => "Behavior", "Comportamiento";
    Shortcuts => "Shortcuts", "Atajos";
    About => "About", "Acerca de";
    Theme => "Theme", "Tema";
    ThemeLight => "Light", "Claro";
    ThemeDark => "Dark", "Oscuro";
    ThemeSystem => "System", "Sistema";
    ReadingSurface => "Reading surface", "Superficie de lectura";
    SurfacePaper => "Paper", "Papel";
    SurfaceSepia => "Sepia", "Sepia";
    SurfaceContrast => "High contrast", "Alto contraste";
    DocumentType => "Document typography", "Tipografía del documento";
    FontSerif => "Serif", "Serif";
    FontSans => "Sans", "Sans";
    FontMono => "Mono", "Mono";
    FontSize => "Font size", "Tamaño de letra";
    LineHeight => "Line height", "Interlineado";
    ColumnWidth => "Column width", "Ancho de columna";
    FilesAndSession => "Files and session", "Archivos y sesión";
    RestoreSession => "Restore session on startup", "Restaurar sesión al abrir";
    RestoreSessionHelp => "Reopens tabs, folder and reading position", "Reabre pestañas, carpeta y posición de lectura";
    LiveReload => "Reload when the file changes", "Recargar al cambiar en disco";
    LiveReloadHelp => "Keeps your reading position", "Conserva la posición de lectura al recargar";
    BlockRemote => "Block remote images", "Bloquear imágenes remotas";
    BlockRemoteHelp => "Only local and embedded images are loaded", "Solo se cargan imágenes locales y embebidas";
    RespectGitignore => "Respect .gitignore", "Respetar .gitignore";
    RespectGitignoreHelp => "Hides ignored files in the folder tree", "Oculta archivos ignorados en el árbol de la carpeta";
    WrapCode => "Wrap long code lines", "Ajustar líneas de código largas";
    WrapCodeHelp => "When off, code blocks scroll horizontally", "Si se desactiva, los bloques se desplazan en horizontal";
    Language => "Language", "Idioma";
    LanguageAuto => "Automatic", "Automático";
    Reset => "Reset", "Restablecer";
    Done => "Done", "Listo";
    AboutVersion => "Version {v}", "Versión {v}";
    AboutLine => "A fast, private Markdown reader for files and folders, with diagrams, math and sticky notes.", "Un lector de Markdown rápido y privado para archivos y carpetas, con diagramas, fórmulas y notas adhesivas.";
    AboutLicense => "Free software, under the MIT license. Written in Rust, no telemetry.", "Software libre, bajo la licencia MIT. Escrito en Rust, sin telemetría.";
    Repository => "Source code", "Código fuente";
    CreatedBy => "Created by", "Creado por";
    // Notes
    Notes => "Notes", "Notas";
    NewNote => "New note", "Nueva nota";
    NotesCount => "{n} notes", "{n} notas";
    NotesOne => "1 note", "1 nota";
    CmdNewNote => "Add a note here", "Añadir una nota aquí";
    CmdToggleNotes => "Show or hide notes", "Mostrar u ocultar notas";
    AddNote => "Add note", "Añadir nota";
    AddNoteToBlock => "Add a note to this block", "Añadir una nota a este bloque";
    NotePlaceholder => "Write a note…", "Escribe una nota…";
    NoteDelete => "Delete note", "Eliminar nota";
    NoteDeleteConfirm => "Delete?", "¿Eliminar?";
    NoteGoTo => "Go to its place in the document", "Ir a su sitio en el documento";
    NoteColor => "Note colour", "Color de la nota";
    ColorYellow => "Yellow", "Amarillo";
    ColorPink => "Pink", "Rosa";
    ColorGreen => "Green", "Verde";
    ColorBlue => "Blue", "Azul";
    KindHeading => "Heading", "Título";
    KindParagraph => "Paragraph", "Párrafo";
    KindItem => "List item", "Elemento de lista";
    KindCode => "Code", "Código";
    KindMath => "Formula", "Fórmula";
    KindDiagram => "Diagram", "Diagrama";
    KindTable => "Table", "Tabla";
    KindImage => "Image", "Imagen";
    KindText => "Text", "Texto";
    NoteMovedTag => "Moved", "Recolocada";
    NoteChanged => "This block changed.", "Este bloque cambió.";
    NoteBefore => "Before:", "Antes:";
    NoteStillValid => "Still valid", "Sigue valiendo";
    NoteMove => "Move…", "Mover…";
    NotesLost => "Not placed · {n}", "Sin ubicar · {n}";
    NoteLostDetail => "Its block is no longer in the document.", "Su bloque ya no está en el documento.";
    NotePlaceElsewhere => "Place elsewhere", "Anclar en otro sitio";
    NotePickHint => "Click the block this note belongs to · Esc to cancel", "Haz clic en el bloque de esta nota · Esc para cancelar";
    NotesChangedTitle => "This file changed since your notes", "El archivo cambió desde tus notas";
    NotesInPlace => "{n} still in place", "{n} siguen en su sitio";
    NotesMovedN => "{n} moved with their text", "{n} se recolocaron solas";
    NotesChangedN => "{n} on a block that changed", "{n} en un bloque que cambió";
    NotesLostN => "{n} not placed", "{n} sin ubicar";
    NotesKept => "Notes are never lost: check the marked ones.", "Las notas no se pierden: revisa las marcadas.";
    NotesReview => "Review", "Revisar";
    NotesDismiss => "Got it", "Entendido";
    Cancel => "Cancel", "Cancelar";
    NotesSaveFailed => "Could not save the notes: {error}", "No se pudieron guardar las notas: {error}";
    // Shortcut names
    KeyPalette => "Files and commands", "Archivos y comandos";
    KeyOpenFile => "Open file", "Abrir archivo";
    KeyOpenFolder => "Open folder", "Abrir carpeta";
    KeyFind => "Find in document", "Buscar en el documento";
    KeySearchFolder => "Search in folder", "Buscar en la carpeta";
    KeyCloseTab => "Close tab", "Cerrar pestaña";
    KeyNextTab => "Next tab", "Pestaña siguiente";
    KeyPrevTab => "Previous tab", "Pestaña anterior";
    KeySidebar => "Toggle sidebar", "Mostrar barra lateral";
    KeyFocus => "Focus mode", "Modo enfoque";
    KeyPrint => "Print or PDF", "Imprimir o PDF";
    KeyExport => "Export HTML", "Exportar HTML";
    KeySettings => "Settings", "Ajustes";
    KeyZoom => "Zoom in / out", "Aumentar / reducir";
    KeyReload => "Reload document", "Recargar documento";
    // Errors and toasts
    ErrNotFound => "File not found: {name}", "No se encontró el archivo: {name}";
    ErrTooLarge => "{name} is too large (maximum {max} MB)", "{name} es demasiado grande (máximo {max} MB)";
    ErrNotMarkdown => "{name} is not a Markdown file", "{name} no es un archivo Markdown";
    ErrIo => "Could not read {name}: {detail}", "No se pudo leer {name}: {detail}";
    ErrSave => "Could not save: {detail}", "No se pudo guardar: {detail}";
    Exported => "Exported to {name}", "Exportado a {name}";
    PathCopied => "Path copied", "Ruta copiada";
    Seconds => "{n} s", "{n} s";
    Minutes => "{n} min", "{n} min";
}

/// Replaces `{key}` placeholders in `text`.
pub fn fill(text: &str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut out = text.to_string();
    for (k, v) in args {
        out = out.replace(&format!("{{{k}}}"), &v.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_string_has_both_languages() {
        for t in T::ALL {
            assert!(!t.get(Lang::En).is_empty(), "{t:?} en");
            assert!(!t.get(Lang::Es).is_empty(), "{t:?} es");
        }
    }

    #[test]
    fn placeholders_match_between_languages() {
        let re = regex::Regex::new(r"\{[a-z]+\}").unwrap();
        for t in T::ALL {
            let mut en: Vec<_> = re.find_iter(t.get(Lang::En)).map(|m| m.as_str()).collect();
            let mut es: Vec<_> = re.find_iter(t.get(Lang::Es)).map(|m| m.as_str()).collect();
            en.sort();
            es.sort();
            assert_eq!(en, es, "{t:?}");
        }
    }

    #[test]
    fn fill_replaces_named_placeholders() {
        let s = fill(T::SearchMatches.get(Lang::Es), &[("n", &7), ("files", &3)]);
        assert_eq!(s, "7 coincidencias en 3 archivos");
    }

    #[test]
    fn detects_spanish_locales() {
        assert_eq!(Lang::from_tag("es-MX"), Lang::Es);
        assert_eq!(Lang::from_tag("en_US.UTF-8"), Lang::En);
        assert_eq!(Lang::from_tag("fr"), Lang::En);
    }
}
