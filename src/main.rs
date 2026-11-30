#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod blocks;
mod commands;
mod format;
mod frontmatter;
mod i18n;
mod icons;
mod motion;
mod single_instance;
mod state;
mod table;
mod theme;
mod ui;
mod vault;
mod view;
mod wikilink;

use std::sync::OnceLock;

use rune::{App, AppHandle, AppSpec, Tx};

use single_instance::Forwarded;

static APP_HANDLE: OnceLock<AppHandle<state::State>> = OnceLock::new();

fn main() {
    rune::set_app_id(state::APP_ID);
    if let Err(err) =
        rune::set_app_icon(include_bytes!("../assets/kyanote-crystal-icon.png").to_vec())
    {
        eprintln!("kyanote: no se pudo fijar el icono de la app: {err}");
    }
    let spec = AppSpec::<state::State> {
        min_size: Some((760.0, 500.0)),
        scenes: state::scenes(),
        setup: Some(state::setup),
        poll: Some(state::poll),
        on_key: Some(state::on_key),
        ..AppSpec::new("Kyanote", (1180.0, 760.0), state::init, view::view)
    };
    let app = App::new(spec)
        .titlebar(rune::Titlebar::new(44.0))
        .on_close(|s: &mut state::State, _: &mut Tx| s.flush_save());
    let app = if state::quick_capture_shortcut_enabled() {
        app.global_shortcut_named(
            "ctrl+alt+n",
            "quick-capture",
            "Captura rápida de Kyanote",
            quick_capture_shortcut,
        )
    } else {
        app
    };
    let _ = APP_HANDLE.set(app.handle());
    if single_instance::enabled() {
        let forwarded = match state::cli_target() {
            Some((vault, note)) => Forwarded::Open {
                vault: Some(vault),
                note: Some(note),
            },
            None => Forwarded::Focus,
        };
        if !single_instance::start(app.handle(), apply_forward, forwarded) {
            return;
        }
    }
    app.run();
}

fn quick_capture_shortcut(state: &mut state::State, tx: &mut Tx) {
    state.open_quick_capture();
    if let Some(handle) = APP_HANDLE.get() {
        if let Some(token) = tx.activation_token() {
            handle.activate(token);
        } else {
            handle.open();
        }
    }
}

fn apply_forward(state: &mut state::State, tx: &mut Tx, forwarded: Forwarded) {
    match forwarded {
        Forwarded::Focus => {}
        Forwarded::Open { vault, note } => {
            if let Some(vault) = vault {
                if state.root.as_ref() == Some(&vault) {
                    if let Some(note) = note {
                        state.open_note(&note, tx);
                    }
                } else {
                    state.start_note = note;
                    state.open_vault(vault);
                }
            } else if let Some(note) = note {
                state.open_note(&note, tx);
            }
        }
    }
}

