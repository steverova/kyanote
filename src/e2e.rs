//! End-to-end tests: a real `State`, a real vault worker, a temporary vault on disk, and the
//! actual view wired into Rune's headless `Runtime`. Every test drives the UI through the same
//! pointer and keyboard entry points a window uses.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use rune::{Env, Key, KeyEvent, Mods, Runtime};

use crate::format::{self, Format};
use crate::i18n::Lang;
use crate::state::{self, MenuTarget, Mode, State, ThemeSetting};
use crate::view;

struct E2e {
    rt: Option<Runtime<State>>,
    dir: PathBuf,
    out: Vec<PathBuf>,
    clipboard: rune::clipboard::MemoryClipboard,
    _lock: std::sync::MutexGuard<'static, ()>,
}

static E2E_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

impl E2e {
    fn new(name: &str, files: &[(&str, &str)]) -> E2e {
        let lock = E2E_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let dir = std::env::temp_dir().join(format!("kyanote-e2e-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for (path, text) in files {
            let full = dir.join(path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(full, text).unwrap();
        }

        let mut s = state::init();
        s.io.spawn(Arc::new(|| {}));
        s.open_vault(dir.clone());
        let mut rt = Runtime::new(
            s,
            view::view,
            (1180.0, 760.0),
            Env {
                system_dark: true,
                scale: 2.0,
            },
        );
        rt.poll = Some(state::poll);
        rt.on_key = Some(state::on_key);
        let clipboard = rune::clipboard::memory();
        rt.use_clipboard(&clipboard);
        rt.frame(0.0);

        let mut app = E2e {
            rt: Some(rt),
            dir,
            out: Vec::new(),
            clipboard,
            _lock: lock,
        };
        assert!(app.wait(|s| s.root.is_some()), "the vault opens");
        app
    }

    fn rt(&mut self) -> &mut Runtime<State> {
        self.rt.as_mut().expect("runtime")
    }

    fn state(&self) -> &State {
        &self.rt.as_ref().expect("runtime").state
    }

    fn state_mut(&mut self) -> &mut State {
        &mut self.rt.as_mut().expect("runtime").state
    }

    fn card_key(&self, index: usize) -> String {
        format!("board-card-{}", self.state().board_cards[index].id)
    }

    fn handle_key(&self, index: usize, corner: u8) -> String {
        format!(
            "board-handle-{}-{corner}",
            self.state().board_cards[index].id
        )
    }

    fn dir(&self) -> &Path {
        &self.dir
    }

    /// A clean directory outside the vault, so the file watcher does not race an export.
    fn out_dir(&mut self, name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("kyanote-e2e-out-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        self.out.push(dir.clone());
        dir
    }

    fn point_key(&self, index: usize, point: usize) -> String {
        format!("board-point-{}-{point}", self.state().board_cards[index].id)
    }

    fn frame(&mut self) {
        self.rt().frame(0.0);
    }

    fn refresh(&mut self) {
        self.rt().invalidate();
        self.frame();
    }

    fn wait(&mut self, mut ready: impl FnMut(&State) -> bool) -> bool {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(15) {
            self.rt().frame(0.01);
            if ready(self.state()) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(8));
        }
        false
    }

    fn click(&mut self, key: &str) {
        let (x, y) = self
            .rt()
            .find(key)
            .unwrap_or_else(|| panic!("missing element {key:?}"));
        let rt = self.rt();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
    }

    fn click_at(&mut self, x: f32, y: f32) {
        let rt = self.rt();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
    }

    fn drag(&mut self, from: (f32, f32), to: (f32, f32)) {
        let rt = self.rt();
        rt.pointer_move(from.0, from.1);
        rt.pointer_down(from.0, from.1);
        rt.pointer_move((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
        rt.pointer_move(to.0, to.1);
        rt.pointer_up(to.0, to.1);
        rt.frame(0.0);
    }

    fn right_click_at(&mut self, x: f32, y: f32) {
        let rt = self.rt();
        rt.secondary_down(x, y);
        rt.secondary_up(x, y);
        rt.frame(0.0);
    }

    fn right_click(&mut self, key: &str) {
        let (x, y) = self
            .rt()
            .find(key)
            .unwrap_or_else(|| panic!("missing element {key:?}"));
        let rt = self.rt();
        rt.secondary_down(x, y);
        rt.secondary_up(x, y);
        rt.frame(0.0);
    }

    fn key(&mut self, key: KeyEvent) {
        self.rt().key(key);
        self.frame();
    }

    fn key_down(&mut self, key: Key) {
        self.rt().key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        self.frame();
    }

    fn key_up(&mut self, key: Key) {
        self.rt().key_up(KeyEvent {
            key,
            mods: Mods::default(),
        });
        self.frame();
    }

    fn type_text(&mut self, text: &str) {
        self.key(KeyEvent {
            key: Key::Text(text.into()),
            mods: Mods::default(),
        });
    }

    fn command(&mut self, c: char) {
        self.key(KeyEvent {
            key: Key::Command(c),
            mods: Mods::default(),
        });
    }

    fn command_shift(&mut self, c: char) {
        self.key(KeyEvent {
            key: Key::Command(c),
            mods: Mods {
                shift: true,
                ..Mods::default()
            },
        });
    }

    fn open_note(&mut self, path: &str) {
        self.click(&format!("row-{path}"));
        assert!(
            self.wait(|s| s.current.as_deref() == Some(path) && !s.loading),
            "note {path:?} opens"
        );
    }

    fn source_mode(&mut self) {
        self.state_mut().set_mode(Mode::Source);
        self.refresh();
    }
}

impl Drop for E2e {
    fn drop(&mut self) {
        drop(self.rt.take());
        let _ = fs::remove_dir_all(&self.dir);
        for dir in &self.out {
            let _ = fs::remove_dir_all(dir);
        }
    }
}

#[test]
fn e2e_edit_types_and_autosaves_to_disk() {
    let mut app = E2e::new("edit", &[("Nota.md", "# Hola\n")]);
    app.open_note("Nota.md");
    app.source_mode();

    let len = app.state().editor.text.len();
    app.state_mut().editor.set_caret(len);
    app.refresh();
    app.click("editor");
    app.type_text(" mundo");

    assert!(app.state().editor.text.contains("mundo"));
    assert!(app.wait(|s| !s.dirty), "the worker saves the note");
    let saved = fs::read_to_string(app.dir().join("Nota.md")).unwrap();
    assert!(saved.contains("mundo"), "the edit is on disk: {saved:?}");
}

#[test]
fn e2e_tabs_open_switch_close_and_create() {
    let mut app = E2e::new("tabs", &[("A.md", "# A\n"), ("B.md", "# B\n")]);
    app.open_note("A.md");

    app.right_click("row-B.md");
    app.click("ctx-new-tab");
    assert!(
        app.wait(|s| s.tabs.len() == 2 && s.current.as_deref() == Some("B.md")),
        "B opens in a second tab"
    );

    app.click("tab-0");
    assert!(
        app.wait(|s| s.current.as_deref() == Some("A.md")),
        "clicking a tab restores its buffer"
    );
    assert_eq!(app.state().editor.text, "# A\n");

    app.click("tab-close");
    assert!(
        app.wait(|s| s.tabs.len() == 1 && s.current.as_deref() == Some("B.md")),
        "closing the active tab activates the next one"
    );

    app.click("new-tab");
    assert!(
        app.wait(|s| s.tabs.len() == 2),
        "the + button creates and opens a note"
    );
    assert!(app.state().current.is_some());
}

#[test]
fn e2e_toolbar_formatting_toggles_and_reports_active() {
    let mut app = E2e::new("toolbar", &[("Nota.md", "# Hola\n\nTexto de prueba\n")]);
    app.open_note("Nota.md");
    app.source_mode();

    let len = app.state().editor.text.len();
    app.state_mut().editor.set_selection(0, len);
    app.refresh();

    app.click("bold");
    let wrapped = app.state().editor.text.clone();
    assert!(
        wrapped.starts_with("**") && wrapped.ends_with("**"),
        "{wrapped:?}"
    );
    assert!(format::active(&app.state().editor, Format::Bold));

    app.click("bold");
    assert_eq!(app.state().editor.text, "# Hola\n\nTexto de prueba\n");
    assert!(!format::active(&app.state().editor, Format::Bold));

    let body = app
        .state()
        .editor
        .text
        .find("Texto")
        .expect("the body line is present");
    app.state_mut().editor.set_caret(body);
    app.refresh();
    app.click("h2");
    assert!(app.state().editor.text.contains("## Texto"));
    assert!(format::active(&app.state().editor, Format::Heading2));
    app.click("h2");
    assert_eq!(app.state().editor.text, "# Hola\n\nTexto de prueba\n");
}

#[test]
fn e2e_context_menu_closes_outside_and_the_actions_menu_exports() {
    let mut app = E2e::new("menu", &[("Nota.md", "# Hola\n")]);
    app.open_note("Nota.md");

    app.right_click("row-Nota.md");
    assert!(
        app.state().menu.is_some(),
        "right click opens the note menu"
    );
    app.click_at(40.0, 500.0);
    assert!(app.state().menu.is_none(), "an outside click dismisses it");

    app.click("note-actions");
    assert!(matches!(
        app.state().menu.as_ref().map(|m| &m.target),
        Some(MenuTarget::Actions)
    ));
    for key in ["ctx-export-pdf", "ctx-export-md", "ctx-export-html"] {
        assert!(app.rt().find(key).is_some(), "{key} is in the menu");
    }
    app.click_at(40.0, 500.0);
    assert!(app.state().menu.is_none());
}

#[test]
fn e2e_export_markdown_and_html_write_real_files() {
    let mut app = E2e::new("export", &[("Nota.md", "# Hola\n\nCuerpo de la nota.\n")]);
    app.open_note("Nota.md");
    let source = app.state().editor.text.clone();
    let out = app.out_dir("export");
    let md = out.join("salida.md");
    let html = out.join("salida.html");
    let _ = fs::remove_file(&md);
    let _ = fs::remove_file(&html);

    app.click("note-actions");
    app.click("ctx-export-md");
    app.frame();
    let md_name = {
        let (kind, options) = app.rt().file_dialog().expect("Markdown save dialog");
        assert_eq!(kind, rune::FileDialogKind::Save);
        options.file_name.clone().unwrap()
    };
    assert_eq!(md_name, "Nota.md");
    app.rt().resolve_file_dialog(Some(md.clone())).unwrap();
    assert!(
        app.wait(|_| md.exists()),
        "the Markdown export reaches disk: {:?}",
        app.state().error
    );
    assert_eq!(fs::read_to_string(&md).unwrap(), source);

    app.click("note-actions");
    app.click("ctx-export-html");
    app.frame();
    let html_name = {
        let (kind, options) = app.rt().file_dialog().expect("HTML save dialog");
        assert_eq!(kind, rune::FileDialogKind::Save);
        options.file_name.clone().unwrap()
    };
    assert_eq!(html_name, "Nota.html");
    app.rt().resolve_file_dialog(Some(html.clone())).unwrap();
    assert!(
        app.wait(|_| html.exists()),
        "the HTML export reaches disk: {:?}",
        app.state().error
    );
    let exported = fs::read_to_string(&html).unwrap();
    assert!(exported.contains("<article>"));
    assert!(exported.contains("@media print"));
    assert!(exported.contains("Cuerpo de la nota."));
}

#[test]
fn e2e_export_pdf_produces_a_pdf() {
    if !crate::vault::pdf_engine_available() {
        eprintln!("skipping PDF E2E: no Chrome/Chromium/wkhtmltopdf/weasyprint installed");
        return;
    }
    let mut app = E2e::new("pdf", &[("Nota.md", "# Hola\n\nCuerpo de la nota.\n")]);
    app.open_note("Nota.md");
    let out = app.out_dir("pdf");
    let pdf = out.join("salida.pdf");
    let _ = fs::remove_file(&pdf);

    app.click("note-actions");
    app.click("ctx-export-pdf");
    app.frame();
    let name = {
        let (kind, options) = app.rt().file_dialog().expect("PDF save dialog");
        assert_eq!(kind, rune::FileDialogKind::Save);
        options.file_name.clone().unwrap()
    };
    assert_eq!(name, "Nota.pdf");
    app.rt().resolve_file_dialog(Some(pdf.clone())).unwrap();

    let ok = app.wait(|s| {
        (pdf.exists() && fs::metadata(&pdf).map(|m| m.len() > 100).unwrap_or(false))
            || s.error.is_some()
    });
    assert!(ok, "the PDF export finishes");
    assert_eq!(app.state().error, None, "the PDF engine succeeded");
    let bytes = fs::read(&pdf).expect("the PDF exists");
    assert!(bytes.starts_with(b"%PDF"), "the file is a PDF");
}

#[test]
fn e2e_tag_rename_updates_notes() {
    let mut app = E2e::new(
        "tag-rename",
        &[
            ("A.md", "---\ntags: [uno]\n---\n# A\n\n#uno\n"),
            ("B.md", "# B\n\n#uno y #dos\n"),
        ],
    );
    app.state_mut()
        .set_sidebar_view(crate::state::SidebarView::Tags);
    app.refresh();
    let (x, y) = app.rt().find("tag-view-uno").expect("tag row");
    app.right_click_at(x, y);
    assert!(matches!(
        app.state().menu.as_ref().map(|menu| &menu.target),
        Some(crate::state::MenuTarget::Tag(tag)) if tag == "uno"
    ));
    app.click("ctx-tag-rename");
    app.refresh();
    assert!(app.state().tag_rename.is_some());
    app.state_mut()
        .tag_rename
        .as_mut()
        .expect("tag rename")
        .value = rune::TextEdit::new("final");
    app.click("tag-rename-submit");
    assert!(
        app.wait(|s| {
            s.status == crate::state::Status::Replaced(3)
                || s.status == crate::state::Status::Notes(2)
        }),
        "the rename reaches the vault"
    );
    let a = std::fs::read_to_string(app.dir.join("A.md")).unwrap();
    let b = std::fs::read_to_string(app.dir.join("B.md")).unwrap();
    assert!(a.contains("#final"), "{a}");
    assert!(!a.contains("#uno"), "{a}");
    assert!(b.contains("#final") && b.contains("#dos"), "{b}");
}

#[test]
fn e2e_settings_toggles_font_and_preferences() {
    let mut app = E2e::new("settings", &[("Nota.md", "# Hola\n")]);
    app.open_note("Nota.md");

    app.click("sidebar-settings");
    app.frame();
    assert!(app.rt().find("settings").is_some());

    app.click("seg-theme-1");
    assert_eq!(app.state().theme_setting, ThemeSetting::Light);
    app.click("accent-2");
    assert_eq!(app.state().accent, 2);

    let ui = app.state().ui_scale;
    app.click("ui-size-up");
    assert!(
        app.state().ui_scale > ui,
        "the interface size stepper grows the UI"
    );

    app.click("seg-settings-tab-1");
    assert_eq!(app.state().settings_tab, 1);
    let size = app.state().editor_size;
    app.click("size-up");
    assert!(
        app.state().editor_size > size,
        "the size stepper grows the font"
    );

    let numbers = app.state().line_numbers;
    app.click("toggle-line-numbers");
    assert_eq!(app.state().line_numbers, !numbers);

    let wrap = app.state().wrap_lines;
    app.click("toggle-wrap");
    assert_eq!(app.state().wrap_lines, !wrap);
    assert_eq!(
        app.state().line_numbers,
        !numbers,
        "wrapping does not hide the gutter"
    );

    let readable = app.state().readable_width;
    app.click("toggle-readable");
    assert_eq!(app.state().readable_width, !readable);

    app.click("seg-settings-tab-2");
    assert_eq!(app.state().settings_tab, 2);
    app.click("seg-lang-1");
    assert_eq!(app.state().lang, Lang::Es);

    let controls = app.state().window_controls_inside;
    app.click("toggle-window-controls");
    assert_eq!(app.state().window_controls_inside, !controls);

    app.click("settings-done");
    assert!(!app.state().settings_open);
    assert_eq!(app.state().mode, Mode::Source);
}

#[test]
fn e2e_switcher_search_and_palette_navigate() {
    let mut app = E2e::new(
        "nav",
        &[("Idea.md", "# Idea\n\n#idea\n"), ("Otra.md", "# Otra\n")],
    );

    app.command('o');
    assert!(app.state().switcher.is_some(), "Cmd-O opens the switcher");
    app.type_text("Otra");
    app.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    assert!(
        app.wait(|s| s.current.as_deref() == Some("Otra.md")),
        "Enter opens the first switcher match"
    );

    app.command_shift('f');
    assert!(app.state().search.is_some(), "Cmd-Shift-F opens search");
    app.type_text("Idea");
    assert!(
        app.wait(|s| s
            .search
            .as_ref()
            .is_some_and(|search| !search.hits.is_empty())),
        "full-text search finds the note"
    );
    app.click("search-hit-0");
    assert!(
        app.wait(|s| s.current.as_deref() == Some("Idea.md") && s.search.is_none()),
        "clicking a hit opens the note"
    );

    app.command('p');
    assert!(app.state().palette.is_some(), "Cmd-P opens the palette");
    app.type_text("PDF");
    app.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    app.frame();
    assert!(
        app.rt().file_dialog().is_some(),
        "the palette runs the PDF export command"
    );
    app.rt().resolve_file_dialog(None).unwrap();
    app.frame();
    assert!(app.state().palette.is_none());
}

#[test]
fn e2e_modes_switch_and_source_has_the_gutter_and_toolbar() {
    let mut app = E2e::new(
        "modes",
        &[("Nota.md", "# Hola\n\nUn párrafo con **negrita**.\n")],
    );
    app.open_note("Nota.md");

    app.click("mode-preview");
    assert_eq!(app.state().mode, Mode::Preview);
    assert!(app.rt().find("preview").is_some());
    assert!(app.rt().find("format-toolbar").is_none());

    app.click("mode-hybrid");
    assert_eq!(app.state().mode, Mode::Hybrid);
    assert!(app.rt().find("hybrid-blocks").is_some());

    app.click("mode-source");
    assert_eq!(app.state().mode, Mode::Source);
    assert!(app.rt().find("format-toolbar").is_some());
    assert!(
        app.rt().find("line-numbers").is_some(),
        "the source gutter is mounted"
    );
}

#[test]
fn e2e_wrapped_gutter_keeps_numbers_on_source_lines() {
    let long = "palabra ".repeat(80);
    let note = format!("# Hola\n\n{long}\n\nfinal");
    let mut app = E2e::new("wrapped-gutter", &[("Nota.md", &note)]);
    app.open_note("Nota.md");
    app.state_mut().line_numbers = true;
    app.state_mut().wrap_lines = true;
    app.state_mut().invalidate_gutter();
    app.refresh();
    for _ in 0..4 {
        app.frame();
    }

    let gutter = app.state().gutter_text.clone();
    let rows: Vec<&str> = gutter.lines().collect();
    assert!(rows.len() > 5, "the long line wraps into several rows");
    assert!(
        rows.iter().any(|row| row.trim().is_empty()),
        "wrapped continuations leave blank gutter rows"
    );
    assert_eq!(
        rows.iter().filter(|row| !row.trim().is_empty()).count(),
        5,
        "one number per source line"
    );
}

#[test]
fn e2e_hybrid_keeps_the_toolbar_and_formats_the_active_block() {
    let mut app = E2e::new("hybrid-toolbar", &[("Nota.md", "# Welcome back\n\nBody\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.state_mut().set_mode(Mode::Hybrid);
    app.refresh();
    assert!(
        app.rt().find("format-toolbar").is_some(),
        "hybrid keeps the toolbar"
    );
    app.click("hybrid-block-0");
    assert_eq!(app.state().hybrid_active, Some(0));
    app.state_mut().hybrid_edit.set_selection(2, 9);
    app.click("bold");
    assert!(
        app.state().hybrid_edit.text.contains("**Welcome**"),
        "the active block is formatted"
    );
    assert!(
        app.state().editor.text.contains("**Welcome**"),
        "the block is synced to the note"
    );
}

#[test]
fn e2e_link_modal_inserts_into_the_editor() {
    let mut app = E2e::new("link-modal", &[("Nota.md", "# Hola\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.state_mut().editor.set_selection(2, 6);
    app.refresh();
    app.click("link");
    assert!(app.state().link_dialog.is_some(), "the link modal opens");
    assert_eq!(
        app.state().link_dialog.as_ref().unwrap().label.text,
        "Hola",
        "the selection prefills the label"
    );
    app.type_text("https://example.com");
    app.click("link-insert");
    assert!(
        app.state()
            .editor
            .text
            .contains("[Hola](https://example.com)"),
        "the link is inserted"
    );
    assert!(app.state().link_dialog.is_none());
}

#[test]
fn e2e_image_modal_inserts_a_url() {
    let mut app = E2e::new("image-modal", &[("Nota.md", "# Hola\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.click("image");
    assert!(app.state().image_dialog.is_some(), "the image modal opens");
    app.click("image-tab-url");
    app.type_text("https://example.com/logo.png");
    app.click("image-alt");
    app.type_text("Logo");
    app.click("image-insert");
    assert!(
        app.state()
            .editor
            .text
            .contains("![Logo](https://example.com/logo.png)"),
        "the image is inserted"
    );
    assert!(app.state().image_dialog.is_none());
}

#[test]
fn e2e_table_toolbar_inserts_a_clean_block() {
    let mut app = E2e::new("table-insert", &[("Nota.md", "Hola\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    let end = app.state().editor.text.len();
    app.state_mut().editor.set_caret(end);
    app.refresh();
    app.click("table");
    let text = app.state().editor.text.clone();
    assert!(
        text.contains("\n\n|  |  |\n| --- | --- |\n|  |  |"),
        "{text:?}"
    );
    assert!(
        text.ends_with("|  |  |"),
        "the table ends as its own block: {text:?}"
    );
}

#[test]
fn e2e_image_file_import_lands_next_to_the_note() {
    let mut app = E2e::new("image-file", &[("Notas/Nota.md", "# Hola\n")]);
    app.state_mut().expanded.insert("Notas".into());
    app.state_mut().rebuild_rows();
    app.refresh();
    app.open_note("Notas/Nota.md");
    app.source_mode();
    let end = app.state().editor.text.len();
    app.state_mut().editor.set_caret(end);
    app.refresh();
    let source = std::env::temp_dir().join(format!("kyanote-e2e-image-{}.png", std::process::id()));
    fs::write(&source, [137u8, 80, 78, 71]).unwrap();

    app.click("image");
    app.click("image-choose-file");
    app.frame();
    assert!(
        app.rt().file_dialog().is_some(),
        "the image picker opens a file dialog"
    );
    app.rt().resolve_file_dialog(Some(source.clone())).unwrap();
    app.frame();
    assert_eq!(
        app.state()
            .image_dialog
            .as_ref()
            .and_then(|dialog| dialog.file.as_ref()),
        Some(&source)
    );
    app.click("image-insert");
    assert!(
        app.wait(|s| s.editor.text.contains("![[Notas/")),
        "the image link is inserted"
    );
    let text = app.state().editor.text.clone();
    let name = text
        .trim_start_matches("# Hola\n")
        .trim_start_matches("![[Notas/")
        .trim_end_matches("]]")
        .trim_end_matches('\n')
        .to_string();
    assert!(
        app.dir().join("Notas").join(name).is_file(),
        "the image lands next to the note: {text:?}"
    );

    let _ = fs::remove_file(source);
}

#[test]
fn e2e_find_bar_replaces_in_the_note() {
    let mut app = E2e::new("find", &[("Nota.md", "alpha beta alpha\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.command('f');
    assert!(app.state().find.is_some(), "Cmd-F opens the find bar");
    app.type_text("alpha");
    assert_eq!(
        app.state().find.as_ref().unwrap().matches.len(),
        2,
        "both occurrences are found"
    );
    app.click("find-replace-toggle");
    app.click("find-replace");
    app.type_text("gamma");
    app.click("find-replace-all");
    assert_eq!(app.state().editor.text, "gamma beta gamma\n");
    app.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    assert!(app.state().find.is_none(), "Escape closes find");
}

#[test]
fn e2e_live_split_preview_toggles_in_source() {
    let mut app = E2e::new("live-split", &[("Nota.md", "# Hola\n\nCuerpo\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.click("live-split");
    assert!(
        app.state().split.as_ref().is_some_and(|split| split.live),
        "the live split is on"
    );
    assert!(app.rt().find("split-pane").is_some());
    app.click("live-split");
    assert!(app.state().split.is_none());
}

#[test]
fn e2e_hybrid_edits_tables_inline() {
    let mut app = E2e::new(
        "inline-table",
        &[("Nota.md", "| A | B |\n| --- | --- |\n| 1 | 2 |\n")],
    );
    app.open_note("Nota.md");
    app.source_mode();
    app.state_mut().set_mode(Mode::Hybrid);
    app.refresh();
    app.click("hybrid-block-0");
    assert!(
        app.state()
            .table_editor
            .as_ref()
            .is_some_and(|editor| editor.inline),
        "the table editor opens inline"
    );
    assert!(app.rt().find("inline-table").is_some());
    if let Some(editor) = &mut app.state_mut().table_editor {
        editor.header[0] = rune::TextEdit::new("Nombre");
    }
    app.state_mut().sync_inline_table();
    assert!(app.state().editor.text.starts_with("| Nombre | B |"));
    assert!(
        app.state().table_editor.is_some(),
        "the table stays open inline"
    );
    app.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    assert!(app.state().table_editor.is_none());
}

#[test]
fn e2e_hybrid_undo_uses_the_document_history() {
    let mut app = E2e::new("hybrid-undo", &[("Nota.md", "# Welcome back\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.state_mut().set_mode(Mode::Hybrid);
    app.refresh();
    app.click("hybrid-block-0");
    app.state_mut().hybrid_edit.set_selection(2, 9);
    app.click("bold");
    assert!(app.state().editor.text.contains("**Welcome**"));
    app.click("undo");
    assert_eq!(app.state().editor.text, "# Welcome back\n");
    assert_eq!(app.state().hybrid_edit.text, "# Welcome back\n");
}

#[test]
fn e2e_code_block_modal_inserts_a_language() {
    let mut app = E2e::new("code-modal", &[("Nota.md", "# Hola\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.click("code-block");
    assert!(app.state().code_dialog.is_some());
    app.type_text("rust");
    app.click("code-insert");
    assert!(
        app.state().editor.text.contains("```rust\n\n```"),
        "{:?}",
        app.state().editor.text
    );
}

#[test]
fn e2e_block_transclusion_loads_the_target_block() {
    let mut app = E2e::new(
        "transclude",
        &[
            ("Target.md", "# Target\n\n## Part\n\nHola mundo ^abc\n"),
            ("Note.md", "![[Target#^abc]]\n\n![[Target#Part]]\n"),
        ],
    );
    app.open_note("Note.md");
    assert!(
        app.wait(|s| s
            .embeds
            .get("Target.md")
            .is_some_and(|text| text.contains("^abc"))),
        "the target note is read for the embed"
    );
}

#[test]
fn e2e_bases_table_filters_and_opens_notes() {
    let mut app = E2e::new(
        "bases",
        &[
            ("A.md", "# A\n\n#uno\n"),
            ("B.md", "---\naliases: Beta\n---\n# B\n"),
        ],
    );
    app.state_mut().open_bases();
    app.refresh();
    assert!(app.rt().find("bases").is_some());
    app.type_text("Beta");
    app.refresh();
    assert!(app.rt().find("bases-row-B.md").is_some());
    app.click("bases-row-B.md");
    assert_eq!(app.state().current.as_deref(), Some("B.md"));
}

#[test]
fn e2e_block_reference_opens_and_jumps() {
    let mut app = E2e::new(
        "block-ref",
        &[("A.md", "# A\n"), ("B.md", "# B\n\nTexto\n\nBloque ^abc\n")],
    );
    app.open_note("A.md");
    app.rt().update(|s, tx| {
        s.follow_link("kyanote://B.md%23%5Eabc", tx);
    });
    assert!(
        app.wait(|s| s.current.as_deref() == Some("B.md") && !s.loading),
        "the block reference opens its note"
    );
    let expected = app
        .state()
        .editor
        .text
        .rfind("Bloque ^abc")
        .and_then(|at| app.state().editor.text[..at].rfind('\n'))
        .map(|at| at + 1)
        .unwrap();
    assert_eq!(app.state().editor.range().0, expected);
    assert_eq!(app.state().mode, Mode::Source);
}

#[test]
fn e2e_board_properties_button_and_defaults() {
    let mut app = E2e::new("board-props", &[("Nota.md", "# Hola\n")]);
    app.open_note("Nota.md");
    app.state_mut().board_enabled = true;
    app.state_mut().board_open = true;
    app.refresh();
    app.click("board-properties-toggle");
    assert!(app.state().board_props_open);
    assert!(app.rt().find("board-properties").is_some());
    app.state_mut().set_board_stroke_width(4.0);
    app.state_mut().set_board_stroke_style(1);
    assert_eq!(app.state().board_width, 4.0);
    assert_eq!(app.state().board_style, 1);
}

#[test]
fn e2e_editor_context_menu_selects_all() {
    let mut app = E2e::new("editor-menu", &[("Nota.md", "# Hola\n\nCuerpo\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.right_click("editor");
    assert!(matches!(
        app.state().menu.as_ref().map(|m| &m.target),
        Some(MenuTarget::Editor)
    ));
    app.click("ctx-editor-select-all");
    let (a, b) = app.state().editor.range();
    assert_eq!((a, b), (0, app.state().editor.text.len()));
}

#[test]
fn e2e_global_tag_view_filters_the_vault() {
    let mut app = E2e::new(
        "tags-view",
        &[("A.md", "# A\n\n#uno\n"), ("B.md", "# B\n\n#dos\n")],
    );
    app.click("view-tags");
    assert!(app.rt().find("tag-view-uno").is_some());
    app.click("tag-view-uno");
    assert!(
        app.state()
            .search
            .as_ref()
            .is_some_and(|search| search.query.text == "#uno"),
        "clicking a tag searches it"
    );
}

#[test]
fn e2e_tree_keyboard_navigation() {
    let mut app = E2e::new(
        "tree-keys",
        &[("Carpeta/Nota.md", "# A\n"), ("Otra.md", "# B\n")],
    );
    app.command_shift('e');
    assert!(app.state().tree_focus, "Cmd-Shift-E focuses the tree");
    let first = app.state().tree_cursor.clone();
    assert!(first.is_some());
    app.key_down(Key::Down);
    assert_ne!(app.state().tree_cursor, first, "Down moves the cursor");
    app.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    assert!(!app.state().tree_focus, "Escape leaves the tree");
}

#[test]
fn e2e_history_restores_a_previous_version() {
    let mut app = E2e::new("history", &[("Nota.md", "# A\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.state_mut().editor = rune::TextEdit::new("# B\n");
    app.state_mut().on_text_changed();
    app.state_mut().flush_save();
    app.state_mut().open_history();
    assert!(
        app.wait(|s| !s.history_entries.is_empty()),
        "the save creates a previous version"
    );
    let id = app.state().history_entries[0].id;
    app.click(&format!("history-restore-{id}"));
    assert!(
        app.wait(|s| s.editor.text == "# A\n"),
        "restoring reloads the old text: {:?}",
        app.state().error
    );
    assert!(!app.state().history_open);
}

#[test]
fn e2e_new_board_uses_the_current_note_folder() {
    let mut app = E2e::new("board-folder", &[("Proyectos/Nota.md", "# Nota\n")]);
    app.rt()
        .update(|s, tx| s.open_note("Proyectos/Nota.md", tx));
    assert!(app.wait(|s| s.current.as_deref() == Some("Proyectos/Nota.md")));
    app.state_mut().board_enabled = true;
    app.refresh();
    let (x, y) = app.rt().find("row-Proyectos").expect("folder row");
    app.right_click_at(x, y);
    app.click("ctx-new-board-here");
    assert_eq!(app.state().board_file, "Proyectos/Board.excalidraw");
}

#[test]
fn e2e_board_context_menu_renames_the_file() {
    let mut app = E2e::new(
        "board-rename",
        &[
            ("Nota.md", "# Nota\n"),
            (
                "Boards/board.excalidraw",
                "{\"type\":\"excalidraw\",\"version\":2,\"elements\":[],\"appState\":{},\"files\":{}}",
            ),
        ],
    );
    app.refresh();
    let (x, y) = app
        .rt()
        .find("row-Boards/board.excalidraw")
        .expect("board row");
    app.right_click_at(x, y);
    app.click("ctx-board-rename");
    app.state_mut()
        .rename_board
        .as_mut()
        .expect("rename dialog")
        .value = rune::TextEdit::new("Mapa");
    app.click("board-rename-submit");
    assert!(
        app.wait(|s| s
            .board_files
            .iter()
            .any(|name| name == "Boards/Mapa.excalidraw")),
        "the renamed board replaces the old entry"
    );
    assert!(app.dir.join("Boards/Mapa.excalidraw").exists());
    assert!(!app.dir.join("Boards/board.excalidraw").exists());
}

#[test]
fn e2e_board_context_menu_deletes_the_file() {
    let mut app = E2e::new(
        "board-delete",
        &[
            ("Nota.md", "# Nota\n"),
            (
                "Boards/board.excalidraw",
                "{\"type\":\"excalidraw\",\"version\":2,\"elements\":[],\"appState\":{},\"files\":{}}",
            ),
        ],
    );
    app.refresh();
    let (x, y) = app
        .rt()
        .find("row-Boards/board.excalidraw")
        .expect("board row");
    app.right_click_at(x, y);
    assert!(matches!(
        app.state().menu.as_ref().map(|menu| &menu.target),
        Some(crate::state::MenuTarget::Board(path)) if path == "Boards/board.excalidraw"
    ));
    app.click("ctx-board-delete");
    assert!(
        app.wait(|s| !s
            .board_files
            .iter()
            .any(|name| name == "Boards/board.excalidraw")),
        "the deleted board leaves the sidebar"
    );
    assert!(!app.dir.join("Boards/board.excalidraw").exists());
}

#[test]
fn e2e_board_text_size_changes_without_crashing() {
    let mut app = E2e::new("board-text-size", &[("Nota.md", "# Nota\n")]);
    app.open_note("Nota.md");
    app.state_mut().board_enabled = true;
    app.state_mut().board_open = true;
    app.refresh();
    let (cx, cy) = app.rt().find("board-canvas").expect("board viewport");
    app.click("board-tool-text");
    app.click_at(cx - 80.0, cy - 60.0);
    app.type_text("Texto");
    let index = app.state().board_selected.expect("text selected");
    app.click("board-chip-L");
    assert_eq!(app.state().board_cards[index].text_size, 24.0);
    assert_eq!(app.state().board_cards[index].label, "Texto");
    app.click("board-chip-XL");
    assert_eq!(app.state().board_cards[index].text_size, 32.0);
}

#[test]
fn e2e_board_files_appear_in_the_sidebar() {
    let mut app = E2e::new(
        "board-sidebar",
        &[
            ("Nota.md", "# Nota\n"),
            (
                "Boards/board.excalidraw",
                "{\"type\":\"excalidraw\",\"version\":2,\"elements\":[],\"appState\":{},\"files\":{}}",
            ),
        ],
    );
    assert!(
        app.state()
            .board_files
            .iter()
            .any(|name| name == "Boards/board.excalidraw"),
        "the vault lists board files"
    );
    app.refresh();
    app.click("row-Boards/board.excalidraw");
    assert!(app.state().board_open);
    assert_eq!(app.state().board_file, "Boards/board.excalidraw");
    app.rt().update(|s, _| s.new_board_in(""));
    assert_eq!(app.state().board_file, "Board.excalidraw");
    let path = app.dir.join("Board.excalidraw");
    let start = std::time::Instant::now();
    while !path.exists() && start.elapsed() < std::time::Duration::from_secs(5) {
        app.frame();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(path.exists(), "New board writes its file");
    assert!(
        app.wait(|s| s.board_files.iter().any(|name| name == "Board.excalidraw")),
        "the new board joins the file tree: {:?}",
        app.state().board_files
    );
}

#[test]
fn e2e_note_link_modal_inserts_a_wikilink() {
    let mut app = E2e::new("note-link", &[("A.md", "# A\n\n"), ("B.md", "# B\n")]);
    app.open_note("A.md");
    app.source_mode();
    app.click("wikilink");
    assert!(
        app.state().note_link_dialog.is_some(),
        "the toolbar opens the note link modal"
    );
    assert!(app.rt().find("note-link-dialog").is_some());
    app.click("note-link-option-B.md");
    app.state_mut()
        .note_link_dialog
        .as_mut()
        .expect("dialog")
        .display = rune::TextEdit::new("be");
    app.click("note-link-insert");
    assert!(
        app.state().editor.text.contains("[[B|be]]"),
        "the modal inserts the chosen note: {:?}",
        app.state().editor.text
    );
    assert!(app.state().note_link_dialog.is_none());
}

#[test]
fn e2e_delete_folder_removes_the_open_note_too() {
    let mut app = E2e::new(
        "delete-open-folder",
        &[
            ("Proyectos/Nota.md", "# Nota\n"),
            ("Proyectos/Otra.md", "# Otra\n"),
        ],
    );
    app.rt()
        .update(|s, tx| s.open_note("Proyectos/Nota.md", tx));
    assert!(app.wait(|s| s.current.as_deref() == Some("Proyectos/Nota.md")));
    app.state_mut().editor = rune::TextEdit::new("# Unsaved change\n");
    app.state_mut().on_text_changed();
    app.state_mut().request_delete("Proyectos");
    app.state_mut().confirm_delete();
    let start = std::time::Instant::now();
    while app.dir.join("Proyectos").exists() && start.elapsed() < std::time::Duration::from_secs(5)
    {
        app.frame();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!app.dir.join("Proyectos").exists());
    assert!(!app.dir.join("Proyectos/Nota.md").exists());
    assert!(!app.dir.join("Proyectos/Otra.md").exists());
    app.refresh();
    assert!(app.state().current.is_none());
    assert!(
        app.rt().find("placeholder").is_some(),
        "the pick-a-note screen returns"
    );
}

#[test]
fn e2e_delete_folder_removes_the_open_board_too() {
    let mut app = E2e::new(
        "delete-open-board",
        &[
            ("Nota.md", "# Nota\n"),
            (
                "Boards/board.excalidraw",
                "{\"type\":\"excalidraw\",\"version\":2,\"elements\":[],\"appState\":{},\"files\":{}}",
            ),
        ],
    );
    app.state_mut().open_board_file("Boards/board.excalidraw");
    assert!(app.state().board_open);
    app.state_mut().request_delete("Boards");
    app.state_mut().confirm_delete();
    let start = std::time::Instant::now();
    while (app.dir.join("Boards").exists() || app.state().board_open)
        && start.elapsed() < std::time::Duration::from_secs(5)
    {
        app.frame();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!app.dir.join("Boards").exists());
    assert!(!app.state().board_open);
    assert!(!app.state().board_file.starts_with("Boards/"));
}

#[test]
fn e2e_external_change_reloads_silently() {
    let mut app = E2e::new("external-change", &[("Nota.md", "# A\n")]);
    app.open_note("Nota.md");
    fs::write(app.dir().join("Nota.md"), "# B\n").unwrap();
    assert!(
        app.wait(|s| s.editor.text == "# B\n" && s.external_change.is_none()),
        "a clean buffer adopts the disk copy without a banner: {:?}",
        app.state().error
    );
}

#[test]
fn e2e_external_change_conflicts_when_dirty() {
    let mut app = E2e::new("external-conflict", &[("Nota.md", "# A\n")]);
    app.open_note("Nota.md");
    app.state_mut().editor = rune::TextEdit::new("# Local\n");
    app.state_mut().dirty = true;
    fs::write(app.dir().join("Nota.md"), "# Dropbox\n").unwrap();
    assert!(
        app.wait(|s| s.external_change.is_some()),
        "unsaved local edits still ask before replacing the buffer"
    );
    app.click("external-reload");
    assert!(
        app.wait(|s| s.editor.text == "# Dropbox\n"),
        "Reload replaces the buffer: {:?}",
        app.state().error
    );
    assert!(app.state().external_change.is_none());
}

#[test]
fn e2e_trash_restores_a_deleted_note() {
    let mut app = E2e::new("trash", &[("Nota.md", "# Hola\n")]);
    app.open_note("Nota.md");
    app.state_mut().request_delete("Nota.md");
    app.state_mut().confirm_delete();
    assert!(
        app.wait(|s| s.notes.is_empty()),
        "the note leaves the vault: {:?}",
        app.state().error
    );
    assert!(!app.dir().join("Nota.md").exists());
    app.click("sidebar-trash");
    assert!(app.state().trash_open);
    assert!(
        app.wait(|s| !s.trash_entries.is_empty()),
        "the deleted note appears in the trash"
    );
    let id = app.state().trash_entries[0].id.clone();
    app.click(&format!("trash-restore-{id}"));
    assert!(
        app.wait(|s| s.notes.iter().any(|note| note.path == "Nota.md")),
        "the note returns to the vault: {:?}",
        app.state().error
    );
    assert!(app.dir().join("Nota.md").exists());
}

#[test]
fn e2e_deletes_a_folder_and_its_notes() {
    let mut app = E2e::new(
        "delete-folder",
        &[("Carpeta/Nota.md", "# A\n"), ("Otra.md", "# B\n")],
    );
    app.state_mut().expanded.insert("Carpeta".into());
    app.state_mut().rebuild_rows();
    app.refresh();
    app.right_click("row-Carpeta");
    app.click("ctx-delete");
    assert!(
        app.state().confirm.is_some(),
        "the delete confirmation opens"
    );
    app.click("delete-confirm");
    assert!(
        app.wait(|s| s
            .notes
            .iter()
            .all(|note| !note.path.starts_with("Carpeta/"))),
        "the folder notes leave the index: {:?}",
        app.state().error
    );
    assert!(!app.dir().join("Carpeta").exists());
    assert!(app.dir().join("Otra.md").exists());
}

#[test]
fn e2e_daily_note_frontmatter_table_and_graph_are_reachable() {
    let mut app = E2e::new(
        "features",
        &[
            (
                "Nota.md",
                "---\nestado: listo\n---\n\n# Nota\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n",
            ),
            ("Otra.md", "# Otra\n"),
        ],
    );
    app.open_note("Nota.md");
    app.source_mode();

    // Frontmatter editor (the toolbar scrolls; the command is the same).
    app.state_mut().open_frontmatter_editor();
    app.refresh();
    assert!(app.rt().find("frontmatter-dialog").is_some());
    app.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    assert!(app.state().frontmatter_editor.is_none());

    // Table grid: put the caret in the table and use the toolbar/menu command.
    let at = app
        .state()
        .editor
        .text
        .find("| A |")
        .expect("the table is in the note");
    app.state_mut().editor.set_caret(at);
    app.refresh();
    app.rt().update(|s, tx| s.edit_table_at_cursor(tx));
    assert!(
        app.state()
            .table_editor
            .as_ref()
            .is_some_and(|editor| editor.inline),
        "the table editor opens inline in Hybrid"
    );
    assert_eq!(app.state().mode, Mode::Hybrid);
    app.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });

    // Daily note and graph are reachable.
    app.command_shift('d');
    assert!(
        app.wait(|s| s
            .current
            .as_deref()
            .is_some_and(|p| p.contains("Diario") || p.contains("Daily"))),
        "the daily note opens"
    );
    app.state_mut().open_graph(false);
    app.refresh();
    assert!(app.state().graph_open);
    assert!(
        app.rt().find("graph").is_some(),
        "the graph overlay renders"
    );
}

#[test]
fn e2e_experimental_board_toggles_and_adds_cards() {
    let mut app = E2e::new("board", &[("Nota.md", "# Nota\n")]);
    app.open_note("Nota.md");
    app.click("sidebar-settings");
    app.click("toggle-board");
    app.click("settings-done");
    assert!(app.state().board_enabled, "the setting enables the board");
    assert!(
        app.rt().find("open-board").is_some(),
        "the topbar button appears"
    );
    app.click("open-board");
    assert!(app.state().board_open);
    assert!(app.rt().find("board").is_some(), "the board view renders");
    let cards = app.state().board_cards.len();
    let (cx, cy) = app.rt().find("board-canvas").expect("board viewport");
    app.click("board-tool-card");
    app.drag((cx - 120.0, cy - 160.0), (cx - 20.0, cy - 70.0));
    app.click("board-tool-rect");
    app.drag((cx - 120.0, cy - 50.0), (cx - 10.0, cy + 30.0));
    app.click("board-tool-ellipse");
    app.drag((cx - 120.0, cy + 70.0), (cx - 10.0, cy + 150.0));
    app.click("board-tool-diamond");
    app.drag((cx - 120.0, cy + 190.0), (cx - 10.0, cy + 280.0));
    assert_eq!(app.state().board_cards.len(), cards + 4);
    app.click("board-color-2");
    assert_eq!(app.state().board_cards.last().unwrap().color, 2);
    app.click("board-delete");
    assert_eq!(app.state().board_cards.len(), cards + 3);
    app.click("board-undo");
    assert_eq!(app.state().board_cards.len(), cards + 4);
    app.click("board-close");
    assert!(!app.state().board_open);
    app.click("open-board");
    assert!(
        app.wait(|s| s.board_cards.len() == cards + 4),
        "the board reloads from Boards/board.excalidraw"
    );
}

#[test]
fn e2e_board_is_opt_in_from_settings() {
    let mut app = E2e::new("board-optin", &[("Nota.md", "# Nota\n")]);
    app.open_note("Nota.md");
    assert!(!app.state().board_enabled, "the board is off by default");
    assert!(
        app.rt().find("open-board").is_none(),
        "the topbar board button is hidden until enabled"
    );
    app.click("sidebar-settings");
    assert!(
        app.rt().find("toggle-board").is_some(),
        "Settings exposes the board toggle"
    );
    app.click("toggle-board");
    app.click("settings-done");
    assert!(app.state().board_enabled);
    assert!(
        app.rt().find("open-board").is_some(),
        "enabling it reveals the board button"
    );
}

#[test]
fn e2e_board_moves_resizes_draws_and_pans() {
    let mut app = E2e::new("board-tools", &[("Nota.md", "# Nota\n")]);
    app.open_note("Nota.md");
    app.click("sidebar-settings");
    app.click("toggle-board");
    app.click("settings-done");
    app.click("open-board");
    assert!(app.state().board_open, "the board opens");
    assert!(app.rt().find("board").is_some(), "the board renders");
    let _cards = app.state().board_cards.len();

    // Selecting a card and dragging moves it.
    let card0 = app.card_key(0);
    let (x0, y0) = app.rt().find(&card0).expect("first card");
    let (start_x, start_y) = {
        let card = &app.state().board_cards[0];
        (card.x, card.y)
    };
    app.drag((x0, y0), (x0 + 70.0, y0 + 50.0));
    let card = &app.state().board_cards[0];
    assert!(
        (card.x - (start_x + 70.0)).abs() < 4.0 && (card.y - (start_y + 50.0)).abs() < 4.0,
        "dragging the selected card moves it"
    );
    assert_eq!(app.state().board_selected, Some(0));

    // The corner handle resizes it.
    let (w0, h0) = (card.w, card.h);
    let handle = app.handle_key(0, 3);
    let (hx, hy) = app.rt().find(&handle).expect("resize handle");
    app.drag((hx, hy), (hx + 44.0, hy + 30.0));
    let card = &app.state().board_cards[0];
    assert!(
        card.w > w0 + 24.0 && card.h > h0 + 12.0,
        "the bottom-right handle resizes the card"
    );

    let (cx, cy) = app.rt().find("board-canvas").expect("board viewport");

    // Text is created and edited inline.
    app.click("board-tool-text");
    app.click_at(cx - 260.0, cy - 150.0);
    assert!(app.state().board_text_edit.is_some(), "text editing starts");
    app.type_text("Hola board");
    app.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    assert!(app.state().board_text_edit.is_none());
    let card = app.state().board_cards.last().expect("text card");
    assert_eq!(card.kind, state::BoardKind::Text);
    assert_eq!(card.label, "Hola board");
    assert_eq!(app.state().board_tool, state::BoardTool::Select);

    // Double-clicking the text card edits it in place.
    let text_index = app.state().board_cards.len() - 1;
    let card_key = app.card_key(text_index);
    app.click(&card_key);
    app.click(&card_key);
    assert!(
        app.state().board_text_edit.is_some(),
        "double-clicking a text card opens its editor"
    );
    app.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    assert!(app.state().board_text_edit.is_none());

    // Lines, arrows and freehand strokes keep their points.
    app.click("board-tool-line");
    app.drag((cx - 330.0, cy + 80.0), (cx - 210.0, cy + 140.0));
    let card = app.state().board_cards.last().expect("line");
    assert_eq!(card.kind, state::BoardKind::Line);
    assert_eq!(card.points.len(), 2);

    app.click("board-tool-arrow");
    app.drag((cx - 330.0, cy + 190.0), (cx - 210.0, cy + 250.0));
    let card = app.state().board_cards.last().expect("arrow");
    assert_eq!(card.kind, state::BoardKind::Arrow);
    assert_eq!(card.points.len(), 2);

    app.click("board-tool-draw");
    app.drag((cx - 330.0, cy - 60.0), (cx - 210.0, cy + 10.0));
    let card = app.state().board_cards.last().expect("draw");
    assert_eq!(card.kind, state::BoardKind::Draw);
    assert!(card.points.len() > 2, "freehand keeps every sampled point");

    // The hand tool pans the canvas.
    app.click("board-hand");
    let pan = app.state().board_pan;
    app.drag((cx - 40.0, cy - 30.0), (cx + 35.0, cy + 25.0));
    assert_ne!(app.state().board_pan, pan, "the hand tool pans");

    // Space + drag pans even when the select tool is active.
    app.click("board-select");
    let pan = app.state().board_pan;
    app.key_down(Key::Text(" ".into()));
    assert!(app.state().board_space);
    app.drag((cx - 90.0, cy + 40.0), (cx - 20.0, cy + 100.0));
    app.key_up(Key::Text(" ".into()));
    assert!(!app.state().board_space);
    assert_ne!(app.state().board_pan, pan, "space + drag pans");
}

#[test]
fn e2e_board_excalidraw_shortcuts_selection_and_points() {
    let mut app = E2e::new("board-excalidraw", &[("Nota.md", "# Nota\n")]);
    app.open_note("Nota.md");
    app.click("sidebar-settings");
    app.click("toggle-board");
    app.click("settings-done");
    app.click("open-board");
    let (cx, cy) = app.rt().find("board-canvas").expect("board viewport");
    let start = app.state().board_cards.len();

    // Tool shortcuts draw, then return to selection unless the tool is locked.
    app.type_text("r");
    assert_eq!(app.state().board_tool, state::BoardTool::Rect);
    app.drag((cx - 300.0, cy + 120.0), (cx - 200.0, cy + 200.0));
    assert_eq!(app.state().board_tool, state::BoardTool::Select);
    assert_eq!(app.state().board_cards.len(), start + 1);

    app.type_text("q");
    assert!(app.state().board_tool_lock);
    app.type_text("r");
    app.drag((cx - 170.0, cy + 120.0), (cx - 70.0, cy + 200.0));
    assert_eq!(
        app.state().board_tool,
        state::BoardTool::Rect,
        "the lock keeps the tool active"
    );
    app.type_text("q");
    app.type_text("v");

    // Select all and duplicate with Excalidraw's chords.
    app.key(KeyEvent {
        key: Key::Command('a'),
        mods: Mods::default(),
    });
    assert_eq!(
        app.state().board_selection_indices().len(),
        app.state().board_cards.len()
    );
    let before = app.state().board_cards.len();
    app.key(KeyEvent {
        key: Key::Command('d'),
        mods: Mods::default(),
    });
    assert_eq!(app.state().board_cards.len(), before * 2);
    assert_eq!(app.state().board_selection_indices().len(), before);

    // Copy and paste keeps the clipboard in the board.
    app.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    let card0 = app.card_key(0);
    let (x0, y0) = app.rt().find(&card0).expect("first card");
    app.click_at(x0, y0);
    app.key(KeyEvent {
        key: Key::Command('c'),
        mods: Mods::default(),
    });
    let before = app.state().board_cards.len();
    app.key(KeyEvent {
        key: Key::Command('v'),
        mods: Mods::default(),
    });
    assert_eq!(app.state().board_cards.len(), before + 1);

    // Dragging empty canvas makes a marquee selection.
    app.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    let key0 = app.card_key(0);
    let key1 = app.card_key(1);
    let (ax, ay) = app.rt().find(&key0).expect("card 0");
    let (bx, by) = app.rt().find(&key1).expect("card 1");
    let (w0, h0) = {
        let card = &app.state().board_cards[0];
        (card.w, card.h)
    };
    let (w1, h1) = {
        let card = &app.state().board_cards[1];
        (card.w, card.h)
    };
    app.drag(
        (ax - w0 / 2.0 - 20.0, ay - h0 / 2.0 - 20.0),
        (bx + w1 / 2.0 + 20.0, by + h1 / 2.0 + 20.0),
    );
    assert!(
        app.state().board_selection_indices().len() >= 2,
        "the marquee selects the cards it covers"
    );

    // A line endpoint can be dragged independently of the box.
    app.type_text("v");
    app.type_text("l");
    app.drag((cx - 300.0, cy - 180.0), (cx - 180.0, cy - 120.0));
    let line_index = app.state().board_cards.len() - 1;
    app.type_text("v");
    let line_key = app.card_key(line_index);
    let (lx, ly) = app.rt().find(&line_key).expect("line card");
    app.click_at(lx, ly);
    let before = app.state().board_cards[line_index].points.clone();
    let point_key = app.point_key(line_index, 1);
    let (px, py) = app.rt().find(&point_key).expect("line endpoint handle");
    app.drag((px, py), (px + 55.0, py + 35.0));
    let after = &app.state().board_cards[line_index];
    assert_ne!(after.points, before, "dragging the endpoint edits the line");
    assert_eq!(after.points.len(), 2);

    // Lock prevents moving, and unlocks again.
    app.key(KeyEvent {
        key: Key::Command('l'),
        mods: Mods {
            shift: true,
            ..Mods::default()
        },
    });
    assert!(app.state().board_cards[line_index].locked);
    let line_key = app.card_key(line_index);
    let (lx, ly) = app.rt().find(&line_key).expect("line");
    let before = (
        app.state().board_cards[line_index].x,
        app.state().board_cards[line_index].y,
    );
    app.drag((lx, ly), (lx + 40.0, ly + 40.0));
    let after = (
        app.state().board_cards[line_index].x,
        app.state().board_cards[line_index].y,
    );
    assert_eq!(before, after, "a locked card does not move");
    app.key(KeyEvent {
        key: Key::Command('l'),
        mods: Mods {
            shift: true,
            ..Mods::default()
        },
    });
    assert!(!app.state().board_cards[line_index].locked);

    // Grid and zoom fit are keyboard driven like Excalidraw's.
    let grid = app.state().board_grid;
    app.key(KeyEvent {
        key: Key::Command('\''),
        mods: Mods::default(),
    });
    assert_ne!(app.state().board_grid, grid);
    app.key(KeyEvent {
        key: Key::Text("!".into()),
        mods: Mods {
            shift: true,
            ..Mods::default()
        },
    });
    assert!(app.state().board_zoom > 0.0);
}

#[test]
fn e2e_board_delete_keeps_stable_order() {
    let mut app = E2e::new("board-delete", &[("Nota.md", "# Nota\n")]);
    app.open_note("Nota.md");
    app.click("sidebar-settings");
    app.click("toggle-board");
    app.click("settings-done");
    app.click("open-board");
    let (cx, cy) = app.rt().find("board-canvas").expect("board viewport");

    for x in [-300.0, -160.0, -20.0] {
        app.type_text("r");
        app.drag((cx + x, cy + 140.0), (cx + x + 90.0, cy + 220.0));
    }
    let before: Vec<(u64, f32, f32)> = app
        .state()
        .board_cards
        .iter()
        .map(|card| (card.id, card.x, card.y))
        .collect();
    assert_eq!(before.len(), 5, "two demo cards and three new ones");
    let mut ids: Vec<u64> = before.iter().map(|(id, _, _)| *id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), before.len(), "every card has a unique id");

    let middle = app.card_key(3);
    let (mx, my) = app.rt().find(&middle).expect("middle card");
    app.click_at(mx, my);
    app.key(KeyEvent {
        key: Key::Delete,
        mods: Mods::default(),
    });
    assert_eq!(app.state().board_cards.len(), 4, "one card is removed");

    let removed_id = before[3].0;
    let after: Vec<(u64, f32, f32)> = app
        .state()
        .board_cards
        .iter()
        .map(|card| (card.id, card.x, card.y))
        .collect();
    assert!(
        after.iter().all(|(id, _, _)| *id != removed_id),
        "the deleted card's id is gone"
    );
    for (id, x, y) in &before {
        if *id == removed_id {
            continue;
        }
        let kept = after
            .iter()
            .find(|(kept_id, _, _)| kept_id == id)
            .expect("remaining cards keep their identity");
        assert_eq!((kept.1, kept.2), (*x, *y), "remaining cards do not move");
    }
    let mut remaining: Vec<u64> = after.iter().map(|(id, _, _)| *id).collect();
    remaining.sort_unstable();
    let mut expected: Vec<u64> = before
        .iter()
        .map(|(id, _, _)| *id)
        .filter(|id| *id != removed_id)
        .collect();
    expected.sort_unstable();
    assert_eq!(remaining, expected, "z-order keeps the surviving cards");
}

#[test]
fn e2e_new_board_from_sidebar() {
    let mut app = E2e::new("new-board", &[("A.md", "# A\n")]);
    app.open_note("A.md");
    app.click("sidebar-settings");
    app.click("toggle-board");
    app.click("settings-done");
    app.right_click_at(120.0, 500.0);
    assert!(matches!(
        app.state().menu.as_ref().map(|menu| &menu.target),
        Some(crate::state::MenuTarget::Sidebar)
    ));
    app.click("ctx-sidebar-new-board");
    assert!(app.state().board_open);
    assert!(app.state().board_cards.is_empty());
}

#[test]
fn e2e_sidebar_context_menu_creates_a_folder() {
    let mut app = E2e::new("sidebar-menu", &[("A.md", "# A\n")]);
    app.open_note("A.md");
    app.right_click_at(120.0, 500.0);
    assert!(matches!(
        app.state().menu.as_ref().map(|menu| &menu.target),
        Some(crate::state::MenuTarget::Sidebar)
    ));
    app.click("ctx-sidebar-new-folder");
    app.frame();
    assert!(app.state().new_folder.is_some());
    app.type_text("Proyectos");
    app.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    let folder = app.dir().join("Proyectos");
    assert!(
        app.wait(|_| folder.is_dir()),
        "the folder is created on disk"
    );
}

#[test]
fn e2e_new_folder_inside_a_folder_is_recursive() {
    let mut app = E2e::new("nested-folders", &[("A.md", "# A\n")]);
    app.open_note("A.md");

    app.right_click_at(120.0, 500.0);
    app.click("ctx-sidebar-new-folder");
    app.frame();
    app.type_text("Proyectos");
    app.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    let outer = app.dir().join("Proyectos");
    assert!(app.wait(|_| outer.is_dir()), "outer folder on disk");
    assert!(
        app.wait(|s| s
            .rows
            .iter()
            .any(|row| row.path == "Proyectos" && row.is_dir)),
        "the empty folder appears in the tree"
    );

    app.right_click("row-Proyectos");
    assert!(matches!(
        app.state().menu.as_ref().map(|menu| &menu.target),
        Some(MenuTarget::Folder(path)) if path == "Proyectos"
    ));
    app.click("ctx-new-folder-here");
    app.frame();
    app.type_text("2026");
    app.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    let inner = app.dir().join("Proyectos/2026");
    assert!(app.wait(|_| inner.is_dir()), "nested folder on disk");
    assert!(
        app.wait(|s| s
            .rows
            .iter()
            .any(|row| row.path == "Proyectos/2026" && row.is_dir && row.depth == 1)),
        "the nested folder appears under its parent"
    );
}

#[test]
fn e2e_sidebar_menu_reveals_the_vault() {
    let mut app = E2e::new("reveal-vault", &[("A.md", "# A\n")]);
    app.open_note("A.md");
    let root = app.dir().to_path_buf();

    app.right_click_at(120.0, 500.0);
    app.click("ctx-sidebar-reveal");

    let requests = app.rt().take_path_requests();
    assert!(
        requests
            .iter()
            .any(|request| request.action == rune::PathAction::Reveal && request.path == root),
        "reveal asks the file manager for the vault folder"
    );
}

#[test]
fn e2e_sidebar_views_and_vault_menu() {
    let mut app = E2e::new("views", &[("A.md", "# A\n"), ("B.md", "# B\n")]);
    app.open_note("A.md");

    app.click("view-bookmarks");
    assert!(app.rt().find("bookmarks").is_some(), "bookmarks view");
    app.click("view-recent");
    assert!(app.rt().find("recent-notes").is_some(), "recent view");
    app.click("view-files");
    assert!(app.rt().find("tree").is_some(), "files view");

    app.click("vault-switch");
    assert!(app.state().vault_menu, "the compact vault menu opens");
    assert!(app.rt().find("vault-menu").is_some());
    app.click_at(500.0, 300.0);
    assert!(
        !app.state().vault_menu,
        "outside click closes the vault menu"
    );
}

#[test]
fn e2e_split_preview_opens_and_closes() {
    let mut app = E2e::new("split", &[("A.md", "# A\n"), ("B.md", "# B\n")]);
    app.open_note("A.md");
    app.right_click("row-B.md");
    app.click("ctx-split");
    assert!(
        app.wait(|s| s.split.as_ref().is_some_and(|split| !split.text.is_empty())),
        "the side preview loads"
    );
    assert!(app.rt().find("split-pane").is_some());
    app.click("split-close");
    assert!(app.state().split.is_none());

    app.right_click("row-A.md");
    app.click("ctx-split");
    assert!(
        app.wait(|s| s.split.as_ref().is_some_and(|split| split.path == "A.md")),
        "open to side also works on the current note"
    );
    app.click("split-close");
}

#[test]
fn e2e_quick_capture_creates_a_note() {
    let mut app = E2e::new("capture", &[("Nota.md", "# Nota\n")]);
    app.state_mut().open_quick_capture();
    app.refresh();
    app.click("capture-input");
    app.type_text("Una idea desde captura");
    app.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    assert!(
        app.state().quick_capture.is_none(),
        "Enter closes the capture box"
    );
    assert!(
        app.wait(|s| s.notes.iter().any(|n| n.path.starts_with("Capturas/"))),
        "the captured note lands in the tree: {:?}",
        app.state().error
    );
    let captured = app
        .state()
        .notes
        .iter()
        .find(|n| n.path.starts_with("Capturas/"))
        .map(|n| n.path.clone())
        .unwrap();
    let text = std::fs::read_to_string(app.dir().join(&captured)).unwrap();
    assert!(text.contains("Una idea desde captura"));
}

#[test]
fn e2e_copy_code_feedback_appears() {
    let mut app = E2e::new(
        "copy",
        &[(
            "Nota.md",
            "# Nota\n\n\u{60}\u{60}\u{60}js\nconsole.log(1);\n\u{60}\u{60}\u{60}\n",
        )],
    );
    app.open_note("Nota.md");
    app.click("mode-preview");
    app.frame();
    app.click("copy-code");
    assert!(
        app.state().copied_code.is_some(),
        "the code block is marked copied"
    );
    assert!(
        app.rt().find("copy-feedback").is_some(),
        "the check feedback mounts"
    );
}

#[test]
fn e2e_note_menu_copies_duplicates_and_shows_info() {
    let mut app = E2e::new("note-menu-extras", &[("A.md", "# A\n\nHola mundo\n")]);
    app.open_note("A.md");
    app.refresh();

    app.right_click("row-A.md");
    app.click("ctx-new-folder");
    app.frame();
    app.type_text("Subcarpeta");
    app.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    let sub = app.dir().join("Subcarpeta");
    assert!(
        app.wait(|_| sub.is_dir()),
        "a new folder from a note lands in its parent folder"
    );

    app.right_click("row-A.md");
    app.click("ctx-copy-wikilink");
    app.frame();
    assert_eq!(
        app.clipboard.text().as_deref().map(String::as_str),
        Some("[[A]]")
    );

    app.right_click("row-A.md");
    app.click("ctx-duplicate");
    assert!(
        app.wait(|s| s.notes.iter().any(|note| note.path == "A 2.md")),
        "the duplicate joins the tree"
    );
    assert!(app.dir().join("A 2.md").is_file());

    app.right_click("row-A.md");
    app.click("ctx-note-info");
    app.frame();
    let info = app.state().note_info.as_ref().expect("note info opens");
    assert_eq!(info.path, "A.md");
    assert!(info.words >= 3);
    assert!(app.rt().find("note-info-dialog").is_some());
    app.click("note-info-close");
    assert!(app.state().note_info.is_none());

    app.right_click("row-A.md");
    app.click("ctx-note-graph");
    assert!(app.state().graph_open);
    assert_eq!(app.state().graph_focus.as_deref(), Some("A.md"));
    assert!(
        app.state()
            .graph_nodes()
            .iter()
            .any(|note| note.path == "A.md"),
        "the local graph focuses the clicked note"
    );
}

#[test]
fn e2e_note_menu_exports_the_clicked_note_even_when_another_is_open() {
    let mut app = E2e::new(
        "export-other",
        &[("A.md", "# A\n"), ("B.md", "# B\n\nContenido de B.\n")],
    );
    app.open_note("A.md");
    app.refresh();
    let out = app.out_dir("export-other");
    let md = out.join("B.md");
    let _ = fs::remove_file(&md);

    app.right_click("row-B.md");
    app.click("ctx-export-note-md");
    app.frame();
    let name = {
        let (kind, options) = app.rt().file_dialog().expect("Markdown save dialog");
        assert_eq!(kind, rune::FileDialogKind::Save);
        options.file_name.clone().unwrap()
    };
    assert_eq!(name, "B.md");
    app.rt().resolve_file_dialog(Some(md.clone())).unwrap();
    assert!(app.wait(|_| md.exists()));
    assert_eq!(
        fs::read_to_string(&md).unwrap(),
        "# B\n\nContenido de B.\n",
        "the export uses the clicked note, not the open one"
    );
}

#[test]
fn e2e_folder_menu_renames_rewrites_links_and_searches_inside() {
    let mut app = E2e::new(
        "folder-menu-extras",
        &[
            ("Carpeta/Uno.md", "# Uno\n\nhola dentro\n"),
            ("Otra.md", "# Otra\n\nhola fuera\n\n[[Carpeta/Uno]]\n"),
        ],
    );
    app.state_mut().expanded.insert("Carpeta".into());
    app.refresh();
    app.open_note("Carpeta/Uno.md");
    app.refresh();

    app.right_click("row-Carpeta");
    app.click("ctx-copy-relative");
    app.frame();
    assert_eq!(
        app.clipboard.text().as_deref().map(String::as_str),
        Some("Carpeta")
    );

    app.right_click("row-Carpeta");
    app.click("ctx-folder-open");
    let root = app.dir().join("Carpeta");
    assert!(
        app.rt()
            .take_path_requests()
            .iter()
            .any(|request| { request.action == rune::PathAction::Open && request.path == root })
    );

    app.right_click("row-Carpeta");
    app.click("ctx-folder-rename");
    app.frame();
    app.type_text("Proyectos");
    app.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    assert!(
        app.wait(|s| s.notes.iter().any(|note| note.path == "Proyectos/Uno.md")),
        "the renamed folder reaches the tree"
    );
    assert!(app.dir().join("Proyectos/Uno.md").is_file());
    assert!(!app.dir().join("Carpeta").exists());
    assert_eq!(app.state().current.as_deref(), Some("Proyectos/Uno.md"));
    let otra = app.dir().join("Otra.md");
    assert!(
        app.wait(|_| fs::read_to_string(&otra)
            .is_ok_and(|text| text.contains("[[Proyectos/Uno]]"))),
        "links into the renamed folder are rewritten"
    );

    app.right_click("row-Proyectos");
    app.click("ctx-folder-search");
    app.type_text("hola");
    assert!(
        app.wait(|s| s.search.as_ref().is_some_and(|search| {
            search.scope.as_deref() == Some("Proyectos")
                && search.hits.len() == 1
                && search.hits[0].path == "Proyectos/Uno.md"
        })),
        "the scoped search ignores notes outside the folder"
    );
    assert!(app.rt().find("search-scope").is_some());
}

#[test]
fn e2e_sidebar_expands_collapses_backs_up_and_imports() {
    let mut app = E2e::new(
        "sidebar-extras",
        &[("A.md", "# A\n"), ("Carpeta/Uno.md", "# Uno\n")],
    );
    app.open_note("A.md");
    app.refresh();

    app.right_click_at(120.0, 500.0);
    app.click("ctx-sidebar-expand-all");
    assert!(app.state().expanded.contains("Carpeta"));
    app.right_click_at(120.0, 500.0);
    app.click("ctx-sidebar-collapse-all");
    assert!(app.state().expanded.is_empty());

    let backups = app.dir().join(".kyanote/backups");
    let _ = fs::remove_dir_all(&backups);
    app.right_click_at(120.0, 500.0);
    app.click("ctx-sidebar-backup");
    assert!(
        app.wait(|_| backups.is_dir()),
        "back up now reaches the worker"
    );

    let source = app.out_dir("import-source").join("Importado.md");
    fs::write(&source, "# Importado\n").unwrap();
    app.right_click_at(120.0, 500.0);
    app.click("ctx-sidebar-import");
    app.frame();
    assert!(app.rt().file_dialog().is_some(), "the import picker opens");
    app.rt()
        .resolve_file_dialog_files(Some(vec![source.clone()]))
        .unwrap();
    let imported = app.dir().join("Importado.md");
    assert!(
        app.wait(|_| imported.is_file()),
        "the selected file is copied into the vault"
    );

    app.right_click_at(120.0, 500.0);
    assert!(app.rt().find("ctx-sidebar-new-window").is_some());
    app.click("ctx-sidebar-hide");
    assert!(!app.state().show_sidebar);
}

#[test]
fn e2e_board_menu_copies_duplicates_exports_and_reveals() {
    let mut app = E2e::new(
        "board-menu-extras",
        &[
            ("Nota.md", "# Nota\n"),
            (
                "Boards/board.excalidraw",
                "{\"type\":\"excalidraw\",\"version\":2,\"elements\":[],\"appState\":{},\"files\":{}}",
            ),
        ],
    );
    app.refresh();
    let board = "Boards/board.excalidraw";
    let row = app.rt().find(&format!("row-{board}")).expect("board row");
    app.right_click_at(row.0, row.1);
    for key in [
        "ctx-board-open",
        "ctx-board-duplicate",
        "ctx-board-png",
        "ctx-board-copy",
        "ctx-board-reveal",
        "ctx-board-external",
        "ctx-board-new-window",
    ] {
        assert!(app.rt().find(key).is_some(), "{key} is in the board menu");
    }
    app.click("ctx-board-copy");
    app.frame();
    assert_eq!(
        app.clipboard.text().as_deref().map(String::as_str),
        Some(app.dir().join(board).to_string_lossy().as_ref())
    );

    let row = app.rt().find(&format!("row-{board}")).expect("board row");
    app.right_click_at(row.0, row.1);
    app.click("ctx-board-duplicate");
    let copy = app.dir().join("Boards/board 2.excalidraw");
    assert!(
        app.wait(|_| copy.is_file()),
        "the duplicate board is written"
    );

    let out = app.out_dir("board-export");
    let png = out.join("board.png");
    let row = app.rt().find(&format!("row-{board}")).expect("board row");
    app.right_click_at(row.0, row.1);
    app.click("ctx-board-png");
    app.frame();
    assert!(app.rt().file_dialog().is_some(), "the PNG picker opens");
    app.rt().resolve_file_dialog(Some(png.clone())).unwrap();
    assert!(app.wait(|_| png.is_file() && fs::metadata(&png).is_ok_and(|m| m.len() > 50)));

    let row = app.rt().find(&format!("row-{board}")).expect("board row");
    app.right_click_at(row.0, row.1);
    app.click("ctx-board-reveal");
    let full = app.dir().join(board);
    assert!(
        app.rt()
            .take_path_requests()
            .iter()
            .any(|request| { request.action == rune::PathAction::Reveal && request.path == full })
    );
}

#[test]
fn e2e_selection_menu_searches_and_creates_a_note() {
    let mut app = E2e::new("selection-menu", &[("A.md", "# A\n")]);
    app.open_note("A.md");

    app.rt().update(|s, _| {
        s.open_menu(260.0, 260.0, MenuTarget::Selection("texto buscable".into()));
    });
    app.frame();
    app.click("ctx-search-selection");
    assert!(
        app.state()
            .search
            .as_ref()
            .is_some_and(|search| search.query.text == "texto buscable")
    );

    app.state_mut().search = None;
    app.rt().update(|s, _| {
        s.open_menu(260.0, 260.0, MenuTarget::Selection("Linea nueva".into()));
    });
    app.frame();
    app.click("ctx-note-from-selection");
    let created = app.dir().join("Linea nueva.md");
    assert!(
        app.wait(|_| created.is_file()),
        "the selection becomes a new note"
    );
    assert!(fs::read_to_string(&created).is_ok_and(|text| text.contains("Linea nueva")));
}

#[test]
fn e2e_editor_menu_formats_and_inserts_blocks() {
    let mut app = E2e::new("editor-menu-extras", &[("Nota.md", "# Hola\n\nCuerpo\n")]);
    app.open_note("Nota.md");
    app.source_mode();
    app.state_mut().editor.set_selection(2, 6);

    app.right_click("editor");
    for key in [
        "ctx-format-bold",
        "ctx-format-h1",
        "ctx-insert-note-link",
        "ctx-insert-table",
        "ctx-insert-code",
        "ctx-format-json",
        "ctx-edit-properties",
        "ctx-edit-table",
    ] {
        assert!(app.rt().find(key).is_some(), "{key} is in the editor menu");
    }
    app.click("ctx-format-bold");
    assert!(
        app.state().editor.text.contains("**Hola**"),
        "the format action edits the selection"
    );

    app.right_click("editor");
    app.click("ctx-insert-table");
    assert!(
        app.state().editor.text.contains('|'),
        "the table insert edits the note"
    );

    app.right_click("editor");
    app.click("ctx-insert-note-link");
    assert!(app.state().note_link_dialog.is_some());
}

#[test]
fn e2e_welcome_opens_a_vault_and_remembers_recent() {
    // `init()` starts at the welcome screen; opening a vault through the recent list is covered
    // by the state tests, so here we check the visible welcome screen before opening one.
    let dir = std::env::temp_dir().join(format!("kyanote-e2e-welcome-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("Nota.md"), "# Hola\n").unwrap();

    let mut s = state::init();
    s.io.spawn(Arc::new(|| {}));
    let mut rt = Runtime::new(
        s,
        view::view,
        (1180.0, 760.0),
        Env {
            system_dark: true,
            scale: 2.0,
        },
    );
    rt.poll = Some(state::poll);
    rt.on_key = Some(state::on_key);
    rt.frame(0.0);
    assert!(rt.state.root.is_none());
    assert!(rt.find("welcome").is_some() || rt.find("open-vault").is_some());

    rt.state.open_vault(dir.clone());
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(8) {
        rt.frame(0.01);
        if rt.state.root.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    assert_eq!(rt.state.root.as_deref(), Some(dir.as_path()));
    drop(rt);
    let _ = fs::remove_dir_all(&dir);
}
