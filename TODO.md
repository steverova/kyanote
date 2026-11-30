# Kyanote editor — implementation todo

> **Release policy:** do not bump the version or publish a release while the loop is open.
> Accumulate changes on `main`, decide the version from the finished changelog, and publish only
> after the tests and the checklist below are complete.

## P0 — One editing target for Source and Hybrid

- [x] Add `EditTarget` (`Source` / `HybridBlock`) to `State`.
- [x] Add `active_edit`, `active_edit_mut`, `active_focus_key`, `active_changed` helpers.
- [x] Route `apply_format` through the active target.
- [x] Show the format toolbar in Source and Hybrid.
- [x] Make toolbar pressed states read the active editor.
- [x] Keep Hybrid block sync and focus on the right element after a toolbar action.

## P1 — Insert link and image modals

- [x] Add `LinkDialog` state and UI with label + URL fields.
- [x] Add `ImageDialog` state and UI with File / URL tabs, alt text, and file selection.
- [x] Open dialogs from the toolbar and command palette.
- [x] Insert into the active target, replacing the current selection.
- [x] Validate empty URLs and keep the dialog open on error.
- [x] Close on Escape and on backdrop click.
- [x] Add ES/EN strings.

## P2 — Attachments next to the note

- [x] Pass the note's parent folder through `Command::ImportFiles`.
- [x] Copy dropped/pasted files into the note folder instead of `Adjuntos/`.
- [x] Handle name collisions (`photo 2.png`).
- [x] Keep existing in-vault files in place.
- [x] Insert imported images through the active target.
- [x] Add local image import for the image dialog.
- [x] Paste clipboard images into the note folder.

## P3 — Obsidian-like table insertion

- [x] Insert a clean 2×2 table as its own block.
- [x] Leave the caret in the first header cell.
- [x] Separate the table from surrounding paragraphs with blank lines.
- [x] Replace a selection correctly.
- [x] Keep the cell-grid editor in sync.
- [x] Tab / Shift+Tab move between cells; Tab from the last cell adds a row.
- [ ] Next: inline table editing in Live Preview (not just the grid modal).

## P4 — Tests and docs

- [x] Unit tests for link/image/table insertion.
- [x] E2E: toolbar in Hybrid, link modal, image URL modal, local image import, table insertion.
- [x] E2E: in-note find/replace.
- [x] Update README feature notes.
- [x] Regenerate README screenshots, including the new link/image modals.
- [x] Run `cargo fmt`, `cargo test`, `cargo clippy --all-targets`.

## P5 — Editor pass 2

- [x] In-note find/replace with match count, next/prev, replace one, replace all.
- [x] Keep per-block Hybrid carets when switching blocks.
- [x] Confirm Hybrid edits replace only the block range.
- [ ] Add a language picker for fenced code blocks.
- [x] Inline table editing in Live Preview.
- [x] Split preview (Source + rendered pane) for real-time reading.
- [x] Unified undo history between Source and Hybrid.

## P6 — Requested for the next pass

- [x] Inline table editing in Hybrid/Live Preview (replace the modal for tables).
- [x] Split preview: Source + rendered pane of the current note.
- [x] Unified undo/redo between Source and Hybrid.
