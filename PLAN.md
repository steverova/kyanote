# Kyanote — product and engineering plan

> **Kyanote** = *Kyanite* (the blue mineral) + *notes*.
> Your notes, in crystal. A local-first Obsidian alternative built on Rune.

---

## 1. Concept

A personal notes editor where **the vault is an ordinary folder of `.md` files**. No account, no
proprietary database, and no mandatory cloud. Kyanote only reads, indexes, and edits files that
already belong to you.

Non-negotiable principles:

1. **Local-first:** delete Kyanote and your notes are still there, readable in any editor.
2. **Plain Markdown:** `.md` + optional YAML frontmatter + ordinary attachments.
3. **Keyboard-first:** open, search, and navigate without touching the mouse.
4. **Fast:** open a note in < 100 ms, keystroke latency < 16 ms, a 10,000-note vault stays usable.
5. **Quiet:** save automatically, with no dialogs or interruptions.

---

## 2. Current status

**Version 0.6.8.** The core product is usable: vaults, editing, search, links, graph, export,
settings, block transclusion, automatic backups, the board, Linux packaging, and Windows builds.
The board is experimental and changes quickly.

Shipped and exercised by tests:

- Vault folder picker, recent vaults, multi-vault, remembered last note.
- File tree with collapsible folders, pinning, icon colors, selection, and refresh.
- Tabs with independent buffers, close, reorder from the context menu, and split preview.
- Create, delete, rename, and move notes; wikilinks are rewritten when files move.
- Markdown editor with autosave, syntax highlighting, and Source / Hybrid / Preview modes.
- Source and Hybrid toolbar with inline-format toggles and block formats; toolbar actions target
  the active Hybrid block.
- Hybrid block editing and inline cell-grid table editing.
- Live split preview beside Source.
- Unified undo/redo across Source and Hybrid.
- Link/image insert modals, alt text, native file picking, and images copied next to the note.
- Obsidian-style table insertion (standalone 2×2 block, caret in the first cell, Tab navigation).
- Line numbers and soft wrapping independently, with the gutter following wrapped lines.
- Wikilinks, autocomplete, backlinks, tags, and local/global graph.
- Full-text search, quick switcher, command palette, back/forward history, daily notes.
- In-note find/replace with match count, next/previous, replace one, and replace all.
- Quick capture through an opt-in global shortcut.
- Properties/frontmatter UI, JSON formatter, attachments, local and remote images.
- Native Mermaid diagrams, interactive task lists, copyable code blocks.
- Export to Markdown, HTML, and PDF.
- Light/dark/system themes, six accents, system font picker, text size.
- English and Spanish UI with system-language detection.
- File watcher, single-instance behavior, Linux `.desktop`/icon integration.
- Trash with restore/empty and an external-change reload banner.
- Local note history snapshots with restore.
- Persistent `.kyanote/index.json` cache for fast rescans.
- Code-block language picker and find match-case/whole-word options.
- Experimental board: cards, text, shapes, lines, arrows, free drawing, pan, zoom, selection.

---

## 3. Roadmap

### Next

- [ ] Local version history / file recovery.
- [ ] Persist scroll position per tab (currently layout and note are persisted, scroll is not).
- [ ] Drag tabs to reorder and drag them into split panes.
- [ ] Bases-style queries over properties.
- [ ] Optional Git-based sync (not a hosted service).
- [ ] macOS `.app` bundle and notarization.
- [ ] Finish the board interaction model and document its file format.

### Later / exploratory

- [ ] Inline live preview (WYSIWYG) inside the editor.
- [ ] More graph layouts and filters.
- [ ] Saved searches and vault-wide property views.
- [ ] Plugin API (internal commands first; no third-party marketplace yet).

### Out of scope for now

- Third-party plugins and a community store.
- Real-time collaboration.
- A mobile app.
- A proprietary cloud sync service.

---

## 4. Experience and layout

```
┌────────────────────────────────────────────────────────────────┐
│ Kyanote        ⌘O Search   ⌘P Commands              ─  □  ✕   │
├───────────────┬────────────────────────────────┬───────────────┤
│ 🔍 Search     │  Idea.md                ● Saved │ Backlinks  │
│ ▾ Notes       │                                 │ • Daily    │
│   • Idea      │  # Idea                         │ • Project  │
│   • Daily     │                                 │            │
│ ▸ Attachments │  Text with [[another note]]…    │ Outline    │
│               │                                 │ 1. Intro   │
├───────────────┴────────────────────────────────┴───────────────┤
│ 1,234 words · Markdown · UTF-8                                 │
└────────────────────────────────────────────────────────────────┘
```

- **Left:** search, vault tree, tags.
- **Center:** tabs + editor/preview, or the board.
- **Right:** backlinks, outgoing links, outline, properties.
- **Overlays:** quick switcher, command palette, context menus, link picker, dialogs.
- Side panels are collapsible/resizable; the layout is remembered.
- Brand: cyan/kyanite accent, “Kyanote” wordmark, faceted-crystal icon.
- The UI is bilingual (English/Spanish) and follows the system language by default.

---

## 5. Data model

```
MyVault/
├── Notes/
│   ├── Idea.md
│   └── Daily/
│       └── 2026-11-28.md
├── Projects/
│   └── Kyanote.md
└── Attachments/
    └── photo.png
```

- **Note identity:** path relative to the vault root.
- **Format:** Markdown + optional YAML frontmatter.
- **Wikilink resolution:** by filename (case-insensitive), then by path. Ambiguity shows a
  picker; a missing target offers to create the note.
- **In-memory index per note:** title, path, mtime, tags, outgoing links, headings, size, excerpt.
  Rebuilt on scan; there is no required on-disk database.
