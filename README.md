# Kyanote

**Local-first Markdown notes for the desktop.** A vault is nothing more than a folder of `.md`
files, so your notes stay readable with or without the app. No account, no proprietary database,
no mandatory cloud.

Kyanote is built in Rust on top of [Rune](https://github.com/anomalyco/rune), with a native
renderer, native Mermaid diagrams, and a keyboard-first workflow inspired by Obsidian.

> *Kyanite* (the blue mineral) + *notes* → **Kyanote**. Your notes, in crystal.

![Kyanote preview](docs/screenshots/preview.png)

## Why Kyanote

- **Your files are the database.** Notes are plain Markdown with optional YAML frontmatter.
  Attachments are ordinary files next to them.
- **Fast and quiet.** Opening a note, typing, searching, and switching tabs are all local. There
  are no save dialogs: the worker autosaves while you type.
- **A real desktop app.** Native window, native menus, native file dialogs, drag and drop, and
  global quick capture — not a browser wrapped in a tab.
- **Batteries included.** Wikilinks, backlinks, tags, a graph, daily notes, a command palette,
  tabs, split preview, PDF/HTML export, and an experimental board.
- **Yours in two languages.** English and Spanish UI, with system-language detection.

## Feature tour

<table>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/source.png" alt="Source editor with syntax highlighting, line numbers, and wrapped lines">
      <br>
      <sub><b>Source mode</b> — syntax highlighting, a line-number gutter, and soft wrapping that
      keeps every number on its real source line.</sub>
    </td>
    <td width="50%">
      <img src="docs/screenshots/table-editor.png" alt="Table editor with cell grid">
      <br>
      <sub><b>Table editor</b> — edit GFM tables as a grid of cells instead of pipe syntax.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/board.png" alt="Experimental board with cards, lines, arrows, and free drawing">
      <br>
      <sub><b>Board (experimental)</b> — cards, text, lines, arrows, shapes, and free drawing on
      an infinite grid.</sub>
    </td>
    <td width="50%">
      <img src="docs/screenshots/search.png" alt="Full-text vault search with tag results">
      <br>
      <sub><b>Vault search</b> — full-text results with excerpts, plus tags and replace-all.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/command-palette.png" alt="Command palette listing every action and shortcut">
      <br>
      <sub><b>Command palette</b> — every action, its shortcut, and fuzzy filtering.</sub>
    </td>
    <td width="50%">
      <img src="docs/screenshots/graph.png" alt="Local graph of notes and links">
      <br>
      <sub><b>Graph</b> — local and global views of how notes connect.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/link-dialog.png" alt="Insert link modal with text and URL fields">
      <br>
      <sub><b>Insert link</b> — label and URL, prefilled from the selection.</sub>
    </td>
    <td width="50%">
      <img src="docs/screenshots/image-dialog.png" alt="Insert image modal with File and URL tabs and alt text">
      <br>
      <sub><b>Insert image</b> — pick a local file or paste a URL, with alt text.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/settings.png" alt="Settings for appearance, language, editor font, line numbers, and wrapping">
      <br>
      <sub><b>Settings</b> — theme, accent, interface language, editor font, size, line numbers,
      wrapping, and readable line length.</sub>
    </td>
    <td width="50%">
      <img src="docs/screenshots/preview.png" alt="Markdown preview with sidebar, tabs, Mermaid diagram, code block, and table">
      <br>
      <sub><b>Live preview</b> — GitHub-flavored Markdown, callouts, Mermaid, task lists, and
      code blocks with a copy button.</sub>
    </td>
  </tr>
</table>

## Features

### Vaults and files

- **Multi-vault:** keep several vault folders in the sidebar, switch between them, or remove
  them from the list without touching their files. Each vault remembers its last note, pins, and
  icon colors.
- **File tree** with collapsible folders, icons, selection, and refresh. `⌘⇧E` focuses it;
  arrows navigate, Right/Left expand/collapse, Enter opens.
- **Keyboard focus:** buttons, tabs and tree rows are Tab stops with a visible accent focus ring.
- **Tabs** with independent buffers, per-tab close, reordering from the context menu, and `+`
  for a new note.
- Create, delete, **rename, and move** notes. Renaming rewrites `[[wikilinks]]` across the vault
  so links do not break.
- **Context menus** on notes, folders, boards, tags, the sidebar and the vault: create nested
  folders, open in a new tab/window, duplicate, rename (including folders), delete, copy the
  absolute/relative path or `[[wikilink]]`, search inside a folder, export a note as MD/HTML/PDF,
  show it in a local graph, view note info, and reveal/open it in the file manager. The sidebar
  menu also offers search, the command palette, daily note, expand/collapse all, **Back up now**,
  import files, a new window, and hiding the sidebar.
- **File watcher:** external edits from another editor or Git refresh the tree and links. If the
  open note changes on disk, a banner offers **Reload** without leaving the editor.
- **Trash:** deleting notes and folders moves them to a vault trash with **Restore** and **Empty
  trash** actions.
- **Version history:** the previous revision is snapshotted on save (throttled to one per minute)
  and can be restored from the note's History modal.
- **Automatic vault backups:** on the first open of the hour, notes, attachments, boards and other
  vault files are copied to `.kyanote/backups/<timestamp>/`; the last five sets are kept. Toggle
  it in Settings.
- **Attachments by drag and drop or paste:** images and files are copied into the note's folder and
  linked. Inserted, dropped, or pasted images land next to the note (not in a global `Adjuntos/`
  folder).
- **Local and remote images** in preview: `![[photo.png]]`, `![alt](path/photo.png)`, and
  `![remote](https://…)`. Remote images are fetched by the worker with a timeout and size limit.

### Writing

- Markdown editor with **autosave**, **syntax highlighting**, and three modes:
  **Source**, **Hybrid**, and **Preview**.
- **Source and Hybrid mode** with a format toolbar: bold, italic, headings, lists, quote, code,
  Mermaid, callouts, links, images, tables, separators, properties, undo/redo, and clear
  formatting. Inline formats are toggles: pressing bold twice restores the original text.
- **Hybrid mode:** each block renders as preview; click one block to edit it **in place**, with the
  same font, size, line height and indentation as the rendered block and no floating card around
  it. The same toolbar targets the active block. Inside the active block, non-active lines hide
  inline markers and keep bold/italic/code styling, while the caret line shows the raw Markdown.
  Tables open **inline** in the block as a cell grid, not in a modal or raw pipes. Every cell edit
  is written back to the Markdown immediately, so there is no Save step; the Edit table command
  switches to Hybrid and opens the same inline grid.
- **Live Preview in Source mode:** headings, bold, italic, strike, code, highlight, and wikilinks
  render inline; syntax markers hide on every line except the one with the caret. Toggle it in
  Settings.
- **Split preview:** open a live rendered pane beside the Source editor.
- **Obsidian-like table insertion:** the table command inserts a standalone 2×2 GFM table and
  places the caret in the first header cell. Tab / Shift+Tab move between cells and add a row from
  the last cell.
- **Insert modals** for links, images and notes: label/URL fields, File or URL image sources, alt
  text, native file picking, and a **Link to note** modal that searches the vault and inserts
  `[[Note]]` or `[[Note|visible text]]`. Typing `[[` keeps the inline picker.
- **Inline HTML subset** in preview and editing: `<u>text</u>` underlines and
  `<span style="color:#e06c75">text</span>` (hex or basic names) colours text. Other HTML stays
  as text.
- **Line numbers and soft wrapping are independent.** The gutter numbers logical source lines and
  leaves wrapped continuation rows blank, so both can stay on at the same time.
- **Readable line length** for long lines, and **font size on the fly** with
  `⌘/Ctrl + scroll`.
- **Two size controls in Settings:** editor text size (`10–28 pt`, also `⌘/Ctrl + scroll`) and
  interface size (`80–150%`) for the sidebar, toolbar, menus, dialogs and panels. Settings is split
  into **Appearance**, **Editor** and **General** tabs.
- **Unified undo/redo** across Source and Hybrid: undoing in Hybrid walks the document history.
- **Native Mermaid diagrams** through `rune-mermaid` (flowchart, sequence, state, class, ER,
  gantt, pie, mindmap, timeline, git graph, and more). No embedded JavaScript engine.
- **`[[wikilink]]` autocomplete** while typing: arrow keys to navigate, Enter/Tab to insert.
- **Wikilinks** with navigation, missing-note creation, and a **backlinks** panel.
- **Aliases** from frontmatter (`aliases: Home, Inicio`) resolve in wikilinks, the switcher,
  backlinks and outgoing links.
- **Block references:** `[[Note#^id]]` opens the note and jumps to the block;
  `![[Note#^id]]` renders that block inline (transclusion).
- **External links and images open in your browser.** Clicking `http(s)` or `mailto` links in
  preview uses the system opener, and external images do the same. Right-click a selection in
  preview to copy it.
- **Interactive task lists** in preview: ticking `- [ ]` updates the Markdown.
- **Code blocks** with a language picker when inserting and a copy button in preview.
- **Editor context menu** in Source and Hybrid: Cut, Copy, Paste, Select all, a Format group
  (bold, italic, strike, heading, lists, quote, inline code), insert note link/link/image/table/
  code block/rule, and JSON/properties/table editors. Preview selections also offer Copy, Search
  selection in the vault, and Create note from selection.
- **Properties/frontmatter:** a field panel and a YAML editor.
- **JSON formatter** (`⌘⇧J` / `Ctrl+Shift+J`) for the note or the selection.
- **Micro-animations** with Rune springs: hover states, sliding switches, menus, dialogs, and
  theme/accent transitions. The system **Reduce Motion** preference is respected.

### Finding things

- **Quick switcher** (`⌘O` / `Ctrl+O`) with fuzzy matching, including creating a new note by
  typing its name.
- **Find/replace in the current note** (`⌘F` / `Ctrl+F`) with match count, previous/next,
  replace one, replace all, match case, and whole word.
- **Full-text vault search** (`⌘⇧F` / `Ctrl+Shift+F`) with excerpts and `#tag` search.
- **Command palette** (`⌘P` / `Ctrl+P`) with every command and its shortcut.
- **Back/forward history** (`⌘[` / `⌘]`) and toolbar arrows.
- **Local and global graph** with clickable nodes.
- **Tags** inline in notes, with a tag panel for the current note and a global tag view with
  counts; clicking a tag searches the vault for it, right-clicking renames it everywhere.
- **Notes table (Bases preview):** filterable table over the vault with title, tags, aliases and
  modified time; clicking a row opens the note.
- **Pin** notes and folders: pinned items sort first and show a pin.
- **Per-note/folder icon colors** from the context menu, stored per vault.

### Capture, export, and boards

- **Daily note** (`⌘⇧D` / `Ctrl+Shift+D`) from `Plantillas/Diaria.md` when present.
- **Quick capture** with an opt-in global shortcut (`Ctrl+Alt+N`): type one line and it becomes a
  note under `Capturas/`.
- **Export** from the `⋯` menu: **PDF** (print layout with local images), **Markdown** (the source
  `.md`), and styled **HTML**. The same commands live in the palette.
- **Split preview:** keep another note open beside the current one while you write.
- **Board (experimental):** an Excalidraw-style canvas with cards, text, rectangles, diamonds,
  ellipses, lines, arrows, free drawing, panning, zooming, colors, opacity, and selection handles.
  The grid is infinite (it redraws around any pan), arrows snap to four anchors per shape and
  follow it when it moves, and a palette button opens stroke/background/width/style defaults that
  new shapes inherit. Freehand strokes and connectors stay unselected while their tool is active,
  so you can keep drawing; switch to Select to box and move one. Text cards support multiple lines
  and Sans/Mono/Serif families. Right-click a folder (or empty sidebar space) for **New board**;
  board files appear in the normal file tree, and right-clicking one offers **Open**, **Rename**,
  **Duplicate**, **Delete**, **Export PNG**, copy/reveal/open externally, and a new window. The
  board is saved in `Boards/board.excalidraw` by default with the standard Excalidraw envelope.
  Enable it in Settings.

### Appearance and platform

- Light, dark, and system themes; six accent colors.
- **Internationalization:** English and Spanish, detected from the system or forced in Settings.
- **System font picker** for the editor, plus text size.
- Collapsible and resizable sidebar/right panel; layout is persisted between sessions.
- Current note, last vault, theme, language, accent, font, sizes, panel widths, and visibility are
  remembered.
- Official [Lucide](https://lucide.dev) icons via `lucide-static-svg` (MIT/ISC).
- **Single instance:** launching again focuses the existing window; `--new-instance` opens
  another one.
- Window icon and `.desktop` integration on Linux (`app id` `com.kyanote.app`).

## Keyboard shortcuts

On macOS use `⌘`; on Windows/Linux use `Ctrl`.

| Shortcut | Action |
| --- | --- |
| `⌘O` / `Ctrl+O` | Quick switcher |
| `⌘F` / `Ctrl+F` | Find/replace in the note |
| `⌘⇧F` / `Ctrl+Shift+F` | Search the vault |
| `⌘P` / `Ctrl+P` | Command palette |
| `⌘N` / `Ctrl+N` | New note in a new tab |
| `⌘T` / `Ctrl+T` | New note in a new tab |
| `⌘W` / `Ctrl+W` | Close the active tab |
| `⌘S` / `Ctrl+S` | Save now |
| `⌘⇧D` / `Ctrl+Shift+D` | Daily note |
| `⌘[` / `Ctrl+[` | Back |
| `⌘]` / `Ctrl+]` | Forward |
| `⌘⇧J` / `Ctrl+Shift+J` | Format JSON |
| `⌘E` / `Ctrl+E` | Cycle Source → Hybrid → Preview |
| `⌘B` / `Ctrl+B` | Show/hide the right panel |
| `⌘⇧B` / `Ctrl+Shift+B` | Show/hide the sidebar |
| `⌘⇧E` / `Ctrl+Shift+E` | Focus the file tree (arrows navigate, Enter opens) |
| `⌘R` / `Ctrl+R` | Re-read the vault |
| `⌘,` / `Ctrl+,` | Settings |
| `⌘/Ctrl + scroll` | Editor font size |
| `Ctrl+Alt+N` | Quick capture (opt-in in Settings) |

## Install

### Linux

**AppImage (recommended for a quick try):**

```sh
./scripts/build-appimage.sh
# dist/Kyanote-x86_64.AppImage
chmod +x dist/Kyanote-x86_64.AppImage
./dist/Kyanote-x86_64.AppImage
```

**Per-user install** (binary, icon, and `.desktop` entry):

```sh
./packaging/install-linux.sh
```

This installs `kyanote` into `~/.local/bin`, the icon into the hicolor theme, and the application
entry into `~/.local/share/applications`. Use `PREFIX=/usr/local` for a system-wide install.

The entry registers Markdown files (`text/markdown`) and the `kyanote://` scheme. Double-clicking
a `.md` file opens it in the last vault when it lives there, or uses its folder as the vault root.
The protocol form is:

```text
kyanote://open?vault=/absolute/vault&note=Notes/Note.md
```

> **GNOME/Wayland and the dock icon:** GNOME does not use the window's embedded icon. It resolves
> the icon from the `.desktop` entry and may cache it for the session. If a new icon appears in
> the app grid but not in the dock, log out and back in. See
> [`packaging/README.md`](packaging/README.md) for the details.

### Windows

Build the executable and MSI from Linux:

```sh
./scripts/build-windows.sh   # dist/Kyanote.exe
./scripts/build-msi.sh       # dist/Kyanote-<version>-x64.msi
```

`build-windows.sh` uses `cargo-xwin`; the MSI build needs `msitools`/`wixl` (or set `WIXL`).
On Windows you can also run `.\scripts\build-windows.ps1`.

### macOS

There is no packaged `.app` yet. Build and run from source:

```sh
cargo run --release
```

## Build from source

Requirements: a recent Rust toolchain and the platform dependencies required by Rune/winit
(Rune is pinned to commit `45e2375`).
(GPU drivers, a C toolchain, and the usual Linux windowing libraries). For Linux packaging you
also need `appimagetool` (downloaded automatically by the script) and optionally ImageMagick.

```sh
git clone https://github.com/steverova/kyanote.git
cd kyanote
cargo build --release
```

The binary is `target/release/note-app`; the packaged name is `kyanote`.

## Development

```sh
rune dev
```

`src/view.rs` and `src/ui/**/*.rs` are hot-patched. State, signature, or module changes trigger a
rebuild and relaunch.

Useful commands:

```sh
rune check
cargo test
./scripts/test-e2e.sh
cargo clippy --all-targets
```

### Screenshots and scenes

Kyanote ships with scripted states for docs and visual checks:

```sh
cargo run -- --list-scenes
cargo run -- --snap /tmp/kyanote.png --scene demo-en --settle
cargo run -- --snap /tmp/kyanote-source.png --scene source-en --settle
```

English scenes end in `-en` (`demo-en`, `source-en`, `settings-en`, `board-en`, …). Spanish
scenes use the base name or `-es`.

Regenerate the screenshots used by this README:

```sh
./scripts/docs-screenshots.sh
```

## Testing

`src/e2e.rs` is an end-to-end suite that creates a temporary vault, runs the real worker, and
drives the actual UI with headless pointer and keyboard input. It covers editing/autosave, tabs,
the toolbar, context menus, the export menu and real Markdown/HTML/PDF export, settings, the
switcher, search, command palette, editor modes, frontmatter, tables, daily notes, the graph, and
the wrapped gutter.

The PDF test is skipped only when Chrome/Chromium, `wkhtmltopdf`, or `weasyprint` is unavailable.

## Performance

- Syntax highlighting and image scans are debounced while typing, and inactive Hybrid blocks are
  memoized.
- Autosave is debounced in both the UI and the worker, with immediate flush on tab switch, close,
  or quit.
- `.kyanote/index.json` caches note metadata by `mtime` and size; folders such as `target`,
  `dist`, `build`, `out`, `node_modules`, and dotfolders are ignored.
- `Boards/board.excalidraw` is the board document in the standard **Excalidraw JSON envelope**
  (`{ "type": "excalidraw", "version": 2, "elements": [...], "appState": {...} }`). Older
  `Boards/board.json`, bare card arrays and Kyanote's `{ version, cards }` wrapper still load.
  **Export PNG** rasterizes the board SVG natively with `resvg`, with no external tool needed.
- On a development machine, scanning **10,000 notes** takes roughly **170 ms cold** and **78 ms
  with the index cache** (`cargo test bench_scan_10k -- --ignored`).

## Architecture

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

All I/O lives on a worker thread: the UI sends commands and drains events in `poll`, so the frame
loop never touches the disk. Autosave is debounced (420 ms) inside the worker and always writes
the latest text, so typing never waits.

The editor uses `rune::TextEdit` + a multiline `text_input`; previews use `rune-kit`'s Markdown
renderer and native Mermaid. The wrapped line-number gutter asks Rune for the visual line layout
and inserts blank rows under soft wraps, keeping numbers aligned to source lines.

## Data and privacy

- No telemetry and no network calls unless you add a remote image to a note.
- No account, sync service, or proprietary format. A vault can be copied, backed up, or edited by
  any Markdown tool.
- Settings are stored with `rune::prefs::Prefs` under the app id `com.kyanote.app`. On the first
  run, settings from the old `dev.kyanote.app` id are migrated automatically.
- The vault's `.kyanote/` folder holds only rebuildable or recovery data: the index cache, trash,
  and version snapshots. Deleting it never deletes notes.
- Deleting the app does not delete your vault.

## Status

Kyanote is at **0.2.0**. The editor, vault, search, graph, export, board, and Linux packaging are
usable; the board is still marked experimental and evolves quickly.

The product plan, phases, and known trade-offs are in [`PLAN.md`](PLAN.md). Packaging details are
in [`packaging/README.md`](packaging/README.md).

## Credits

- Built with [Rune](https://github.com/anomalyco/rune).
- Icons from [Lucide](https://lucide.dev) (MIT/ISC).
- Markdown parsing via `pulldown-cmark` and `rune-kit`.
