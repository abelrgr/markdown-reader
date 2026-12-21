//! Application state and the actions that change it.

use crate::bridge::BridgeCmd;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use mdr_core::document::{self, Document, LineEnding, LoadError};
use mdr_core::notes::Notes;
use mdr_core::reads::Reads;
use mdr_core::render::{RenderOptions, Rendered};
use mdr_core::search::SearchResult;
use mdr_core::settings::{Panel, RecentKind, Recents, Session, SessionTab, Settings, Store, Theme};
use mdr_core::tree::FolderTree;
use mdr_core::{Lang, T, i18n::fill};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static STORE: OnceLock<Option<Store>> = OnceLock::new();
static SYSTEM_LANG: OnceLock<Lang> = OnceLock::new();
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub fn store() -> Option<&'static Store> {
    STORE.get_or_init(Store::default_location).as_ref()
}

fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// What a loaded document keeps after rendering.
#[derive(Debug)]
pub struct Loaded {
    pub encoding: &'static str,
    pub line_ending: LineEnding,
    pub rendered: Rendered,
}

#[derive(Clone, Debug)]
pub struct Tab {
    pub id: u64,
    pub path: PathBuf,
    pub loaded: Option<Rc<Loaded>>,
    pub error: Option<String>,
    /// Increases every time the document is rendered again.
    pub generation: u64,
    pub reloaded_at: Option<Instant>,
    pub deleted: bool,
    /// Heading to show once rendered.
    pub anchor: Option<String>,
}

impl Tab {
    pub fn name(&self) -> String {
        document::file_name(&self.path)
    }
}

/// Reading position of a tab, reported by the webview.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewPos {
    pub top: f64,
    pub progress: f64,
    pub heading: String,
}

