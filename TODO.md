# Kyanote completion loop

> **Release policy:** v0.1.0 is the base release. Bump, push, tag and release only when the user asks.
> Work locally and keep this checklist current.

## P0 — Editor core

- [x] Toolbar in Source and Hybrid, targeting the active block.
- [x] Link and image insert modals.
- [x] Images next to the note (insert, drop, paste).
- [x] Inline tables in Hybrid.
- [x] Obsidian-style table insertion and Tab navigation.
- [x] Find/replace in the note.
- [x] Live split preview beside Source.
- [x] Unified undo/redo across Source and Hybrid.
- [x] Per-block caret memory in Hybrid.
- [x] Smart Enter for lists and blockquotes.
- [x] Inline Markdown marks in Hybrid (bold, italic, strike, code, headings).
- [x] Code-block language picker and fence styling.
- [x] Find/replace options: match case and whole word.
- [ ] Link autocomplete for Markdown links, broken-link check.
- [ ] Image resize/caption/replace controls.
- [x] Session restore: scroll and caret per tab.
- [ ] Tabs: drag to reorder and move into split panes.
- [x] External-change conflict banner.
- [x] Hybrid live preview: active line raw, other lines hide inline syntax and keep styling.
- [x] Source-mode Live Preview: markers hide off the caret line, headings and inline styles render.

## P1 — Data trust

- [x] Trash/recycle bin with restore and empty.
- [x] Local version history / file recovery.
- [x] Automatic vault backups (hourly, five rotating copies of notes, attachments and boards).
- [x] Bulk replace and tag rename snapshot the old note before writing.
- [x] Note embeds skip frontmatter.
- [x] Conflict resolution when a file changes on disk.
- [x] Persistent index for large vaults.
- [x] Ignore folders (`.git`, `node_modules`, `target`).
- [ ] Per-note error handling without failing the vault.
- [ ] Full-vault import/export.

## P2 — Knowledge management

- [x] Bases preview: filterable notes table over the index.
- [ ] Bases files with custom columns and list/gallery/board views.
- [x] Block references (`[[Note#^id]]`) and block transclusion (`![[Note#^id]]`).
- [x] Note/heading embeds (`![[Note]]`, `![[Note#Heading]]`).
- [x] Aliases in frontmatter.
- [ ] Backlinks with context and unlinked mentions.
- [x] Global tag view with counts and click-to-search.
- [x] Rename a tag across the vault from the tag context menu.
- [ ] Templates with variables and folder rules.
- [ ] Weekly/monthly notes and calendar.
- [x] Graph filters by note title, path or tag.
- [ ] Editable callouts and custom callout types.
- [ ] Footnotes and math/LaTeX.
- [ ] Stable canvas format and embeds.
- [ ] Comments (`%%...%%`).

## P3 — Platform and distribution

- [ ] macOS `.app` bundle and notarization.
- [ ] Auto-update.
- [ ] Flatpak/deb/rpm packages.
- [x] `.md` file association and double-click open.
- [x] `kyanote://` protocol handler.
- [ ] Real multi-window support.
- [ ] Tray icon and quick capture.
- [ ] Native menus.
- [ ] Windows code signing.
- [ ] Optional Git/WebDAV/S3 sync.
- [ ] Obsidian/Notion import.
- [ ] Static-site export.
- [ ] Spellcheck.

## P4 — Quality

- [x] Memoize inactive Hybrid blocks so typing only rebuilds the active one.
- [ ] Virtualize Hybrid blocks for huge notes.
- [x] Debounced syntax highlighting and image scans while typing.
- [x] Persistent index for fast rescans.
- [x] UI-side autosave debounce with flush on tab switch/close/quit.
- [x] Image cache trimmed when it grows past the current note.
- [x] Benchmarks for a 10k-note vault (`cold ~170 ms, cached ~78 ms`).
- [ ] Golden screenshot tests per mode.
- [x] Accessibility labels on text fields and table cells.
- [x] Tree items and tabs expose roles, labels and expanded state.
- [x] Switches, hybrid blocks, board shapes and link popup have names.
- [x] All role=button elements are Tab stops with a global accent focus ring.
- [x] File tree keyboard navigation (`⌘⇧E`, arrows, Enter, Escape).
- [ ] Accessibility audit and keyboard navigation pass.
- [ ] More UI languages.
- [ ] Configurable keyboard shortcuts.
- [ ] Slash menu.
- [ ] Focus/typewriter/zen modes.