#[cfg(test)]
mod e2e;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use rune::{Env, Key, KeyEvent, Mods, Runtime, TextEdit};

    fn pump(rt: &mut Runtime<state::State>, done: impl Fn(&state::State) -> bool) -> bool {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(8) {
            rt.frame(0.01);
            if done(&rt.state) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    fn click(rt: &mut Runtime<state::State>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("missing element {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.01);
    }

    fn scroll(rt: &mut Runtime<state::State>, key: &str, dy: f32) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("missing element {key:?}"));
        rt.wheel(x, y, dy);
        rt.frame(0.01);
    }

    #[test]
    fn tree_typing_shortcuts_and_settings_work() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.on_key = Some(state::on_key);
        rt.poll = Some(state::poll);
        rt.frame(0.0);

        rt.key(KeyEvent {
            key: Key::Command('o'),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        assert!(rt.state.switcher.is_some(), "Cmd-O opens the switcher");

        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
        rt.frame(0.0);
        assert!(rt.state.switcher.is_none(), "Escape closes it");

        rt.state.settings_open = true;
        rt.invalidate();
        rt.frame(0.0);
        click(&mut rt, "seg-lang-1");
        assert_eq!(rt.state.lang, i18n::Lang::Es, "Spanish is selected");
        click(&mut rt, "accent-2");
        assert_eq!(rt.state.accent, 2, "the violet accent is selected");
        let before = rt.state.editor_size;
        click(&mut rt, "size-up");
        assert!(
            rt.state.editor_size > before,
            "the size stepper grows the text"
        );
        let numbers = rt.state.line_numbers;
        click(&mut rt, "toggle-line-numbers");
        assert_eq!(rt.state.line_numbers, !numbers, "line numbers toggle");
        let wrapped = rt.state.wrap_lines;
        click(&mut rt, "toggle-wrap");
        assert_eq!(rt.state.wrap_lines, !wrapped, "wrap toggle");
        assert_eq!(
            rt.state.line_numbers, !numbers,
            "toggling wrap leaves line numbers alone"
        );
        let readable = rt.state.readable_width;
        scroll(&mut rt, "settings-body", -240.0);
        click(&mut rt, "toggle-readable");
        assert_eq!(rt.state.readable_width, !readable, "readable width toggle");
        click(&mut rt, "settings-done");
        assert!(!rt.state.settings_open, "Done closes settings");

        click(&mut rt, "row-Notas/Idea.md");
        assert_eq!(rt.state.current.as_deref(), Some("Notas/Idea.md"));
        assert!(rt.state.loading);

        rt.state.loading = false;
        rt.state.mode = state::Mode::Source;
        rt.invalidate();
        rt.frame(0.0);
        click(&mut rt, "editor");
        rt.key(KeyEvent {
            key: Key::Text("Hola ".into()),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        assert!(
            rt.state.editor.text.contains("Hola"),
            "typed text lands in the editor"
        );
        assert!(rt.state.dirty, "typing marks the note dirty");

        rt.key(KeyEvent {
            key: Key::Command('o'),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        assert!(
            rt.state.switcher.is_some(),
            "Cmd-O works with the editor focused"
        );
    }

    #[test]
    fn context_menu_closes_when_clicking_outside() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.frame(0.0);
        rt.state.open_menu(
            420.0,
            230.0,
            state::MenuTarget::Note("Notas/Idea.md".into()),
        );
        rt.invalidate();
        rt.frame(0.0);
        assert!(rt.state.menu.is_some(), "the menu opens");

        // The panel sits at (420, 230); the sidebar is far from it.
        rt.pointer_down(40.0, 500.0);
        rt.pointer_up(40.0, 500.0);
        rt.frame(0.0);
        assert!(
            rt.state.menu.is_none(),
            "an outside click dismisses the menu"
        );
    }

    #[test]
    fn opening_typing_and_autosave_reach_disk() {
        let dir = std::env::temp_dir().join(format!("kyanote-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Nota.md"), "# Hola\n").unwrap();

        let mut s = state::init();
        s.io.spawn(Arc::new(|| {}));
        s.open_vault(dir.clone());

        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(s, view::view, (1180.0, 760.0), env);
        rt.poll = Some(state::poll);
        rt.on_key = Some(state::on_key);
        assert!(pump(&mut rt, |s| s.root.is_some()), "the vault opens");

        click(&mut rt, "row-Nota.md");
        assert!(
            pump(&mut rt, |s| s.current.as_deref() == Some("Nota.md")
                && !s.loading),
            "the note loads"
        );

        rt.state.mode = state::Mode::Source;
        rt.invalidate();
        rt.frame(0.01);
        click(&mut rt, "editor");
        rt.key(KeyEvent {
            key: Key::Text("Editado ".into()),
            mods: Mods::default(),
        });
        rt.frame(0.01);
        assert!(rt.state.dirty, "typing marks the note dirty");

        assert!(pump(&mut rt, |s| !s.dirty), "the worker saves the note");
        let saved = std::fs::read_to_string(Path::new(&dir).join("Nota.md")).unwrap();
        assert!(saved.contains("Editado"), "the edit is on disk: {saved:?}");

        drop(rt);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn command_palette_opens_and_runs() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.on_key = Some(state::on_key);
        rt.frame(0.0);

        rt.key(KeyEvent {
            key: Key::Command('p'),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        assert!(
            rt.state.palette.is_some(),
            "Cmd-P opens the command palette"
        );
        assert!(!rt.state.palette_items().is_empty());

        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        rt.frame(0.0);
        assert!(rt.state.palette.is_none());
        assert!(rt.state.new_tab_pending, "the first command creates a note");
    }

    #[test]
    fn history_walks_back_and_forward() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.frame(0.0);
        assert_eq!(rt.state.current.as_deref(), Some("Bienvenida.md"));

        rt.update(|s, tx| s.open_note("Notas/Idea.md", tx));
        rt.frame(0.0);
        assert_eq!(rt.state.current.as_deref(), Some("Notas/Idea.md"));

        rt.update(|s, tx| s.go_back(tx));
        rt.frame(0.0);
        assert_eq!(rt.state.current.as_deref(), Some("Bienvenida.md"));

        rt.update(|s, tx| s.go_forward(tx));
        rt.frame(0.0);
        assert_eq!(rt.state.current.as_deref(), Some("Notas/Idea.md"));
    }

    #[test]
    fn hybrid_block_editing_updates_the_note() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.frame(0.0);
        rt.update(|s, tx| {
            s.mode = state::Mode::Hybrid;
            let range = blocks::ranges(&s.editor.text)[0].clone();
            s.activate_hybrid(0, range, tx);
            s.hybrid_edit = TextEdit::new("# Cambiado\n");
            s.hybrid_changed();
        });
        assert!(rt.state.editor.text.starts_with("# Cambiado\n"));
    }

    #[test]
    fn hybrid_click_activates_a_block() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.state.mode = state::Mode::Hybrid;
        rt.invalidate();
        rt.frame(0.0);
        let (x, y) = rt
            .find("hybrid-block-0")
            .expect("the first block is mounted");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.hybrid_active, Some(0));
        assert!(
            rt.find("hybrid-editor").is_some(),
            "the block turns into a field"
        );
    }

    #[test]
    fn table_editor_rewrites_the_table() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.frame(0.0);
        rt.update(|s, tx| {
            s.editor = TextEdit::new("| A | B |\n| --- | --- |\n| 1 | 2 |\n");
            let len = s.editor.text.len();
            s.open_table_editor(0..len);
            s.table_editor.as_mut().unwrap().header[0] = TextEdit::new("Nombre");
            s.save_table(tx);
        });
        assert!(rt.state.editor.text.starts_with("| Nombre | B |"));
    }

    #[test]
    fn task_list_toggles_the_source() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.frame(0.0);
        rt.update(|s, tx| {
            s.editor = TextEdit::new("- [ ] uno\n- [ ] dos\n");
            let offset = wikilink::task_markers(&s.editor.text)[1];
            s.toggle_task(offset, true, tx);
        });
        assert_eq!(rt.state.editor.text, "- [ ] uno\n- [x] dos\n");
    }

    #[test]
    fn frontmatter_editor_saves_the_block() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.frame(0.0);
        rt.update(|s, tx| {
            s.editor = TextEdit::new("# Nota\n");
            s.open_frontmatter_editor();
            if let Some(edit) = &mut s.frontmatter_editor {
                edit.replace_text("status: listo\ntags: idea");
            }
            s.save_frontmatter(tx);
        });
        assert!(
            rt.state
                .editor
                .text
                .starts_with("---\nstatus: listo\ntags: idea\n---\n")
        );
        assert!(rt.state.editor.text.ends_with("# Nota\n"));
    }

    #[test]
    fn json_formatter_pretty_prints_the_note() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.frame(0.0);
        rt.update(|s, tx| {
            s.editor = TextEdit::new(r#"{"a":1,"b":[2,3]}"#);
            s.format_json(tx);
        });
        assert!(
            rt.state.editor.text.contains("\n  \"a\": 1"),
            "{:?}",
            rt.state.editor.text
        );
    }

    #[test]
    fn daily_note_uses_the_template() {
        let dir = std::env::temp_dir().join(format!("kyanote-daily-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Plantillas")).unwrap();
        std::fs::write(
            dir.join("Plantillas/Diaria.md"),
            "# {{title}}\n\nFecha: {{date}}\n",
        )
        .unwrap();

        let mut s = state::init();
        s.io.spawn(Arc::new(|| {}));
        s.open_vault(dir.clone());
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(s, view::view, (1180.0, 760.0), env);
        rt.poll = Some(state::poll);
        assert!(pump(&mut rt, |s| s.root.is_some()));
        rt.update(|s, tx| s.open_daily_note(tx));
        let folder = rt.state.t().daily_folder.to_string();
        let ok = pump(&mut rt, |s| {
            s.current
                .as_deref()
                .is_some_and(|path| path.starts_with(&folder))
                && !s.loading
        });
        assert!(
            ok,
            "current={:?} loading={} error={:?} notes={:?} folder={folder}",
            rt.state.current,
            rt.state.loading,
            rt.state.error,
            rt.state
                .notes
                .iter()
                .map(|n| n.path.clone())
                .collect::<Vec<_>>()
        );
        let path = rt.state.current.clone().unwrap();
        let saved = std::fs::read_to_string(dir.join(&path)).unwrap();
        assert!(saved.contains("Fecha: "), "{saved:?}");
        assert!(saved.contains("202"), "{saved:?}");

        drop(rt);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn toolbar_appears_in_edit_mode_and_formats() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(state::demo_state(), view::view, (1180.0, 760.0), env);
        rt.frame(0.0);
        assert!(
            rt.find("bold").is_none(),
            "preview hides the formatting toolbar"
        );

        rt.state.mode = state::Mode::Source;
        rt.invalidate();
        rt.frame(0.0);
        assert!(
            rt.find("bold").is_some(),
            "edit mode shows the formatting toolbar"
        );

        rt.state.editor.set_selection(2, 6);
        let (x, y) = rt.find("bold").expect("bold button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(
            rt.state.editor.text.contains("**Bien**"),
            "the toolbar bolds the selection"
        );
    }

    #[test]
    fn rename_rewrites_links_and_tabs() {
        let dir = std::env::temp_dir().join(format!("kyanote-rename-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Nota.md"), "# Nota\n").unwrap();
        std::fs::write(dir.join("Otra.md"), "[[Nota]]\n").unwrap();

        let mut s = state::init();
        s.io.spawn(Arc::new(|| {}));
        s.open_vault(dir.clone());
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(s, view::view, (1180.0, 760.0), env);
        rt.poll = Some(state::poll);
        assert!(pump(&mut rt, |s| s.root.is_some()), "the vault opens");

        click(&mut rt, "row-Nota.md");
        assert!(pump(&mut rt, |s| s.current.as_deref() == Some("Nota.md")
            && !s.loading));

        rt.state.start_rename("Nota.md");
        if let Some(dialog) = &mut rt.state.rename {
            dialog.value = TextEdit::new("Renombrada");
        }
        rt.state.submit_rename();
        assert!(
            pump(&mut rt, |s| s
                .notes
                .iter()
                .any(|n| n.path == "Renombrada.md")),
            "the rename lands"
        );
        assert_eq!(rt.state.current.as_deref(), Some("Renombrada.md"));
        assert_eq!(rt.state.tabs, ["Renombrada.md"]);
        let other = std::fs::read_to_string(dir.join("Otra.md")).unwrap();
        assert!(
            other.contains("[[Renombrada]]"),
            "links were rewritten: {other:?}"
        );

        drop(rt);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tabs_keep_their_buffers() {
        let dir = std::env::temp_dir().join(format!("kyanote-tabs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("A.md"), "# A\n").unwrap();
        std::fs::write(dir.join("B.md"), "# B\n").unwrap();

        let mut s = state::init();
        s.io.spawn(Arc::new(|| {}));
        s.open_vault(dir.clone());
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(s, view::view, (1180.0, 760.0), env);
        rt.poll = Some(state::poll);
        assert!(pump(&mut rt, |s| s.root.is_some()));

        click(&mut rt, "row-A.md");
        assert!(pump(&mut rt, |s| s.current.as_deref() == Some("A.md")
            && !s.loading));
        rt.state.mode = state::Mode::Source;
        rt.invalidate();
        rt.frame(0.01);
        click(&mut rt, "editor");
        rt.key(KeyEvent {
            key: Key::Text("uno ".into()),
            mods: Mods::default(),
        });
        rt.frame(0.01);

        rt.update(|s, tx| s.open_note_in_new_tab("B.md", tx));
        assert!(pump(&mut rt, |s| s.current.as_deref() == Some("B.md")
            && !s.loading));
        rt.state.mode = state::Mode::Source;
        rt.invalidate();
        rt.frame(0.01);
        click(&mut rt, "editor");
        rt.key(KeyEvent {
            key: Key::Text("dos ".into()),
            mods: Mods::default(),
        });
        rt.frame(0.01);

        rt.update(|s, tx| s.activate_tab(0, tx));
        rt.frame(0.01);
        assert!(rt.state.editor.text.contains("uno"));
        assert_eq!(rt.state.tabs.len(), 2);
        assert!(
            rt.state
                .parked
                .get("B.md")
                .is_some_and(|tab| tab.editor.text.contains("dos")),
            "the inactive tab keeps its buffer"
        );

        drop(rt);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn images_load_from_the_vault() {
        let dir = std::env::temp_dir().join(format!("kyanote-images-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("foto.png"),
            include_bytes!("../assets/kyanote-crystal.png"),
        )
        .unwrap();
        std::fs::write(dir.join("Nota.md"), "![[foto.png]]\n").unwrap();

        let mut s = state::init();
        s.image_cache = Some(rune::ImageCache::new(Arc::new(|| {})));
        s.io.spawn(Arc::new(|| {}));
        s.open_vault(dir.clone());
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(s, view::view, (1180.0, 760.0), env);
        rt.poll = Some(state::poll);
        assert!(pump(&mut rt, |s| s.root.is_some()));

        click(&mut rt, "row-Nota.md");
        assert!(pump(&mut rt, |s| s.current.as_deref() == Some("Nota.md")
            && !s.loading));
        assert!(
            pump(&mut rt, |s| {
                s.images
                    .values()
                    .any(|image| image.image.as_ref().is_some_and(|image| image.is_ready()))
            }),
            "the image decodes"
        );

        drop(rt);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