#[derive(Clone, Debug)]
pub struct Folder {
    pub tree: Rc<FolderTree>,
    pub expanded: HashSet<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteMode {
    Files,
    Commands,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Appearance,
    Behavior,
    Shortcuts,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    None,
    Palette(PaletteMode),
    Settings(Section),
    ExportNotes,
    Epub,
}

/// Flashcards by document.
pub type Decks = Vec<(PathBuf, Vec<mdr_core::review::Card>)>;

/// What the main area shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MainView {
    #[default]
    Doc,
    Graph,
    Tasks,
    Review,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchScope {
    #[default]
    Files,
    Notes,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Find {
    pub open: bool,
    pub query: String,
    /// Increases when code (not typing) changes the query, so the find box shows it.
    pub revision: u64,
    pub current: usize,
    pub total: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Search {
    pub query: String,
    pub case_sensitive: bool,
    pub running: bool,
    pub result: Option<Rc<SearchResult>>,
    pub generation: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub text: String,
    pub error: bool,
    pub action: Option<ToastAction>,
}

/// A button on a toast.
#[derive(Clone, Debug, PartialEq)]
pub enum ToastAction {
    UndoTask {
        path: PathBuf,
        line: usize,
        checked: bool,
    },
    /// Show a file in the file manager.
    Reveal { path: PathBuf },
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub settings: Signal<Settings>,
    pub recents: Signal<Recents>,
    pub tabs: Signal<Vec<Tab>>,
    pub active: Signal<Option<u64>>,
    pub views: Signal<HashMap<u64, ViewPos>>,
    pub folder: Signal<Option<Folder>>,
    pub panel: Signal<Panel>,
    pub overlay: Signal<Overlay>,
    pub focus_mode: Signal<bool>,
    pub find: Signal<Find>,
    pub search: Signal<Search>,
    pub toasts: Signal<Vec<Toast>>,
    pub lightbox: Signal<Option<crate::ui::lightbox::Gallery>>,
    pub dragging: Signal<bool>,
    pub system_dark: Signal<bool>,
    pub clock: Signal<Instant>,
    pub bridge: Signal<Option<Coroutine<BridgeCmd>>>,
    /// Set once the window's page has mounted the interface.
    pub page_ready: Signal<bool>,
    pub notes: Signal<Notes>,
    /// A note just added, to focus once it is on screen.
    pub note_focus: Signal<Option<u64>>,
    /// The note whose block is being chosen again.
    pub note_moving: Signal<Option<u64>>,
    /// What the last placing of each document's notes found.
    pub notes_review: Signal<HashMap<PathBuf, crate::notes::NoteReview>>,
    /// Reading progress and the last-read version of each document.
    pub reads: Signal<Reads>,
    /// Changes shown on each open document.
    pub changes: Signal<HashMap<PathBuf, Rc<crate::reading::ChangeView>>>,
    /// Remembered documents that changed on disk since they were last marked read.
    pub changed_files: Signal<HashSet<PathBuf>>,
    /// Dims what did not change.
    pub only_changes: Signal<bool>,
    /// The change the page last showed (1-based; 0: none yet).
    pub change_at: Signal<usize>,
    /// Links between the open folder's documents.
    pub links: Signal<Option<Rc<mdr_core::links::LinkIndex>>>,
    /// The linked document shown while the pointer rests on a link.
    pub preview: Signal<Option<crate::links::Preview>>,
    /// Which files the folder tree lists, by reading state.
    pub files_filter: Signal<FileFilter>,
    pub search_scope: Signal<SearchScope>,
    pub notes_query: Signal<String>,
    /// A note to show once its document is on screen.
    pub note_scroll: Signal<Option<u64>>,
    /// The reading aids popover.
    pub aids_open: Signal<bool>,
    /// Reading aloud, when on.
    pub speech: Signal<Option<crate::speech::Speech>>,
    /// Presentation mode, when on.
    pub present: Signal<Option<crate::ui::present::Present>>,
    /// The git history panel, when open.
    pub history: Signal<Option<crate::history::HistoryView>>,
    /// The "copy link to this block" popover, when open.
    pub block_link: Signal<Option<crate::links::BlockLinkPop>>,
    pub block_links: Signal<mdr_core::links::BlockLinks>,
    /// The main area: the document, or a view of the folder.
    pub main_view: Signal<MainView>,
    /// Task list items of the open folder.
    pub folder_tasks: Signal<Option<Rc<mdr_core::tasks::FolderTasks>>>,
    /// A line to show once its document is on screen.
    pub pending_line: Signal<Option<usize>>,
    /// Colour highlights (stored like notes, without text).
    pub highlights: Signal<Notes>,
    pub hl_pop: Signal<Option<crate::highlights::HlPop>>,
    /// The colour the highlights list shows, if only one.
    pub hl_filter: Signal<Option<mdr_core::notes::NoteColor>>,
    /// Flashcard schedules, and the cards of the open folder (or document).
    pub review: Signal<mdr_core::review::Review>,
    pub cards: Signal<Option<Rc<Decks>>>,
    /// A second document shown beside the active one.
    pub side: Signal<Option<crate::side::SideView>>,
    /// The "open beside" menu.
    pub side_menu: Signal<bool>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileFilter {
    #[default]
    All,
    Unread,
    Partial,
    Read,
    Changed,
}

impl FileFilter {
    pub const ALL: [FileFilter; 5] = [
        FileFilter::All,
        FileFilter::Unread,
        FileFilter::Partial,
        FileFilter::Read,
        FileFilter::Changed,
    ];

    pub fn matches(self, state: mdr_core::reads::ReadState) -> bool {
        use mdr_core::reads::ReadState as R;
        matches!(
            (self, state),
            (FileFilter::All, _)
                | (FileFilter::Unread, R::Unread)
                | (FileFilter::Partial, R::Partial(_))
                | (FileFilter::Read, R::Read)
                | (FileFilter::Changed, R::Changed)
        )
    }

    pub fn label(self) -> T {
        match self {
            FileFilter::All => T::FilterAll,
            FileFilter::Unread => T::FilterUnread,
            FileFilter::Partial => T::FilterPartial,
            FileFilter::Read => T::FilterRead,
            FileFilter::Changed => T::FilterChanged,
        }
    }
}

impl AppState {
    pub fn new() -> Self {
        let (settings, recents, notes, reads) = match store() {
            Some(s) => (
                s.load_settings(),
                s.load_recents(),
                s.load_notes(),
                s.load_reads(),
            ),
            None => Default::default(),
        };
        Self {
            settings: Signal::new_in_scope(settings, ScopeId::ROOT),
            recents: Signal::new_in_scope(recents, ScopeId::ROOT),
            tabs: Signal::new_in_scope(Vec::new(), ScopeId::ROOT),
            active: Signal::new_in_scope(None, ScopeId::ROOT),
            views: Signal::new_in_scope(HashMap::new(), ScopeId::ROOT),
            folder: Signal::new_in_scope(None, ScopeId::ROOT),
            panel: Signal::new_in_scope(Panel::Toc, ScopeId::ROOT),
            overlay: Signal::new_in_scope(Overlay::None, ScopeId::ROOT),
            focus_mode: Signal::new_in_scope(false, ScopeId::ROOT),
            find: Signal::new_in_scope(Find::default(), ScopeId::ROOT),
            search: Signal::new_in_scope(Search::default(), ScopeId::ROOT),
            toasts: Signal::new_in_scope(Vec::new(), ScopeId::ROOT),
            lightbox: Signal::new_in_scope(None, ScopeId::ROOT),
            dragging: Signal::new_in_scope(false, ScopeId::ROOT),
            system_dark: Signal::new_in_scope(
                crate::system_theme::initial().unwrap_or(false),
                ScopeId::ROOT,
            ),
            clock: Signal::new_in_scope(Instant::now(), ScopeId::ROOT),
            bridge: Signal::new_in_scope(None, ScopeId::ROOT),
            page_ready: Signal::new_in_scope(false, ScopeId::ROOT),
            notes: Signal::new_in_scope(notes, ScopeId::ROOT),
            note_focus: Signal::new_in_scope(None, ScopeId::ROOT),
            note_moving: Signal::new_in_scope(None, ScopeId::ROOT),
            notes_review: Signal::new_in_scope(HashMap::new(), ScopeId::ROOT),
            reads: Signal::new_in_scope(reads, ScopeId::ROOT),
            changes: Signal::new_in_scope(HashMap::new(), ScopeId::ROOT),
            changed_files: Signal::new_in_scope(HashSet::new(), ScopeId::ROOT),
            only_changes: Signal::new_in_scope(false, ScopeId::ROOT),
            change_at: Signal::new_in_scope(0, ScopeId::ROOT),
            links: Signal::new_in_scope(None, ScopeId::ROOT),
            preview: Signal::new_in_scope(None, ScopeId::ROOT),
            files_filter: Signal::new_in_scope(FileFilter::All, ScopeId::ROOT),
            search_scope: Signal::new_in_scope(SearchScope::Files, ScopeId::ROOT),
            notes_query: Signal::new_in_scope(String::new(), ScopeId::ROOT),
            note_scroll: Signal::new_in_scope(None, ScopeId::ROOT),
            aids_open: Signal::new_in_scope(false, ScopeId::ROOT),
            speech: Signal::new_in_scope(None, ScopeId::ROOT),
            present: Signal::new_in_scope(None, ScopeId::ROOT),
            history: Signal::new_in_scope(None, ScopeId::ROOT),
            block_link: Signal::new_in_scope(None, ScopeId::ROOT),
            main_view: Signal::new_in_scope(MainView::Doc, ScopeId::ROOT),
            folder_tasks: Signal::new_in_scope(None, ScopeId::ROOT),
            pending_line: Signal::new_in_scope(None, ScopeId::ROOT),
            highlights: Signal::new_in_scope(
                store().map(Store::load_highlights).unwrap_or_default(),
                ScopeId::ROOT,
            ),
            hl_pop: Signal::new_in_scope(None, ScopeId::ROOT),
            hl_filter: Signal::new_in_scope(None, ScopeId::ROOT),
            review: Signal::new_in_scope(
                store().map(Store::load_review).unwrap_or_default(),
                ScopeId::ROOT,
            ),
            cards: Signal::new_in_scope(None, ScopeId::ROOT),
            side: Signal::new_in_scope(None, ScopeId::ROOT),
            side_menu: Signal::new_in_scope(false, ScopeId::ROOT),
            block_links: Signal::new_in_scope(
                store().map(Store::load_block_links).unwrap_or_default(),
                ScopeId::ROOT,
            ),
        }
    }

    // ----- Reading state -----

    pub fn lang(&self) -> Lang {
        match self.settings.read().language {
            mdr_core::settings::LangChoice::Auto => *SYSTEM_LANG.get_or_init(Lang::detect),
            other => other.resolve(),
        }
    }

    pub fn t(&self, key: T) -> &'static str {
        key.get(self.lang())
    }

    pub fn is_dark(&self) -> bool {
        match self.settings.read().theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => *self.system_dark.read(),
        }
    }

    pub fn active_tab(&self) -> Option<Tab> {
        let id = (*self.active.read())?;
        self.tabs.read().iter().find(|t| t.id == id).cloned()
    }

    pub fn send(&self, cmd: BridgeCmd) {
        if let Some(b) = *self.bridge.peek() {
            b.send(cmd);
        }
    }

    // ----- Toasts -----

    pub fn toast(self, text: String, error: bool) {
        self.push_toast(text, error, None);
    }

    /// A toast with a button, shown a little longer.
    pub fn toast_with(self, text: String, action: ToastAction) {
        self.push_toast(text, false, Some(action));
    }

    fn push_toast(mut self, text: String, error: bool, action: Option<ToastAction>) {
        let id = next_id();
        let ms = if error || action.is_some() {
            5000
        } else {
            2600
        };
        self.toasts.write().push(Toast {
            id,
            text,
            error,
            action,
        });
        spawn_forever(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            self.toasts.write().retain(|t| t.id != id);
        });
    }

    // ----- Documents -----

    /// Opens files and folders, as from the command line or a drop.
    pub fn open_paths(self, paths: Vec<PathBuf>) {
        for p in paths {
            self.open(p, None);
        }
    }

    /// Opens `path`: a folder becomes the workspace, a Markdown file a tab. With
    /// `replace`, the document takes the place of that tab.
    pub fn open(mut self, path: PathBuf, replace: Option<u64>) {
        let path = absolute(&path);
        if path.is_dir() {
            self.open_folder(path);
            return;
        }
        let name = document::file_name(&path);
        if !document::is_markdown(&path) {
            let msg = fill(self.t(T::ErrNotMarkdown), &[("name", &name)]);
            self.toast(msg, true);
            return;
        }
        let (anchor_path, anchor) = (path.clone(), None::<String>);
        let existing = self
            .tabs
            .peek()
            .iter()
            .find(|t| t.path == anchor_path)
            .map(|t| t.id);
        if let Some(id) = existing {
            self.active.set(Some(id));
            return;
        }
        let id = next_id();
        let tab = Tab {
            id,
            path: path.clone(),
            loaded: None,
            error: None,
            generation: 0,
            reloaded_at: None,
            deleted: false,
            anchor,
        };
        {
            let mut tabs = self.tabs.write();
            let replace_at = replace.and_then(|r| tabs.iter().position(|t| t.id == r));
            match replace_at {
                Some(i) => {
                    self.views.write().remove(&tabs[i].id);
                    tabs[i] = tab;
                }
                None => {
                    let after = self
                        .active
                        .peek()
                        .and_then(|a| tabs.iter().position(|t| t.id == a));
                    let at = after.map(|i| i + 1).unwrap_or(tabs.len());
                    tabs.insert(at, tab);
                }
            }
        }
        if let Some(top) = self.resume_top(&path) {
            self.views.write().insert(
                id,
                ViewPos {
                    top,
                    ..Default::default()
                },
            );
        }
        self.active.set(Some(id));
        self.show_main(MainView::Doc);
        self.recents.write().touch(&path, RecentKind::File);
        self.save_recents();
        self.load(id, false);
    }

    /// Opens a document and scrolls to `anchor` once it is shown.
    pub fn open_at(mut self, path: PathBuf, anchor: Option<String>, replace: Option<u64>) {
        let path = absolute(&path);
        self.open(path.clone(), replace);
        if let Some(a) = anchor {
            let id = self
                .tabs
                .peek()
                .iter()
                .find(|t| t.path == path)
                .map(|t| t.id);
            if let Some(id) = id {
                let loaded = {
                    let mut tabs = self.tabs.write();
                    let tab = tabs.iter_mut().find(|t| t.id == id);
                    tab.map(|t| {
                        t.anchor = Some(a.clone());
                        t.loaded.is_some()
                    })
                };
                if loaded == Some(true) {
                    self.send(BridgeCmd::ScrollTo { id: a });
                }
            }
        }
    }

    pub fn render_options(&self, path: &Path) -> RenderOptions {
        let s = self.settings.peek();
        RenderOptions {
            base_dir: path.parent().map(Path::to_path_buf),
            block_remote_images: s.block_remote_images,
            lang: match s.language {
                mdr_core::settings::LangChoice::Auto => *SYSTEM_LANG.get_or_init(Lang::detect),
                other => other.resolve(),
            },
            local_url_prefix: crate::assets::LOCAL_PREFIX.to_string(),
            wiki: None,
            doc_path: Some(path.to_path_buf()),
            embedded_in: Vec::new(),
            embeds_as_links: s.embeds_as_links,
        }
    }

    /// Reads and renders a tab's file in the background.
    pub fn load(mut self, id: u64, is_reload: bool) {
        let Some(path) = self
            .tabs
            .peek()
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.path.clone())
        else {
            return;
        };
        let mut opts = self.render_options(&path);
        opts.wiki = self.wiki_for(&path);
        let doc_path = path.clone();
        spawn_forever(async move {
            let result =
                tokio::task::spawn_blocking(move || -> Result<(Document, Rendered), LoadError> {
                    let doc = document::load(&path)?;
                    if opts.wiki.is_none()
                        && let Some(dir) = path.parent()
                    {
                        opts.wiki =
                            Some(std::sync::Arc::new(mdr_core::links::WikiIndex::of_dir(dir)));
                    }
                    let rendered = mdr_core::render::render(&doc.text, &opts);
                    Ok((doc, rendered))
                })
                .await
                .unwrap_or_else(|e| Err(LoadError::Io(e.to_string())));
            let lang = self.lang();
            let mut fresh = None;
            let mut tabs = self.tabs.write();
            let Some(tab) = tabs.iter_mut().find(|t| t.id == id) else {
                return;
            };
            match result {
                Ok((doc, rendered)) => {
                    let loaded = Rc::new(Loaded {
                        encoding: doc.encoding,
                        line_ending: doc.line_ending,
                        rendered,
                    });
                    fresh = Some(loaded.clone());
                    tab.loaded = Some(loaded);
                    tab.error = None;
                    tab.deleted = false;
                    tab.generation += 1;
                    if is_reload {
                        tab.reloaded_at = Some(Instant::now());
                    }
                }
                Err(LoadError::NotFound) if is_reload && tab.loaded.is_some() => tab.deleted = true,
                Err(e) => {
                    let name = tab.name();
                    tab.error = Some(load_error_text(&e, &name, lang));
                    tab.generation += 1;
                }
            }
            drop(tabs);
            if let Some(loaded) = fresh {
                self.reconcile_notes(&doc_path, &loaded);
                self.reconcile_highlights(&doc_path, &loaded);
                let stamp = mdr_core::reads::stamp(&doc_path);
                self.after_render(&doc_path, &loaded, stamp);
            }
        });
    }

