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
  HTML export, English and Spanish strings. Fully unit-tested.
- `crates/mdr-app` — the Dioxus desktop app: state, commands and shortcuts, file watching, the UI
  components and the asset handlers.
- `assets/` — the stylesheet (`app.css`), the small DOM bridge (`bridge.js`), bundled fonts
  (Inter, Literata, JetBrains Mono and STIX Two Math, all under the SIL Open Font License) and
  Mermaid (MIT).
- `examples/` — sample documents covering every feature.
- `packaging/` — desktop entry and the app icon in every size (`packaging/icons`).

Settings, session and recent files are stored as JSON in the user configuration folder
(`~/.config/markdown-reader` on Linux).

## License

MIT. See [LICENSE](LICENSE). Bundled fonts and Mermaid keep their own licenses
(`assets/fonts/*-OFL.txt`, `assets/vendor/mermaid-LICENSE.txt`).
