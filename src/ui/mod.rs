//! Kyanote's screens and shared chrome.

use rune::tok::type_;
use rune::{Color, Drag, El, Icon, Phase, Tx, col, el, icon, row, spacer, text};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{DragTarget, MenuTarget, State};
use crate::theme::Palette;

pub mod command_palette;
pub mod dialogs;
pub mod editor;
pub mod font_picker;
pub mod frontmatter;
pub mod graph;
pub mod hybrid;
pub mod link_popup;
pub mod markdown;
pub mod menu;
pub mod panel;
pub mod search;
pub mod settings;
pub mod sidebar;
pub mod switcher;
pub mod table_editor;
pub mod toolbar;
pub mod vault_switcher;
pub mod welcome;

pub fn workspace(s: &State, p: &Palette, dark: bool) -> El {
    let t = s.t();
    let title = s
        .current
        .as_ref()
        .map(|path| {
            path.rsplit('/')
                .next()
                .unwrap_or(path)
                .trim_end_matches(".md")
        })
        .unwrap_or("Kyanote");

    let top = row()
        .key("topbar")
        .w_full()
        .h(44.0)
        .px(12.0)
        .gap(10.0)
        .center_y()
        .fill(p.sidebar)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .micro_chrome()
        .child(icon_toggle(
            "toggle-sidebar",
            &icons::PANEL_LEFT,
            if s.show_sidebar {
                t.hide_sidebar
            } else {
                t.show_sidebar
            },
            s.show_sidebar,
            p,
            |s: &mut State, _| s.toggle_sidebar(),
        ))
        .child(
            text("Kyanote")
                .key("brand")
                .font(type_::TITLE)
                .color(p.accent),
        )
        .child(text("·").font(type_::BODY).color(p.faint))
        .child(icon_button(
            "go-back",
            &icons::ARROW_LEFT,
            t.back,
            p,
            |s: &mut State, tx: &mut Tx| {
                s.go_back(tx);
            },
        ))
        .child(icon_button(
            "go-forward",
            &icons::ARROW_RIGHT,
            t.forward,
            p,
            |s: &mut State, tx: &mut Tx| {
                s.go_forward(tx);
            },
        ))
        .child(
            text(title)
                .key("note-title")
                .font(type_::LABEL)
                .color(p.text)
                .truncate()
                .grow(1.0),
        )
        .child(mode_button(s, p))
        .child(icon_label_button(
            "top-search",
            &icons::SEARCH,
            format!("{}  ⌘O", t.search),
            p,
            |s, _| s.open_switcher(),
        ))
        .child(icon_toggle(
            "toggle-panel",
            &icons::PANEL,
            if s.show_panel {
                t.hide_panel
            } else {
                t.show_panel
            },
            s.show_panel,
            p,
            |s: &mut State, _| s.toggle_panel(),
        ))
        .child(icon_button(
            "note-actions",
            &icons::MORE,
            t.actions,
            p,
            |s: &mut State, _| {
                let (width, _) = s.viewport.get();
                s.open_menu((width - 264.0).max(8.0), 50.0, MenuTarget::Actions);
            },
        ));

    let mut body = row().key("body").w_full().grow(1.0).min_w(0.0).min_h(0.0);
    if s.show_sidebar {
        body = body.child(sidebar::view(s, p, dark));
        body = body.child(divider(s, p, DragTarget::Sidebar, "sidebar-drag"));
    }
    body = body.child(editor::view(s, p, dark).grow(1.0).min_h(0.0));
    if s.show_panel {
        body = body.child(divider(s, p, DragTarget::Panel, "panel-drag"));
        body = body.child(panel::view(s, p));
    }

    let status = row()
        .key("statusbar")
        .w_full()
        .h(24.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .fill(p.sidebar)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.border)
        .micro_chrome()
        .instant_changes()
        .child(
            text(format!("{} {}", s.word_count(), t.words.to_lowercase()))
                .key("words")
                .font(type_::SECTION)
                .color(p.faint),
        )
        .child(text("·").font(type_::SECTION).color(p.faint))
        .child(text(t.markdown).font(type_::SECTION).color(p.faint))
        .child(spacer())
        .child(
            text(if s.dirty {
                t.saving.to_string()
            } else if let Some(error) = &s.error {
                error.clone()
            } else {
                s.status_text()
            })
            .key("status")
            .font(type_::SECTION)
            .color(if s.dirty {
                p.accent
            } else if s.error.is_some() {
                p.danger
            } else {
                p.faint
            }),
        );

    col()
        .key("workspace")
        .w_full()
        .h_full()
        .fill(p.editor)
        .child(top)
        .child(body)
        .child(status)
}