    /// Renders every open document again (after a setting that changes the HTML).
    pub fn rerender_all(self) {
        let ids: Vec<u64> = self.tabs.peek().iter().map(|t| t.id).collect();
        for id in ids {
            self.load(id, false);
        }
    }

    pub fn reload_active(self) {
        let active = *self.active.peek();
        if let Some(id) = active {
            self.load(id, true);
        }
    }

    /// Reads the task list items of the open folder's files, in the background.
    pub fn refresh_folder_tasks(mut self) {
        let Some(files) = self.folder.peek().as_ref().map(|f| f.tree.files.clone()) else {
            return;
        };
        spawn_forever(async move {
            if let Ok(t) =
                tokio::task::spawn_blocking(move || mdr_core::tasks::FolderTasks::build(&files))
                    .await
            {
                self.folder_tasks.set(Some(Rc::new(t)));
            }
        });
    }

    /// Finds the flashcards of the open folder, or else of the open documents.
    pub fn refresh_cards(mut self) {
        let files: Vec<PathBuf> = match self.folder.peek().as_ref() {
            Some(f) => f.tree.files.clone(),
            None => self.tabs.peek().iter().map(|t| t.path.clone()).collect(),
        };
        spawn_forever(async move {
            if let Ok(c) =
                tokio::task::spawn_blocking(move || mdr_core::review::folder_cards(&files)).await
            {
                self.cards.set(Some(Rc::new(c)));
            }
        });
    }

