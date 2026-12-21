# Markdown Reader

A fast, safe desktop reader for Markdown files and folders, written entirely in Rust with
[Dioxus](https://dioxuslabs.com). Version 2 is a rewrite from scratch of the earlier Tauri + Svelte app.

## Features

- GitHub Flavored Markdown: tables, task lists, footnotes, alerts (`> [!NOTE]`), front matter,
  definition lists, `==highlight==` and emoji shortcodes.
- Code highlighting for more than 200 languages, with a copy button.
- Math in `$…$`, `$$…$$` and ` ```math ` blocks, drawn as native MathML (no JavaScript).
- Mermaid diagrams, coloured with the app's theme and redrawn when the theme changes.
- Folders: a `.gitignore`-aware tree, live refresh and full-text search across every file.
- Tabs, session restore, pinned and recent files, drag and drop, command-line paths.
- Table of contents that follows your reading, reading progress, word count and reading time.
- Live reload that keeps your reading position.
- Sticky notes on any block of a document (a heading, paragraph, formula, code block, diagram,
  table, image or list item) or on selected text, shown in the margin next to it, in four colours.
  They are saved on this computer only (`notes.json` in the settings folder), never in the file.
  Each note keeps the document's SHA-256 and a fingerprint of its block: when the file changes,
  notes on unchanged blocks follow them, a note on edited text follows its quote, and the rest are
  marked for review ("still valid" or move) or listed as not placed — never deleted.
- What changed since you last read a document: new, changed and removed blocks are marked (a
  changed paragraph shows its words before and after), with marks beside the scroll bar, a
  "only the changes" view and "mark as read". The same view compares the file with any version
  from its git history (`Ctrl ⇧ H`).
- Reading progress per document, kept on this computer: read, in progress (with the percentage) or
  changed since you read it, in the folder tree (with filters) and as "continue reading" cards on
  the start screen. Reopening a document goes back to where you left off. The table of contents
  shows the minutes each section takes and ticks the sections already read.
- Links between notes: `[[Note name]]`, `[[Note#Heading]]` and `[[Note|label]]` open the file of
  that name in the folder; links to notes that do not exist are marked. Resting the pointer on a
  link to another document previews it, footnotes open in place, and the Links panel lists the
  notes that link here (backlinks) and the ones this note links to.
- Embedded notes: `![[Note]]` or `![[Note#Section]]` alone on a line shows that note (or section)
  inside the document, kept up to date; missing notes and loops are marked.
- Links to a single block: `[[Note#^id]]` names the paragraph or item that ends with `^id`, or a
  block's fingerprint. A link button beside each block copies such a link (wiki, Markdown or path).
- A graph of the folder's notes drawn from their links, with the reading state of each, a local
  view around the open document, tag filters and the notes that are linked but missing
  (`Ctrl ⇧ M`).
- Every task list item of the folder in one view, by file or by due date (`due:2026-12-24` or
  `📅 2026-12-24`), with `#tags` and `@people`; ticking saves to the file (`Ctrl ⇧ T`).
- Colour highlights on selected text (`Ctrl ⇧ U`), kept on this computer, listed under the table of
  contents and exportable as a Markdown summary.
- Flashcards with spaced repetition from `Question :: Answer` lines and headings tagged `#card`
  (`Ctrl ⇧ R`); the schedule stays on this computer.
- Two documents side by side, scrolling together heading by heading (Ctrl+Alt+click a link).
- Export a document or the whole folder as an EPUB book, with images, links between chapters, a
  generated cover and, optionally, your notes.
- Task lists can be ticked from the reader (the tick is saved in the file, with undo); tables can
  be sorted by any column and long tables filtered, without changing the file.
- Search across all sticky notes, and export a document's notes as a Markdown summary or print
  the document with each note in the margin beside its block.
- Reading aids: a ruler that follows the pointer, dimming the rest of the page, a font for
  dyslexia (OpenDyslexic, bundled) and wider spacing.
- Read aloud with the system's voices (speech-dispatcher, offline), sentence by sentence with the
  sentence highlighted, at several speeds (`Ctrl ⇧ S`).
- Presentation mode: a document becomes full-screen slides, split at `---` lines (or at level-2
  headings), with an overview of all slides (`Ctrl ⇧ Enter`; arrows to move, `O` for the overview).
- `Ctrl K`: one box to open files and run commands. `Ctrl F`: find in the document.
- Light, dark and system themes; paper, sepia and high-contrast reading surfaces; serif, sans or
  mono text; adjustable size, line height and column width; focus mode.
- Export a document as standalone HTML (diagrams included) or print it / save it as PDF.
- English and Spanish interface.

Documents are sanitized: scripts, event handlers and `javascript:` links are removed, and only image
and media files next to a document are served to the view. Remote images can be blocked in Settings.
The app sends nothing over the network.

## Shortcuts

| Action | Keys |
| --- | --- |
| Files and commands | `Ctrl K` (`Ctrl ⇧ P` opens commands) |
| Open file / folder | `Ctrl O` / `Ctrl ⇧ O` |
| Find in document | `Ctrl F`, then `Enter` / `⇧ Enter` |
| Search in folder | `Ctrl ⇧ F` |
| Next / previous tab | `Ctrl Tab` / `Ctrl ⇧ Tab` |
| Close tab | `Ctrl W` |
| Toggle sidebar | `Ctrl B` |
| Focus mode | `F11` |
| Zoom | `Ctrl +` / `Ctrl -` / `Ctrl 0` |
| Toggle theme | `Ctrl ⇧ L` |
| New sticky note | `Ctrl ⇧ N` |
| Read aloud | `Ctrl ⇧ S` |
| Present as slides | `Ctrl ⇧ Enter` |
| File history (git) | `Ctrl ⇧ H` |
| Graph of notes / tasks of the folder | `Ctrl ⇧ M` / `Ctrl ⇧ T` |
| Highlight the selection | `Ctrl ⇧ U` |
| Review cards | `Ctrl ⇧ R` |
| Print or PDF / export HTML | `Ctrl P` / `Ctrl E` |
| Settings / shortcuts | `Ctrl ,` / `F1` |

On macOS, `Ctrl` is `⌘`.

## Building

Requirements: Rust 1.88 or newer and the webview libraries of your system.

- Linux (Debian/Ubuntu): `sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libsoup-3.0-dev libssl-dev build-essential pkg-config`
- Windows: WebView2 (included in Windows 10 and 11).
- macOS: nothing else.

```sh
cargo run -p mdr-app --release -- examples/coffee-and-science
```

Checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

A Debian package (binary, desktop entry, icon and `.md` file association) can be built with
[cargo-deb](https://github.com/kornelski/cargo-deb): `cargo deb -p mdr-app`.

## Project structure

- `crates/mdr-core` — everything that does not need a window: Markdown rendering and sanitizing,
  highlighting, documents and encodings, folder tree, search, settings and session, fuzzy matching,
  HTML export, sticky notes, block diffs, reading records, wikilinks and backlinks, embeds and
  block anchors, the notes graph, task lists, flashcards, EPUB, git history, speech voices, English
  and Spanish strings. Fully unit-tested.
- `crates/mdr-app` — the Dioxus desktop app: state, commands and shortcuts, file watching, the UI
  components and the asset handlers.
- `assets/` — the stylesheet (`app.css`), the small DOM bridge (`bridge.js`), bundled fonts
  (Inter, Literata, JetBrains Mono, STIX Two Math and OpenDyslexic, all under the SIL Open Font
  License) and
  Mermaid (MIT).
- `examples/` — sample documents: `coffee-and-science` covers every Markdown feature and
  `coffee-handbook` is a set of long linked notes (wikilinks, footnotes, task lists, big tables, a
  slide deck) for trying the reading features.
- `packaging/` — desktop entry and the app icon in every size (`packaging/icons`).

Settings, session, recent files, notes (`notes.json`), highlights (`highlights.json`), reading
records (`reads.json`), flashcard schedules (`review.json`) and copied block links
(`block-links.json`) are stored
as JSON in the user configuration folder (`~/.config/markdown-reader` on Linux).

## License

MIT. See [LICENSE](LICENSE). Bundled fonts and Mermaid keep their own licenses
(`assets/fonts/*-OFL.txt`, `assets/vendor/mermaid-LICENSE.txt`).