fn mode_button(s: &State, p: &Palette) -> El {
    let t = s.t();
    row()
        .key("mode-switcher")
        .gap(1.0)
        .child(icon_toggle(
            "mode-source",
            &icons::SOURCE,
            t.source_mode,
            s.mode == crate::state::Mode::Source,
            p,
            |s: &mut State, _| s.set_mode(crate::state::Mode::Source),
        ))
        .child(icon_toggle(
            "mode-hybrid",
            &icons::COLUMNS,
            t.hybrid_mode,
            s.mode == crate::state::Mode::Hybrid,
            p,
            |s: &mut State, _| s.set_mode(crate::state::Mode::Hybrid),
        ))
        .child(icon_toggle(
            "mode-preview",
            &icons::EYE,
            t.preview,
            s.mode == crate::state::Mode::Preview,
            p,
            |s: &mut State, _| s.set_mode(crate::state::Mode::Preview),
        ))
}

pub fn icon_label_button(
    key: &'static str,
    glyph: &'static Icon,
    label: impl Into<String>,
    p: &Palette,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    let shown = label.clone();
    row()
        .key(key)
        .role("button")
        .label(label)
        .h(28.0)
        .px(9.0)
        .gap(7.0)
        .center()
        .radius(6.0)
        .hover(p.hover)
        .on_press_tx(f)
        .micro_press()
        .child(icon(glyph, 14.0).color(p.muted))
        .child(text(shown).font(type_::LABEL).color(p.muted))
}

pub fn icon_toggle(
    key: &'static str,
    glyph: &'static Icon,
    label: &str,
    active: bool,
    p: &Palette,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .help(label)
        .size(26.0, 26.0)
        .center()
        .radius(5.0)
        .fill(if active {
            p.accent_soft
        } else {
            Color::BLACK.alpha(0.0)
        })
        .hover(p.hover)
        .on_press_tx(f)
        .micro_press()
        .child(icon(glyph, 14.0).color(if active { p.accent } else { p.faint }))
}

pub fn icon_button(
    key: &'static str,
    glyph: &'static Icon,
    label: impl Into<String>,
    p: &Palette,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let shown = label.into();
    row()
        .key(key)
        .role("button")
        .label(shown.clone())
        .help(shown)
        .size(26.0, 26.0)
        .center()
        .radius(5.0)
        .hover(p.hover)
        .on_press_tx(f)
        .micro_press()
        .child(icon(glyph, 14.0).color(p.faint))
}

pub fn open_folder(tx: &mut Tx, title: &str) {
    let options = rune::FileDialogOptions {
        title: title.into(),
        ..Default::default()
    };
    tx.open_folder(options, |s: &mut State, result, _| match result {
        Ok(Some(path)) => s.open_vault(path),
        Ok(None) => {}
        Err(err) => s.error = Some(err.to_string()),
    });
}

fn divider(_s: &State, p: &Palette, target: DragTarget, key: &'static str) -> El {
    el().key(key)
        .w(6.0)
        .h_full()
        .cursor(rune::Cursor::ResizeEw)
        .hover(p.hover)
        .on_drag_start(move |s: &mut State, _| {
            let base = match target {
                DragTarget::Sidebar => s.sidebar_w,
                DragTarget::Panel => s.panel_w,
            };
            s.drag = Some((target, base));
        })
        .on_drag(move |s: &mut State, d: &mut Drag, _| {
            if let Some((target, base)) = s.drag {
                match target {
                    DragTarget::Sidebar => s.sidebar_w = (base + d.dx).clamp(180.0, 420.0),
                    DragTarget::Panel => s.panel_w = (base - d.dx).clamp(190.0, 420.0),
                }
            }
            if d.phase == Phase::Up {
                s.drag = None;
                s.save_layout();
            }
        })
        .child(el().w(1.0).h_full().fill(p.border))
}