    /// Opens a document and shows the block on `line`.
    pub fn open_at_line(mut self, path: PathBuf, line: usize) {
        let loaded = self
            .tabs
            .peek()
            .iter()
            .any(|t| t.path == path && t.loaded.is_some());
        self.open(path, None);
        if loaded {
            self.send(BridgeCmd::ScrollToLine { line });
        } else {
            self.pending_line.set(Some(line));
        }
    }

    /// Shows a view of the folder (or the document again) in the main area.
    pub fn show_main(mut self, view: MainView) {
        if view == MainView::Review {
            self.refresh_cards();
        }
        if *self.main_view.peek() != view {
            self.main_view.set(view);
        }
    }

    pub fn activate(mut self, id: u64) {
        if self.tabs.peek().iter().any(|t| t.id == id) {
            self.active.set(Some(id));
        }
    }

    pub fn close_tab(mut self, id: u64) {
        let mut tabs = self.tabs.write();
        let Some(i) = tabs.iter().position(|t| t.id == id) else {
            return;
        };
        tabs.remove(i);
        self.views.write().remove(&id);
        if *self.active.peek() == Some(id) {
            let next = tabs
                .get(i)
                .or_else(|| tabs.get(i.wrapping_sub(1)))
                .map(|t| t.id);
            self.active.set(next);
        }
        if tabs.is_empty() {
            self.find.write().open = false;
        }
    }