- **Atomic writes:** temporary file + rename, never a half-written note.
- **Settings** live in `rune::prefs::Prefs` keyed by the app id `com.kyanote.app`, outside the
  vault. The vault folder contains only notes and attachments.
- Deleting any app metadata does not lose notes.

---

## 6. Architecture on Rune

```
src/
├── main.rs        AppSpec, global shortcuts, single-instance wiring
├── e2e.rs         end-to-end tests with a temporary vault and headless UI
├── motion.rs      shared springs and micro-animation transitions
├── state.rs       state, actions, preferences, tree, fuzzy search, scenes
├── format.rs      Markdown formatting actions for the toolbar
├── i18n.rs        ES/EN catalogs and system-language detection
├── theme.rs       Kyanote palette and accents
├── icons.rs       Lucide icon catalog mapped to Rune
├── vault.rs       disk worker, index, autosave, search, watcher
├── wikilink.rs    [[links]], callouts, and backlinks
├── view.rs        root composition
└── ui/            sidebar, tabs/editor, panel, context menu, dialogs,
                   font picker, switcher, settings, welcome, board
```

Technical decisions:

- **I/O stays off the frame loop:** a worker thread receives commands (`Scan`, `Read`, `Write`,
  `Rename`, `Delete`, …) over a channel and returns events. The UI only applies state through
  `AppHandle::update` / `Tx`.
- **File watcher** (`notify`) with debounce for external changes; echoes of our own writes are
  ignored.
- **Autosave** is debounced (~420 ms) in the worker and always writes the latest revision, so
  typing never blocks.
- **Editor:** `rune::TextEdit` plus the multiline `text_input` element. Syntax highlighting uses
  the Markdown lexer in `rune-kit::syntax` (Pierre’s Highlights) applied as color marks.
- **Preview:** `rune_kit::Markdown` with GFM tables, task lists, code blocks, callouts, and
  native Mermaid.
- **Tree:** `rune_kit::{Tree, TreeModel, FileTree}` (virtualized).
- **Search:** `rune_kit` search for the switcher plus an in-memory content index.
- **Settings:** `rune::prefs::Prefs`.
- **Folder picker:** `Tx::open_folder` with the `native-file-dialog` feature.
- **Theme:** a custom OKLCH palette over `tok`, with a `Kit` for `rune-kit` components.
- **Packaging:** AppImage, per-user Linux install, Windows `.exe`/MSI. macOS is source-only for
  now.

Dependencies of note: `rune` and `rune-kit` (same git revision), `serde`/`serde_json`, `notify`,
`pulldown-cmark`, `lucide-static-svg`, `sys-locale`.

---

## 7. Execution phases

| Phase | Deliverable | Size | Status |
|------|-------------|------|--------|
| 0 | Skeleton: modules, “Open vault” screen, three-column layout, theme | S | ✅ |
| 1 | Vault scan + tree + open note + editor + autosave | M | ✅ |
| 2 | Markdown preview + wikilinks + backlinks | M | ✅ |
| 3 | Quick switcher + full-text search + tags | M | ✅ |
| 4 | Tabs/splits + history + command palette + daily notes | L | ✅ (split preview shipped) |
| 5 | Graph + properties + attachments + export | L | ✅ (PDF/HTML/Markdown) |
| 6 | Board, multi-vault, Git sync, packaging | L | ◐ board experimental; multi-vault and Linux/Windows packaging done |

Every phase ends with `cargo test`, `rune check`, a `--snap` of the new screen, and a manual pass
over a sample vault of ~50 notes.

---

## 8. Quality and performance

- **Unit tests:** link resolution, tag/frontmatter parsing, index, fuzzy match, formatting.
- **Rune runtime tests:** clicking the tree opens a note, editing triggers save, backlinks update.
- **End-to-end tests:** real worker + temporary vault + headless pointer/keyboard input.
- **Snapshots:** `cargo run -- --snap` for key screens, light and dark, English and Spanish.
- **Budgets:** startup < 300 ms, open note < 100 ms, keystroke < 16 ms, scan of 10k notes < 1 s,
  search < 50 ms.
- **No I/O or `stat` on the UI thread**; caches are bounded by entries and bytes.

---

## 9. Risks and known debt

1. **Inline live preview (WYSIWYG)** is the most expensive editor feature. Source + preview and
   the block-based Hybrid mode cover most use cases meanwhile.
2. **Syntax highlighting** depends on Rune’s span capabilities; it is isolated so it can improve
   without blocking the core editor.
3. **Watcher vs autosave:** possible loops are handled with debounce and mtime/hash checks.
4. **Ambiguous links** with duplicate filenames: explicit resolution policy + picker.
5. **Scope creep:** canvas, plugins, and sync are tempting; the board is intentionally marked
   experimental.
6. **Non-UTF-8 paths and permissions:** errors are reported per note; the whole vault must never
   fail because of one bad file.
7. **Gutter layout:** the wrapped gutter asks Rune for visual line positions after layout. It is
   correct but does O(lines) work when the editor is resized or re-wrapped; optimize if large
   vaults show a cost.

---

## 10. Decisions taken

- ✅ A real folder on disk: a tree of `.md` files, no internal database.
- ✅ Source editor + preview + block Hybrid mode; inline live preview comes later.
- ✅ Desktop first (Rune leaves room for a web build later).
- ✅ Name Kyanote and a cyan/kyanite palette.
- ✅ Bilingual ES/EN from day one, with system-language detection.
- ✅ Mermaid through Rune’s native renderer (`rune-mermaid`); no JavaScript engine in the app.
- ✅ Tests drive the real UI through Rune’s headless runtime.
- ✅ Screenshots are generated from named scenes (`--scene …-en`) so documentation stays
  reproducible.
