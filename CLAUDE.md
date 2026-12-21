# Markdown Reader 2

Desktop Markdown reader written in Rust with Dioxus 0.7 (desktop renderer, system webview).

## Commands

- `cargo run -p mdr-app -- <file-or-folder>` — run the app
- `cargo test --workspace` — unit tests (core and app)
- `cargo clippy --workspace --all-targets -- -D warnings` — lints
- `cargo fmt --all` — formatting

## Structure

- `crates/mdr-core` — logic with no UI: `render` (comrak → AST rewrites → HTML → ammonia), `highlight`
  (syntect, CSS classes `hl-*`), `document`, `tree`, `search`, `settings`, `i18n`, `fuzzy`, `export`,
  `localurl`, `notes` (sticky notes on blocks: fingerprints, `place`, `reconcile`; stored in
  `notes.json`). Blocks are the elements the HTML marks with `data-sourcepos` (`Rendered::blocks`).
- `crates/mdr-app` — `state.rs` (signals and actions), `commands.rs` (every command and shortcut),
  `bridge.rs` + `assets/bridge.js` (DOM-only work: links, scroll, find highlights, Mermaid, placing
  notes beside their blocks, pins, the "+" and selection bar that add notes),
  `watch.rs` (notify), `notes.rs` (placing notes, note actions, debounced saving), `system_theme.rs`,
  `assets.rs` (embedded files, `/app/*` and `/local/*` handlers), `ui/`.
- `assets/app.css` — every style; design tokens are CSS variables on `.app`.

## Rules

- All UI text goes through `mdr_core::T` (`app.t(T::…)`); add both English and Spanish.
- The only HTML injected with `dangerous_inner_html` is the sanitized document in `ui/viewer.rs`
  (plus the fixed icon shapes in `ui/icons.rs`).
- JavaScript is limited to `assets/bridge.js` and the bundled Mermaid; keep logic in Rust.
- Background work uses `spawn_forever` (tasks spawned in a component die with it) and
  `tokio::task::spawn_blocking` for file and render work.
- Do not hold a signal's `peek()`/`read()` guard while writing to the same signal (it panics).
- Text boxes use `initial_value`, not `value`: writing the value back on every keystroke drops
  characters when typing fast. To change a box's text from code, remount it (see `Find::revision`).
- Shortcuts must be listed both in `commands::SHORTCUTS` and in `HANDLED` in `bridge.js` (a test checks it).
- The design source is the Claude Design canvas at https://claude.ai/artifact/33ekfCEWm6LTJteBjSpBQu.
