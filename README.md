# Markdown Reader

**A private, local place to read, study and look after folders of Markdown.**

[Web page](https://abelrgr.github.io/markdown-reader/) ·
[Download](https://github.com/abelrgr/markdown-reader/releases/latest)

![A note open in Markdown Reader: the table of contents with the sections already read, a formula, a highlight and two sticky notes in the margin](docs/screenshots/reading.png)

Markdown Reader is a desktop app written entirely in Rust with [Dioxus](https://dioxuslabs.com). It
opens a single file or a whole folder of notes, renders them beautifully, and then helps with
everything that happens *after* a document is written: reading it properly, coming back to it,
seeing what changed, annotating it, linking it to other notes, studying it, and keeping track of
the tasks inside it. Version 2 is a rewrite from scratch of the earlier Tauri + Svelte viewer.

## Why it exists

Markdown has become the format people keep their knowledge in: project docs, research notes,
course material, journals, runbooks, personal wikis. Most tools for it fall into two groups.
**Editors** are built for writing: the text is raw, the screen is busy, and reading a long document
in them is tiring. **Viewers** show the rendered page and stop there.

But most of the time spent with notes is reading them, and reading is more than looking at a page.
You return to a document days later and want to know what is new. You want to leave a remark next
to a formula without editing the file. You follow a link to another note and back. You want to see
every unfinished task in the folder, review what you studied last week, or hand the whole folder to
an e-reader. None of that needs an editor, and none of it should need an account or the cloud.

So this app treats a folder of Markdown as a library and gives it a reader's tools:

- **Your files stay yours.** The app never rewrites a document on its own. The only change it makes
  to a file is the one you ask for (ticking a task, with undo). Notes, highlights, reading progress
  and flashcard schedules live beside your settings, not inside your documents.
- **Everything stays on your computer.** No account, no sync service, no telemetry, no AI, no
  network requests. Remote images can be blocked too.
- **It works with what you already have.** Any folder, any editor, any git repository. The extra
  syntax it understands (`[[wikilinks]]`, `![[embeds]]`, `^block` anchors, `- [ ]` tasks with dates)
  is the plain-text convention already used by tools such as Obsidian, so nothing is locked in.
- **It is fast and safe.** A native Rust core renders and sanitizes every document; the window is
  the system webview, without a bundled browser.
- **Reading should be comfortable for everyone.** Themes, reading surfaces, a reading ruler, a
  dyslexia-friendly font, read aloud, and an interface in English and Spanish.

## What you can do

### Read comfortably

- GitHub Flavored Markdown: tables, task lists, footnotes, alerts (`> [!NOTE]`), front matter,
  definition lists, `==highlight==` and emoji shortcodes.
- Code highlighting for more than 200 languages, with a copy button.
- Math in `$…$`, `$$…$$` and ` ```math ` blocks, drawn as native MathML with STIX Two Math.
- Mermaid diagrams in the app's colours, redrawn when the theme changes.
- Light, dark and system themes; paper, sepia and high-contrast surfaces; serif, sans or mono
  text; adjustable size, line height and column width; focus mode (`F11`).
- A table of contents that follows your reading, with the minutes each section takes.
- Images and diagrams open in a viewer that zooms towards the pointer, moves by dragging and goes
  through every picture of the document.
- Live reload: save in your editor and the page updates without losing your place.

### Come back to a document

- **Reading progress** for each document: read, in progress (with the percentage) or changed since
  you read it, shown in the folder tree (with filters) and as "continue reading" cards on the start
  screen. Reopening a document returns to where you left off; the table of contents ticks the
  sections already read.
- **What changed since you last read it**: new, changed and removed blocks are marked, a changed
  paragraph shows its words before and after, marks beside the scroll bar lead to each change, and
  "only the changes" dims the rest. "Mark as read" starts again from there.
- **File history**: compare the document with any earlier version from git, with the same marks
  (`Ctrl ⇧ H`).

![What changed since the last read: a notice with the number of changes, marks beside the changed blocks and the words before and after](docs/screenshots/changes.png)

### Annotate and study

- **Sticky notes** on any block (a heading, paragraph, formula, code block, diagram, table, image
  or list item) or on selected text, shown in the margin beside it in four colours. Each note keeps
  the document's SHA-256 and a fingerprint of its block, so when the file changes notes follow
  their text, ask for review if their block changed, and are never silently lost. Notes can be
  searched across all documents and exported as a Markdown summary or printed in the margin.
- **Highlights** in four colours on selected text (`Ctrl ⇧ U`), listed under the table of contents
  and exportable as a summary of quotes.
- **Flashcards** with spaced repetition, written in your notes as `Question :: Answer` lines or as
  headings tagged `#card` (`Ctrl ⇧ R`).
- **Reading aids**: a ruler that follows the pointer, dimming the rest of the page, OpenDyslexic
  and wider spacing.
- **Read aloud** with the system's voices, offline, sentence by sentence with the sentence
  highlighted (`Ctrl ⇧ S`): speech-dispatcher on Linux, the built-in voices on Windows and macOS.

### Connect notes

- `[[Note name]]`, `[[Note#Heading]]` and `[[Note|label]]` open the note of that name in the
  folder; links to notes that do not exist are marked.
- Resting the pointer on a link previews the other note; footnotes open in place.
- The Links panel shows the notes that link here (backlinks, with the line that does) and the ones
  this note links to.
- `![[Note]]` or `![[Note#Section]]` alone on a line embeds that note or section, always current.
- `[[Note#^id]]` links to a single paragraph or list item; the link button beside each block copies
  such a link as a wiki link, a Markdown link or a path.
- A **graph** of the folder's notes, drawn from their links, with each note's reading state, the
  notes that are linked but missing, a view around the open document, tag filters, wheel zoom and
  dragging (`Ctrl ⇧ M`).
- Two documents **side by side**, scrolling together heading by heading — for translations,
  comparisons or a note and its glossary (Ctrl+Alt+click a link).

![The graph of a folder's notes, with the selected note's links and a note that is linked but missing](docs/screenshots/graph.png)

### Manage the folder

- A `.gitignore`-aware tree with live refresh, tabs, session restore, pinned and recent files,
  drag and drop and command-line paths.
- Full-text search across every file (`Ctrl ⇧ F`) and in the document (`Ctrl F`).
- **Tasks of the whole folder** in one view, grouped by file or by due date (`due:2026-12-24` or
  `📅 2026-12-24`), with `#tags` and `@people` filters (`Ctrl ⇧ T`). Ticking a task here or in the
  document saves it in the file, with undo.
- Tables can be sorted by any column and long tables filtered, without changing the file.

![The tasks of every note of the folder, grouped by due date: overdue, today, this week and later](docs/screenshots/tasks.png)
- `Ctrl K`: one box to open any file of the folder or run any command.

### Present and share

- **Presentation mode**: a document becomes full-screen slides, split at `---` lines or at level-2
  headings, with an overview of all slides (`Ctrl ⇧ Enter`).
- Export a document as standalone HTML (diagrams included), print it or save it as PDF — with or
  without your notes in the margin.
- Export a document or the whole folder as an **EPUB** book for e-readers, with images, links
  between chapters, a generated cover and, optionally, your notes.

## Markdown it understands

Everything here is plain text, readable in any other editor.

| Write | To get |
| --- | --- |
| `[[Brewing Methods]]`, `[[Brewing Methods#V60]]`, `[[Glossary\|the glossary]]` | A link to another note (names ignore case, spaces, `-` and `_`) |
| `![[Glossary#Bloom]]` alone on a line | That section shown inside this document |
| `A paragraph. ^bloom` and `[[Glossary#^bloom]]` | A link to one paragraph or list item |
| `- [ ] Order beans due:2026-12-24 #shop @marta` | A task with a due date, a tag and a person |
| `Bloom :: Gas leaving fresh coffee.` | A flashcard |
| `## What is crema? #card` | A flashcard whose answer is the section |
| `---` between parts of a document | Slide breaks in presentation mode |

The [`examples/`](examples) folder shows all of it: `coffee-and-science` covers every Markdown
feature, and `coffee-handbook` is a set of long, linked English notes with embeds, block links,
task lists with dates, large tables, flashcards and a slide deck.

## Privacy and your data

The app makes no network requests. Documents are sanitized before they are shown: scripts, event
handlers and `javascript:` links are removed, and only image and media files next to a document are
served to the page.

What the app remembers is stored as JSON in your configuration folder (`~/.config/markdown-reader`
on Linux), never in your documents:

| File | Contents |
| --- | --- |
| `settings.json`, `session.json`, `recents.json` | Preferences, open tabs, pinned and recent files |
| `notes.json` | Sticky notes, with the fingerprints that keep them in place |
| `highlights.json` | Highlights |
| `reads.json` | Reading progress and the last-read version of each document |
| `review.json` | Flashcard schedules |
| `block-links.json` | The text of blocks you copied links to, to find them after edits |

An unreadable `notes.json` is set aside instead of being overwritten.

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
| New sticky note / highlight the selection | `Ctrl ⇧ N` / `Ctrl ⇧ U` |
| Graph of notes / tasks of the folder | `Ctrl ⇧ M` / `Ctrl ⇧ T` |
| Review cards | `Ctrl ⇧ R` |
| Read aloud | `Ctrl ⇧ S` |
| Present as slides | `Ctrl ⇧ Enter` |
| File history (git) | `Ctrl ⇧ H` |
| Print or PDF / export HTML | `Ctrl P` / `Ctrl E` |
| Settings / shortcuts | `Ctrl ,` / `F1` |

On macOS, `Ctrl` is `⌘`. Every command is also in `Ctrl K`.

## Download

Get the latest version from the [releases page](https://github.com/abelrgr/markdown-reader/releases):

- **Linux** (Debian, Ubuntu, Linux Mint and others): the `.deb` package.
  `sudo apt install ./markdown-reader_*_amd64.deb`, then open it from the menu or run
  `markdown-reader <file-or-folder>`. Install `speech-dispatcher` to read aloud and `git` for file
  history (the package recommends both).
- **Windows 10 and 11**: the `.exe`. It needs nothing else: it uses the WebView2 runtime and the
  voices that come with Windows. Install `git` for file history.
- **macOS** and other systems: build it from source (below).

## Building

Requirements: Rust 1.88 or newer and the webview libraries of your system.

- Linux (Debian/Ubuntu): `sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libsoup-3.0-dev libssl-dev build-essential pkg-config`
  (plus `speech-dispatcher` for reading aloud and `git` for file history).
- Windows: WebView2 (included in Windows 10 and 11).
- macOS: nothing else.

```sh
cargo run -p mdr-app --release -- examples/coffee-handbook
```

Checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

A Debian package (binary, desktop entry, icon and `.md` file association) can be built with
[cargo-deb](https://github.com/kornelski/cargo-deb): `cargo deb -p mdr-app`.

Releases are made by GitHub Actions: pushing a tag `vX.Y.Z` that matches the version in
`Cargo.toml` checks the code, builds the `.deb` (tested by installing it) and the Windows `.exe`,
and publishes them with their checksums and the notes of [CHANGELOG.md](CHANGELOG.md).

## How it is built

- `crates/mdr-core` — everything that does not need a window, fully unit-tested: Markdown rendering
  (comrak) and sanitizing (ammonia), highlighting, documents and encodings, the folder tree, search,
  settings, sticky notes, block and word diffs, reading records, wikilinks, embeds, block anchors and
  backlinks, the notes graph and its layout, task lists, flashcards, EPUB writing, git history,
  speech voices, and the English and Spanish strings.
- `crates/mdr-app` — the Dioxus desktop app: state, commands and shortcuts, file watching, the UI
  components and the handlers that serve the app's own files and the documents' local images.
- `assets/` — the stylesheet (`app.css`), the small DOM bridge (`bridge.js`, for what needs the live
  page), bundled fonts (Inter, Literata, JetBrains Mono, STIX Two Math and OpenDyslexic, all under
  the SIL Open Font License) and Mermaid (MIT).
- `examples/` — sample documents (see above); `docs/screenshots/` — the pictures of this README.
- `packaging/` — desktop entry, the app icon in every size (`packaging/icons`) and the Windows icon.
- `site/` — the web page, published on GitHub Pages at https://abelrgr.github.io/markdown-reader/.
- `.github/workflows/` — checks on every push (`ci.yml`), the release build (`release.yml`) and the
  web page (`pages.yml`).

Logic lives in Rust; JavaScript is limited to the bridge and Mermaid.

## License

MIT. See [LICENSE](LICENSE). Bundled fonts and Mermaid keep their own licenses
(`assets/fonts/*-OFL.txt`, `assets/vendor/mermaid-LICENSE.txt`).
