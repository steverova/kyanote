//! View root for Kyanote.

use rune::{Color, Cx, El, Key, Titlebar, col};

use crate::state::State;
use crate::theme::palette;
use crate::ui;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let system_dark = cx.system_dark();
    s.system_dark.set(system_dark);
    if let Some([w, h]) = cx.layout_size("app") {
        s.viewport.set((w, h));
    }
    let dark = s.dark(system_dark);
    let p = palette(dark, s.accent);
    cx.focus_ring(2.0, 2.0, p.accent);
    cx.set_titlebar(Titlebar::new(44.0).controls(!s.window_controls_inside));
    cx.caption_color(if dark { Color::WHITE } else { Color::BLACK });

    let screen = if s.root.is_some() {
        ui::workspace(s, &p, dark, cx)
    } else {
        ui::welcome::view(s, &p, cx)
    };

    let mut root = col()
        .key("app")
        .w_full()
        .h_full()
        .fill(p.bg)
        .on_key_up(|s: &mut State, ev, _| {
            if ev.key == Key::Text(" ".into()) {
                s.board_space = false;
            }
            false
        })
        .child(screen);

    if s.switcher.is_some() {
        root = root.child(ui::switcher::overlay(s, &p));
    }
    if s.settings_open {
        root = root.child(ui::settings::overlay(s, &p, dark));
    }
    if s.quick_capture.is_some() {
        root = root.child(ui::quick_capture::overlay(s, &p));
    }
    if s.mode == crate::state::Mode::Source && s.link_popup.is_some() {
        root = root.child(ui::link_popup::overlay(s, &p));
    }
    if s.vault_menu {
        root = root.child(ui::vault_menu::overlay(s, &p));
    }
    if s.vault_switcher {
        root = root.child(ui::vault_switcher::overlay(s, &p));
    }
    if s.graph_open {
        root = root.child(ui::graph::overlay(s, &p));
    }
    if s.frontmatter_editor.is_some() {
        root = root.child(ui::frontmatter::overlay(s, &p));
    }
    if s.palette.is_some() {
        root = root.child(ui::command_palette::overlay(s, &p));
    }
    if s.search.is_some() {
        root = root.child(ui::search::overlay(s, &p));
    }
    if s.font_picker {
        root = root.child(ui::font_picker::overlay(s, &p));
    }
    if s.menu.is_some() {
        root = root.child(ui::menu::view(s, &p, dark));
    }
    if s.rename.is_some() {
        root = root.child(ui::dialogs::rename(s, &p));
    }
    if s.rename_folder.is_some() {
        root = root.child(ui::dialogs::folder_rename(s, &p));
    }
    if s.note_info.is_some() {
        root = root.child(ui::dialogs::note_info(s, &p));
    }
    if s.rename_board.is_some() {
        root = root.child(ui::dialogs::board_rename(s, &p));
    }
    if s.tag_rename.is_some() {
        root = root.child(ui::dialogs::tag_rename(s, &p));
    }
    if s.new_folder.is_some() {
        root = root.child(ui::dialogs::new_folder(s, &p));
    }
    if s.confirm.is_some() {
        root = root.child(ui::dialogs::confirm(s, &p));
    }
    if s.link_dialog.is_some() {
        root = root.child(ui::insert_dialog::link(s, &p));
    }
    if s.image_dialog.is_some() {
        root = root.child(ui::insert_dialog::image(s, &p));
    }
    if s.code_dialog.is_some() {
        root = root.child(ui::insert_dialog::code(s, &p));
    }
    if s.note_link_dialog.is_some() {
        root = root.child(ui::note_link::overlay(s, &p));
    }
    if s.trash_open {
        root = root.child(ui::trash::overlay(s, &p));
    }
    if s.history_open {
        root = root.child(ui::history::overlay(s, &p));
    }
    if s.bases_open {
        root = root.child(ui::bases::overlay(s, &p));
    }
    root
}