    pub fn cycle_tab(mut self, step: isize) {
        let tabs = self.tabs.peek();
        if tabs.is_empty() {
            return;
        }
        let cur = self
            .active
            .peek()
            .and_then(|a| tabs.iter().position(|t| t.id == a))
            .unwrap_or(0);
        let n = tabs.len() as isize;
        let next = ((cur as isize + step).rem_euclid(n)) as usize;
        let id = tabs[next].id;
        drop(tabs);
        self.active.set(Some(id));
    }

    // ----- Folder -----

    pub fn open_folder(mut self, path: PathBuf) {
        let respect = self.settings.peek().respect_gitignore;
        let lang = self.lang();
        spawn_forever(async move {
            let p = path.clone();
            let res = tokio::task::spawn_blocking(move || mdr_core::tree::scan(&p, respect)).await;
            match res {
                Ok(Ok(tree)) => {
                    let mut expanded = HashSet::new();
                    if tree.files.len() <= 300 {
                        for n in &tree.nodes {
                            if n.is_dir() {
                                expanded.insert(n.path.clone());
                            }
                        }
                    }
                    self.folder.set(Some(Folder {
                        tree: Rc::new(tree),
                        expanded,
                    }));
                    self.search.set(Search::default());
                    self.panel.set(Panel::Files);
                    self.settings.write().sidebar_visible = true;
                    self.recents.write().touch(&path, RecentKind::Folder);
                    self.save_recents();
                    self.links.set(None);
                    self.refresh_links();
                    self.refresh_changed_files();
                    self.refresh_folder_tasks();
                }
                _ => {
                    let name = document::file_name(&path);
                    self.toast(fill(T::ErrNotFound.get(lang), &[("name", &name)]), true);
                }
            }
        });
    }

