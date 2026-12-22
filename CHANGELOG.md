# Changelog

## 2.0.0

A rewrite from scratch in Rust with Dioxus. Markdown Reader is now a private, local place to read,
study and look after folders of Markdown, not only a viewer.

### Read

- GitHub Flavored Markdown with code highlighting, MathML formulas (STIX Two Math) and Mermaid
  diagrams in the app's colours.
- Light, dark and system themes; paper, sepia and high-contrast surfaces; focus mode.
- An image viewer that zooms towards the pointer and goes through every picture of a document.

### Come back to a document

- Reading progress for each document, "continue reading" on the start screen and returning to
  where you left off.
- What changed since you last read a document, block by block and word by word.
- Comparison with any earlier version from git.

### Annotate and study

- Sticky notes anchored to blocks or selected text, which follow their text when the file changes.
- Highlights in four colours, exportable as a summary.
- Flashcards with spaced repetition from `Question :: Answer` lines and `#card` headings.
- Reading aids (ruler, dimming, OpenDyslexic, wider spacing) and reading aloud offline.

### Connect notes

- `[[wikilinks]]` with previews and backlinks, `![[embeds]]`, links to single blocks (`^id`).
- A graph of the folder's notes, and two documents side by side.

### Manage the folder

- Folder tree, full-text search, the tasks of every note in one view with due dates, sortable
  tables, and `Ctrl K` for every file and command.

### Present and share

- Slides from `---`, HTML and PDF export (with notes in the margin), and EPUB books of a folder.
