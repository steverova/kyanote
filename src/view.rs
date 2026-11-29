//! View root for Kyanote.

use rune::{Cx, El, col};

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

    let screen = if s.root.is_some() {
        ui::workspace(s, &p, dark)
    } else {
        ui::welcome::view(s, &p)
    };

    let mut root = col().key("app").w_full().h_full().fill(p.bg).child(screen);

    if s.switcher.is_some() {
        root = root.child(ui::switcher::overlay(s, &p));
    }
    if s.settings_open {
        root = root.child(ui::settings::overlay(s, &p, dark));
    }
    if s.mode == crate::state::Mode::Source && s.link_popup.is_some() {
        root = root.child(ui::link_popup::overlay(s, &p));
    }
    if s.vault_switcher {
        root = root.child(ui::vault_switcher::overlay(s, &p));
    }
    if s.graph_open {
        root = root.child(ui::graph::overlay(s, &p));
    }
    if s.table_editor.is_some() {
        root = root.child(ui::table_editor::overlay(s, &p));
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
    if s.confirm.is_some() {
        root = root.child(ui::dialogs::confirm(s, &p));
    }
    root
}