    pub fn refresh_folder(mut self) {
        let Some(root) = self.folder.peek().as_ref().map(|f| f.tree.root.clone()) else {
            return;
        };
        let respect = self.settings.peek().respect_gitignore;
        spawn_forever(async move {
            let r = root.clone();
            if let Ok(Ok(tree)) =
                tokio::task::spawn_blocking(move || mdr_core::tree::scan(&r, respect)).await
            {
                let mut folder = self.folder.write();
                if let Some(f) = folder.as_mut().filter(|f| f.tree.root == root) {
                    f.tree = Rc::new(tree);
                }
                drop(folder);
                self.refresh_links();
                self.refresh_changed_files();
                self.refresh_folder_tasks();
            }
        });
    }

    pub fn close_folder(mut self) {
        self.folder.set(None);
        self.links.set(None);
        self.folder_tasks.set(None);
        self.show_main(MainView::Doc);
        self.search.set(Search::default());
        if *self.panel.peek() != Panel::Toc {
            self.panel.set(Panel::Toc);
        }
    }

    pub fn toggle_dir(mut self, dir: PathBuf) {
        if let Some(f) = self.folder.write().as_mut()
            && !f.expanded.remove(&dir)
        {
            f.expanded.insert(dir);
        }
    }

    // ----- Folder search -----