## Current local, unpushed work

- [x] Recursive folder deletion and descendant tab cleanup.
- [x] Trash with restore/empty, next to the note.
- [x] External-change banner with Reload/Dismiss.
- [x] List continuation on Enter.
- [x] Inline Hybrid marks + sans/line-height pass.
- [x] Code-block language modal.
- [x] Find match-case and whole-word toggles.
- [x] Persistent `.kyanote/index.json` cache with mtime+size invalidation.
- [x] Local version history snapshots with restore.
- [x] External links/images open in the system browser; preview selection context menu.
- [x] Debounced highlighting/images and accessibility labels.
- [x] UI autosave debounce, safe flush points, and image cache trimming.
- [x] Scroll position restored per tab (caret was already kept in the parked buffer).
- [x] Inactive Hybrid blocks memoized by content/theme/image readiness.
- [x] Keyboard tree navigation, focusable buttons and a global focus ring.
- [x] Hybrid live-preview markers: active line raw, other lines hide inline syntax.
- [x] Frontmatter aliases in wikilinks, switcher, backlinks and outgoing links.
- [x] `.md` double-click open and `kyanote://` protocol parsing.
- [x] Global tag view with counts and click-to-search.
- [x] Editor Cut/Copy/Paste/Select-all menu in Source and Hybrid.
- [x] Board infinite grid, properties button, persistent stroke defaults and shape connectors.
- [x] Board duplicate remaps connector bindings; block refs open and jump to their block.
- [x] Bases preview: filterable notes table.
- [x] Block transclusion, block-ref jumps, and app id migrated to `com.kyanote.app`.
- [x] Note and heading embeds; whole-note embeds skip frontmatter.
- [x] Source-mode Live Preview toggle and tag rename across the vault.
- [x] Automatic backups of notes, attachments and boards; bulk writes snapshot history.
- [x] Graph filter and live board connectors.
- [x] Interface size setting (80–150%) and inline Hybrid editing without a floating card.
- [x] Settings split into Appearance, Editor and General tabs.
- [x] Inline table editing with live write-through; the table modal is gone.
- [x] Link-to-note modal and a safe HTML subset for underline and text colour.
- [x] Board: free drawing and connectors stay unselected, text cards wrap and pick Sans/Mono/Serif.
- [x] Board saved as `Boards/board.excalidraw`; legacy `board.json` migrates on open.
- [x] Board file now uses the Excalidraw JSON envelope; PNG export is native `resvg`.
- [x] New board is created in the current note's folder and remembers the last board file.
- [x] Board files appear in the normal file tree anywhere in the vault.
- [x] Right-click a folder or empty sidebar to create a board there; right-click a board to rename/delete.
- [x] Board text size/font changes commit the inline editor instead of panicking.
- [x] Rune updated to commit `45e2375`.
- [x] 155 tests passing; `fmt` and `clippy` clean.
- [x] Recursive folder creation; empty folders appear in the tree and can parent more folders.
- [x] Folder context menu: rename, copy relative path, open in file manager, scoped search.
- [x] Note menu: copy wikilink, duplicate, note info, local graph, per-note export, open externally.
- [x] Board menu: duplicate, export PNG, copy/reveal/open externally, new window.
- [x] Sidebar menu: expand/collapse all, back up now, import files, search, palette, daily note, new window.
- [x] Editor menu: format group, insert blocks, JSON/properties/table tools; selection search/create note.
- [x] Shortcut hints in menus; disabled tab-move items instead of hidden.
- [x] 168 tests passing; `fmt` and `clippy` clean.
