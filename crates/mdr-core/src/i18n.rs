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
    ChangeAdded => "New", "Nuevo";
    ChangeChanged => "Changed", "Cambiado";
    ChangeRemovedN => "{n} block(s) removed", "{n} bloque(s) eliminado(s)";
    ChangeBefore => "Before", "Antes";
    Show => "Show", "Mostrar";
    Hide => "Hide", "Ocultar";
    ChangesSince => "{n} changes since your last read", "{n} cambios desde tu última lectura";
    ChangesSinceOne => "1 change since your last read", "1 cambio desde tu última lectura";
    ChangesDetail => "{added} new, {changed} changed, {removed} removed.", "{added} nuevo(s), {changed} cambiado(s), {removed} eliminado(s).";
    ChangesMarksGo => "the marks go away when you mark it as read", "las marcas se quitan al marcarlo como leído";
    ComparingWith => "Comparing with {commit}", "Comparando con {commit}";
    NoDifferences => "No differences with the current file", "Sin diferencias con el archivo actual";
    ChangeOf => "Change {i} of {n}", "Cambio {i} de {n}";
    PrevChange => "Previous change", "Cambio anterior";
    NextChange => "Next change", "Cambio siguiente";
    OnlyChanges => "Only the changes", "Ver solo los cambios";
    StopComparing => "Stop comparing", "Dejar de comparar";
    MarkRead => "Mark as read", "Marcar como leído";
    PreviewHint => "Click to open · Ctrl+click opens a new tab", "Clic para abrir · Ctrl+clic abre otra pestaña";
    Links => "Links", "Enlaces";
    LinksNeedFolder => "Open the folder this document is in to see which notes link to it.", "Abre la carpeta de este documento para ver qué notas enlazan con él.";
    LinkedFrom => "Linked from {n}", "Enlazan aquí ({n})";
    LinksTo => "Links to {n}", "Enlaza a ({n})";
    NoBacklinks => "No other note links here yet.", "Ninguna otra nota enlaza aquí todavía.";
    NoOutgoing => "This note does not link to others.", "Esta nota no enlaza a otras.";
    SinceWhen => "Since your last read, {when}", "Desde tu última lectura, {when}";
    CountNew => "{n} new", "{n} nuevo(s)";
    CountChanged => "{n} changed", "{n} cambiado(s)";
    CountRemoved => "{n} removed", "{n} eliminado(s)";
    SectionMinutes => "Minutes to read this section", "Minutos de lectura de esta sección";
    SectionRead => "Read", "Leído";
    FilterAll => "All", "Todos";
    FilterUnread => "Unread", "Sin leer";
    FilterPartial => "In progress", "A medias";
    FilterRead => "Read", "Leídos";
    FilterChanged => "Changed", "Cambiados";
    FilterFiles => "Show files", "Mostrar archivos";
    ReadOfTotal => "{read} of {total} read · {partial} in progress", "{read} de {total} leídos · {partial} a medias";
    NoFilesHere => "No files in this group.", "No hay archivos en este grupo.";
    ChangedSinceRead => "Changed since you read it", "Cambió desde que lo leíste";
    ContinueReading => "Continue reading", "Seguir leyendo";
    ContinueLead => "Back to exactly where you left off", "Vuelve al punto exacto donde lo dejaste";
    LeftOffAt => "You left off at", "Te quedaste en";
    Continue => "Continue", "Continuar";
    SeeChanges => "See what changed", "Ver qué cambió";
    TaskSaved => "Task saved in the file", "Tarea guardada en el archivo";
    TaskFileChanged => "The file changed on disk; it was reloaded. Try again.", "El archivo cambió en disco; se ha recargado. Inténtalo de nuevo.";
    TaskEncoding => "Tasks cannot be ticked in UTF-16 files.", "No se pueden marcar tareas en archivos UTF-16.";
    Undo => "Undo", "Deshacer";
    TableFilter => "Filter rows…", "Filtrar filas…";
    TableRows => "{n} of {total} rows", "{n} de {total} filas";
    TableSort => "Sort by this column", "Ordenar por esta columna";
    NotesOn => "Notes on {title}", "Notas sobre {title}";
    NotesUnplaced => "Notes without a place", "Notas sin ubicar";
    NotesBeforeFirst => "Before the first heading", "Antes del primer título";
    CmdExportNotes => "Export notes…", "Exportar notas…";
    CmdSearchNotes => "Search in notes", "Buscar en las notas";
    ExportNotesOf => "Export notes of {name}", "Exportar notas de {name}";
    ExportNotesSub => "{n} notes, {lost} without a place · the original file is not changed", "{n} notas, {lost} sin ubicar · el archivo original no se modifica";
    ExportMarkdown => "Markdown summary", "Resumen en Markdown";
    ExportMarkdownHint => "A .md file with each note under its section.", "Un archivo .md con cada nota bajo su sección.";
    ExportPdf => "PDF with notes in the margin", "PDF con notas al margen";
    ExportPdfHint => "The whole document, each note beside its block. Choose “Save as PDF” when printing.", "El documento entero, con cada nota junto a su bloque. Elige «Guardar como PDF» al imprimir.";
    SavedAs => "Saved as", "Se guardará como";
    ExportAction => "Export…", "Exportar…";
    ScopeFiles => "In files", "En archivos";
    ScopeNotes => "In notes", "En notas";
    SearchNotesPlaceholder => "Search all notes", "Buscar en todas las notas";
    NotesHitsOne => "1 note", "1 nota";
    NotesHits => "{n} notes in {files} documents", "{n} notas en {files} documentos";
    NoNotesHits => "No note contains that.", "Ninguna nota contiene eso.";
    NoNotesYet => "Notes you add to documents can be searched here.", "Aquí puedes buscar en las notas que añadas a los documentos.";
    ReadingAids => "Reading aids", "Ayudas de lectura";
    AidRuler => "Reading ruler", "Regla de lectura";
    AidRulerHelp => "A band that follows the pointer and keeps your place in the line.", "Una franja que sigue al puntero y marca la línea que lees.";
    AidDim => "Dim the rest", "Atenuar el resto";
    AidDimHelp => "Fades the page above and below the line you read.", "Difumina la página por encima y por debajo de la línea que lees.";
    AidDyslexic => "Dyslexia-friendly font", "Fuente para dislexia";
    AidDyslexicHelp => "OpenDyslexic: heavier letter bottoms make letters harder to flip.", "OpenDyslexic: la base más gruesa de las letras evita confundirlas al girarlas.";
    AidSpacing => "More spacing", "Más espaciado";
    AidSpacingHelp => "Wider gaps between letters, words and lines.", "Más espacio entre letras, palabras y líneas.";
    RulerHeight => "Ruler height", "Altura de la regla";
    OneLine => "1 line", "1 línea";
    NLines => "{n} lines", "{n} líneas";
    TrackChanges => "Show changes since the last read", "Mostrar cambios desde la última lectura";
    TrackChangesHelp => "Marks what is new, changed or removed when a document changed since you marked it read.", "Marca lo nuevo, lo cambiado y lo eliminado cuando un documento cambió desde que lo marcaste como leído.";
    EditTasks => "Tick tasks from the reader", "Marcar tareas desde el lector";
    EditTasksHelp => "Ticking a task list item saves the tick in the file.", "Al marcar una tarea se guarda la marca en el archivo.";
    SectionMinutesSetting => "Reading time per section", "Tiempo de lectura por sección";
    SectionMinutesHelp => "Minutes beside each heading of the table of contents.", "Minutos junto a cada título del índice.";
    SectionsRead => "{read} of {total} sections read · {min} min left", "{read} de {total} secciones leídas · quedan {min} min";
    CmdReadAloud => "Read aloud", "Leer en voz alta";
    SpeechMissing => "Reading aloud needs speech-dispatcher (the spd-say command).", "Leer en voz alta necesita speech-dispatcher (el comando spd-say).";
    SpeechSentence => "Sentence {i} of {n}", "Frase {i} de {n}";
    SpeechPlay => "Play", "Reproducir";
    SpeechPause => "Pause", "Pausa";
    SpeechPrev => "Previous sentence", "Frase anterior";
    SpeechNext => "Next sentence", "Frase siguiente";
    SpeechStop => "Stop reading", "Dejar de leer";
    SpeechSpeed => "Speed", "Velocidad";
    SpeechVoice => "Voice", "Voz";
    SpeechDefaultVoice => "System voice", "Voz del sistema";
    SpeechOffline => "Offline, with the system's voices", "Sin conexión, con las voces del sistema";
    CmdPresent => "Present as slides", "Presentar como diapositivas";
    SlidePrev => "Previous slide", "Diapositiva anterior";
    SlideNext => "Next slide", "Diapositiva siguiente";
    SlideOverview => "All slides", "Todas las diapositivas";
    ExitPresent => "Exit presentation", "Salir de la presentación";
    CmdHistory => "File history (git)", "Historial del archivo (git)";
    History => "History", "Historial";
    HistoryOneVersion => "1 version", "1 versión";
    HistoryVersions => "{n} versions", "{n} versiones";
    HistoryBranch => "branch {branch}", "rama {branch}";
    HistoryUncommitted => "uncommitted changes", "cambios sin confirmar";
    HistoryClean => "no uncommitted changes", "sin cambios sin confirmar";
    HistoryHint => "Choose a version to compare it with the file as it is now. Read only: the repository is not changed.", "Elige una versión para compararla con la actual. Solo lectura: no se modifica el repositorio.";
    HistoryNone => "This file has no git history (it is not in a repository, or was never committed).", "Este archivo no tiene historial git (no está en un repositorio o nunca se confirmó).";
    HistoryLoading => "Reading the history…", "Leyendo el historial…";
    CopyVersionText => "Copy that version's text", "Copiar el texto de esa versión";
    EmbedMissing => "No note is called «{name}»", "No hay ninguna nota llamada «{name}»";
    EmbedLoop => "This note is already shown here; it is not repeated.", "Esta nota ya se muestra aquí; no se repite.";
    EmbedShowAll => "Show all", "Ver todo";
    EmbedFold => "Fold or unfold", "Plegar o desplegar";
    EmbedsAsLinks => "Show embedded notes as links", "Mostrar las inclusiones como enlaces";
    EmbedsAsLinksHelp => "![[Note]] shows a link instead of the note's content.", "![[Nota]] muestra un enlace en lugar del contenido de la nota.";
    CopyBlockLink => "Copy a link to this block", "Copiar un enlace a este bloque";
    LinkCopied => "Link copied", "Enlace copiado";
    LinkWiki => "Wiki link", "Enlace wiki";
    LinkMarkdown => "Markdown link", "Enlace Markdown";
    LinkPath => "Path for the terminal", "Ruta para la terminal";
    AnchorOwn => "Uses the ^id written in the file: it survives edits.", "Usa el ^id escrito en el archivo: sobrevive a los cambios.";
    AnchorPrint => "Uses the block's fingerprint. Write “^name” at the end of the paragraph for a link that survives edits.", "Usa la huella del bloque. Escribe «^nombre» al final del párrafo para un enlace que sobreviva a los cambios.";
    BlockChanged => "The block changed since the link was made; showing the most similar ({pct} % alike).", "El bloque cambió desde que se creó el enlace; se muestra el más parecido (coincide en un {pct} %).";
    BlockNotFound => "The linked block is no longer in the document.", "El bloque enlazado ya no está en el documento.";
    CmdGraph => "Graph of notes", "Grafo de notas";
    GraphTitle => "Graph · {folder}", "Grafo · {folder}";
    GraphNeedsFolder => "Open a folder to see how its notes link to each other.", "Abre una carpeta para ver cómo se enlazan sus notas.";
    GraphSearch => "Find a note", "Buscar una nota";
    GraphFit => "Fit", "Ajustar";
    GraphWhole => "Whole folder", "Carpeta entera";
    GraphAround => "Around this document", "Alrededor de este documento";
    GraphDepth => "Depth", "Profundidad";
    GraphMissing => "Notes that are missing", "Notas que faltan";
    GraphOrphans => "Notes without links", "Notas sin enlaces";
    GraphStatus => "{notes} notes · {links} links · {missing} missing", "{notes} notas · {links} enlaces · {missing} que faltan";
    GraphCounts => "Linked from {back} · links to {out}", "Enlazan aquí {back} · enlaza a {out}";
    GraphConnected => "Connected with", "Conectada con";
    GraphOpen => "Open", "Abrir";
    GraphZoomHint => "Scroll to zoom, drag to move", "Rueda para acercar, arrastra para mover";
    GraphCenter => "Center here", "Centrar aquí";
    ZoomInLabel => "Zoom in", "Acercar";
    ZoomOutLabel => "Zoom out", "Alejar";
    CloseView => "Back to the document", "Volver al documento";
    GraphShort => "Graph", "Grafo";
    TasksShort => "Tasks", "Tareas";
    CmdTasks => "Tasks of the folder", "Tareas de la carpeta";
    TasksNeedFolder => "Open a folder to see the task lists of all its notes.", "Abre una carpeta para ver las listas de tareas de todas sus notas.";
    TasksSearch => "Find a task", "Buscar una tarea";
    TasksSummary => "{pending} to do · {done} done · in {files} files", "{pending} pendientes · {done} hechas · en {files} archivos";
    ByFile => "By file", "Por archivo";
    ByDate => "By date", "Por fecha";
    ShowPending => "To do", "Pendientes";
    ShowDone => "Done", "Hechas";
    NoTasksHere => "No tasks here.", "No hay tareas aquí.";
    DueOverdue => "Overdue", "Vencidas";
    DueToday => "Today", "Hoy";
    DueWeek => "This week", "Esta semana";
    DueLater => "Later", "Más adelante";
    DueNone => "No date", "Sin fecha";
    Overdue => "Overdue", "Vencida";
    OpenInDocument => "Open in the document", "Abrir en el documento";
    TasksHint => "Ticking a task saves it in its file, as in the document. Dates: due:2026-12-24 or 📅 2026-12-24.", "Marcar una tarea la guarda en su archivo, igual que en el documento. Fechas: due:2026-12-24 o 📅 2026-12-24.";
    MonthsShort => "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec", "ene feb mar abr may jun jul ago sep oct nov dic";
    WeekdaysShort => "Mon Tue Wed Thu Fri Sat Sun", "lun mar mié jue vie sáb dom";
    DayMonth => "{m} {d}", "{d} {m}";
    Highlight => "Highlight", "Subrayar";
    Highlights => "Highlights", "Subrayados";
    Colour => "Colour", "Color";
    HighlightToNote => "Turn into a note", "Convertir en nota";
    CopyQuote => "Copy the quote", "Copiar la cita";
    RemoveHighlight => "Remove the highlight", "Quitar el subrayado";
    HighlightsOf => "Highlights of {title}", "Subrayados de {title}";
    ExportSummary => "Export as a summary", "Exportar como resumen";
    NoHighlights => "Select text and pick a colour to highlight it.", "Selecciona texto y elige un color para subrayarlo.";
    HighlightsUnplaced => "Highlights whose text is gone", "Subrayados cuyo texto ya no está";
    CmdReview => "Review cards", "Tarjetas de repaso";
    ReviewShort => "Review", "Repaso";
    ReviewLoading => "Looking for cards…", "Buscando tarjetas…";
    ReviewToday => "For today: {n}", "Para hoy: {n}";
    ReviewNextDays => "Cards due in the next 7 days", "Tarjetas para los próximos 7 días";
    ReviewDeck => "Deck", "Mazo";
    DueShort => "Due", "Hoy";
    NewShort => "New", "Nuevas";
    TotalShort => "Total", "Total";
    ReviewNone => "No cards yet. Write lines like “Question :: Answer”, or add #card to a heading.", "Aún no hay tarjetas. Escribe líneas como «Pregunta :: Respuesta» o añade #tarjeta a un título.";
    ReviewAll => "Review all", "Repasar todo";
    ReviewHowTo => "Cards come from “Question :: Answer” lines and from headings tagged #card or #tarjeta (the section is the answer). Progress is kept on this computer only.", "Las tarjetas salen de líneas «Pregunta :: Respuesta» y de títulos con #tarjeta o #card (la sección es la respuesta). El progreso se guarda solo en este equipo.";
    ReviewPick => "Choose a deck, or review everything due today.", "Elige un mazo o repasa todo lo de hoy.";
    ReviewDone => "Session finished", "Sesión terminada";
    CardNew => "New", "Nueva";
    CardReview => "Review", "Repaso";
    ShowAnswer => "Show answer", "Mostrar respuesta";
    SpaceKey => "Space", "Espacio";
    GradeAgain => "Again", "Otra vez";
    GradeHard => "Hard", "Difícil";
    GradeGood => "Good", "Bien";
    GradeEasy => "Easy", "Fácil";
    WaitMinutes => "{n} min", "{n} min";
    WaitHours => "{n} h", "{n} h";
    WaitDays => "{n} d", "{n} d";
    OpenBeside => "Open beside", "Abrir al lado";
    OtherFile => "Another file…", "Otro archivo…";
    BesideHint => "Or Ctrl+Alt+click a link.", "O Ctrl+Alt+clic en un enlace.";
    SyncScroll => "Sync", "Sincronizar";
    SyncScrollHelp => "The side document follows this one heading by heading.", "El documento de al lado sigue a este título a título.";
    SwapSides => "Swap", "Intercambiar";
    CloseSide => "Close the side document", "Cerrar el documento de al lado";
    CmdEpub => "Export as EPUB…", "Exportar a EPUB…";
    EpubSub => "An e-book for e-readers. The original files are not changed.", "Un libro para lectores electrónicos. Los archivos originales no se modifican.";
    EpubThisDoc => "This document", "Este documento";
    EpubWholeFolder => "Whole folder ({n} notes)", "Toda la carpeta ({n} notas)";
    EpubChapters => "{n} chapters", "{n} capítulos";
    EpubLinksHint => "Links between included notes become links inside the book; links to other files are kept as text.", "Los enlaces entre notas incluidas pasan a ser enlaces dentro del libro; los enlaces a otros archivos quedan como texto.";
    EpubTitle => "Title", "Título";
    EpubAuthor => "Author", "Autor";
    EpubLanguage => "Language", "Idioma";
    EpubWithNotes => "Add my notes at the end of each chapter", "Incluir mis notas al final de cada capítulo";
    MoveUp => "Move up", "Subir";
    MoveDown => "Move down", "Bajar";
    ShowInFolder => "Show in the folder", "Mostrar en la carpeta";
    PrevImage => "Previous image", "Imagen anterior";
    NextImage => "Next image", "Imagen siguiente";
    DocImages => "Images of the document", "Imágenes del documento";
    LightboxHint => "Wheel: zoom · drag: move · ← →: change · Esc: close", "Rueda: zoom · arrastrar: mover · ← →: cambiar · Esc: cerrar";
    WikiMissing => "No note with this name yet", "Aún no hay ninguna nota con este nombre";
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