    pub fn set_search(mut self, query: String, case_sensitive: bool) {
        let generation = {
            let mut s = self.search.write();
            s.query = query.clone();
            s.case_sensitive = case_sensitive;
            s.generation += 1;
            s.running = !query.trim().is_empty();
            if query.trim().is_empty() {
                s.result = None;
            }
            s.generation
        };
        if query.trim().is_empty() {
            return;
        }
        spawn_forever(async move {
            tokio::time::sleep(Duration::from_millis(180)).await;
            if self.search.peek().generation != generation {
                return;
            }
            let files = match self.folder.peek().as_ref() {
                Some(f) => f.tree.files.clone(),
                None => return,
            };
            let res = tokio::task::spawn_blocking(move || {
                mdr_core::search::search(&files, &query, case_sensitive)
            })
            .await;
            let mut s = self.search.write();
            if s.generation == generation {
                s.running = false;
                s.result = res.ok().map(Rc::new);
            }
        });
    }

    // ----- Settings, recents, session -----

    pub fn update_settings(mut self, f: impl FnOnce(&mut Settings)) {
        let before = self.settings.peek().clone();
        let mut next = before.clone();
        f(&mut next);
        let next = next.clamped();
        if next == before {
            return;
        }
        let rerender = next.block_remote_images != before.block_remote_images
            || next.language != before.language
            || next.embeds_as_links != before.embeds_as_links;
        let rescan = next.respect_gitignore != before.respect_gitignore;
        self.settings.set(next.clone());
        if let Some(s) = store() {
            let _ = s.save_settings(&next);
        }
        if rerender {
            self.rerender_all();
        }
        if rescan {
            self.refresh_folder();
        }
    }

    pub fn save_recents(&self) {
        if let Some(s) = store() {
            let _ = s.save_recents(&self.recents.peek());
        }
    }

    pub fn session(&self) -> Session {
        let tabs = self.tabs.peek();
        let views = self.views.peek();
        let active = self
            .active
            .peek()
            .and_then(|a| tabs.iter().position(|t| t.id == a))
            .unwrap_or(0);
        Session {
            tabs: tabs
                .iter()
                .map(|t| SessionTab {
                    path: t.path.clone(),
                    scroll: views.get(&t.id).map(|v| v.top).unwrap_or(0.0),
                })
                .collect(),
            active,
            folder: self.folder.peek().as_ref().map(|f| f.tree.root.clone()),
            panel: *self.panel.peek(),
        }
    }

