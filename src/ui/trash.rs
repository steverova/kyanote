//! Vault trash: restore deleted notes and folders, or empty the trash.

use crate::ui::type_;
use rune::{El, col, el, icon, row, text};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let t = s.t();
    let mut list = col().key("trash-list").w_full().gap(2.0);
    if s.trash_entries.is_empty() {
        list = list.child(
            text(t.trash_empty)
                .font(type_::body())
                .color(p.faint)
                .padding(18.0),
        );
    }
    for entry in &s.trash_entries {
        let id = entry.id.clone();
        let kind = if entry.folder {
            &icons::FOLDER
        } else {
            &icons::FILE_TEXT
        };
        list = list.child(
            row()
                .key(format!("trash-{}", entry.id))
                .w_full()
                .h(38.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .hover(p.hover)
                .child(icon(kind, 14.0).color(p.muted))
                .child(
                    text(entry.original.clone())
                        .font(type_::section())
                        .color(p.text)
                        .truncate()
                        .grow(1.0),
                )
                .child(
                    row()
                        .key(format!("trash-restore-{}", entry.id))
                        .role("button")
                        .focusable(true)
                        .label(t.restore)
                        .h(26.0)
                        .px(9.0)
                        .center()
                        .radius(5.0)
                        .fill(p.accent_soft)
                        .on_press(move |s: &mut State| s.restore_trash(&id))
                        .micro_press()
                        .child(text(t.restore).font(type_::section()).color(p.accent)),
                ),
        );
    }

    let panel = col()
        .key("trash")
        .w(560.0)
        .h(420.0)
        .gap(10.0)
        .padding(16.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.4))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(icon(&icons::TRASH, 16.0).color(p.accent))
                .child(text(t.trash).font(type_::title()).color(p.text).grow(1.0))
                .child(
                    row()
                        .key("trash-empty")
                        .role("button")
                        .focusable(true)
                        .label(t.empty_trash)
                        .h(26.0)
                        .px(9.0)
                        .center()
                        .radius(5.0)
                        .fill(p.bg)
                        .border(1.0, p.border)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.empty_trash())
                        .child(text(t.empty_trash).font(type_::section()).color(p.muted)),
                )
                .child(
                    row()
                        .key("trash-close")
                        .role("button")
                        .focusable(true)
                        .label(t.close)
                        .size(24.0, 24.0)
                        .center()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.close_trash())
                        .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
                ),
        )
        .child(
            el().key("trash-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(rune::ScrollSpec {
                    stick_bottom: false,
                })
                .child(list),
        );

    el().key("trash-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| s.close_trash())
        .child(panel)
}