    pub fn save_session(&self) {
        if let Some(s) = store() {
            let _ = s.save_session(&self.session());
        }
    }

    /// Restores the last session (if enabled), then opens the command-line paths.
    pub fn startup(mut self, args: Vec<PathBuf>) {
        let restore = self.settings.peek().restore_session;
        if restore && let Some(session) = store().map(Store::load_session) {
            if let Some(folder) = session.folder.clone().filter(|f| f.is_dir()) {
                self.open_folder(folder);
            }
            let mut ids = Vec::new();
            for st in session.tabs.iter().filter(|t| t.path.is_file()) {
                let id = next_id();
                self.tabs.write().push(Tab {
                    id,
                    path: st.path.clone(),
                    loaded: None,
                    error: None,
                    generation: 0,
                    reloaded_at: None,
                    deleted: false,
                    anchor: None,
                });
                self.views.write().insert(
                    id,
                    ViewPos {
                        top: st.scroll,
                        ..Default::default()
                    },
                );
                ids.push(id);
                self.load(id, false);
            }
            let active = ids.get(session.active).or(ids.first()).copied();
            self.active.set(active);
            if active.is_some() || session.folder.is_some() {
                self.panel.set(session.panel);
            }
        }
        self.open_paths(args);
        self.refresh_changed_files();
    }

    /// Handles a changed path from the file watcher.
    pub fn on_fs_changes(self, paths: HashSet<PathBuf>) {
        let live = self.settings.peek().live_reload;
        let mut refresh_tree = false;
        let folder_root = self.folder.peek().as_ref().map(|f| f.tree.root.clone());
        // Each tab with the files it shows: its own and the ones it embeds.
        let tab_ids: Vec<(u64, Vec<PathBuf>)> = self
            .tabs
            .peek()
            .iter()
            .map(|t| {
                let mut files = vec![t.path.clone()];
                if let Some(l) = &t.loaded {
                    files.extend(l.rendered.embeds.iter().cloned());
                }
                (t.id, files)
            })
            .collect();
        let mut reload: HashSet<u64> = HashSet::new();
        for p in &paths {
            if live {
                for (id, files) in &tab_ids {
                    if files.contains(p) {
                        reload.insert(*id);
                    }
                }
            }
            if let Some(root) = &folder_root
                && p.starts_with(root)
                && (document::is_markdown(p) || p.is_dir() || !p.exists())
            {
                refresh_tree = true;
            }
        }
        for id in reload {
            self.load(id, true);
        }
        let side = self.side.peek().as_ref().map(|s| s.path.clone());
        if live && side.is_some_and(|s| paths.contains(&s)) {
            self.load_side();
        }
        if refresh_tree {
            self.refresh_folder();
        }
    }
}

fn load_error_text(e: &LoadError, name: &str, lang: Lang) -> String {
    match e {
        LoadError::NotFound => fill(T::ErrNotFound.get(lang), &[("name", &name)]),
        LoadError::TooLarge => fill(
            T::ErrTooLarge.get(lang),
            &[("name", &name), ("max", &document::MAX_FILE_MB)],
        ),
        LoadError::NotMarkdown => fill(T::ErrNotMarkdown.get(lang), &[("name", &name)]),
        LoadError::Io(d) => fill(T::ErrIo.get(lang), &[("name", &name), ("detail", d)]),
    }
}

/// An absolute, normalized path without resolving symlinks on Windows.
pub fn absolute(p: &Path) -> PathBuf {
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|d| d.join(p))
            .unwrap_or_else(|_| p.to_path_buf())
    };
    let norm = mdr_core::localurl::normalize(&abs);
    if cfg!(windows) {
        norm
    } else {
        std::fs::canonicalize(&norm).unwrap_or(norm)
    }
}

/// "2 s", "3 min" for the status bar.
pub fn ago(since: Instant, lang: Lang) -> String {
    let s = since.elapsed().as_secs();
    if s < 60 {
        fill(T::Seconds.get(lang), &[("n", &s.max(1))])
    } else {
        fill(T::Minutes.get(lang), &[("n", &(s / 60))])
    }
}
