//! Frontmatter editor: the YAML block at the top of a note.

use crate::ui::type_;
use rune::{El, TextStyle, Tx, col, el, row, text, text_input};

use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let Some(edit) = &s.frontmatter_editor else {
        return el();
    };
    let t = s.t();
    let field = text_input(edit, type_::scaled(TextStyle::new(13.5, 400.0).lh(21.0)))
        .key("frontmatter-input")
        .autofocus()
        .w_full()
        .label(t.edit_properties)
        .color(p.text)
        .caret(p.accent, p.accent.alpha(0.24))
        .on_edit(|s: &mut State| s.frontmatter_editor.as_mut().expect("frontmatter open"));

    let panel = col()
        .key("frontmatter-dialog")
        .w(540.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(text(t.edit_properties).font(type_::title()).color(p.text))
        .child(
            text(t.frontmatter_hint)
                .font(type_::section())
                .color(p.faint)
                .wrap(),
        )
        .child(
            el().w_full()
                .h(220.0)
                .padding(10.0)
                .radius(8.0)
                .fill(p.bg)
                .border(1.0, p.border)
                .child(field),
        )
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(button(
                    "frontmatter-cancel",
                    t.cancel,
                    p,
                    false,
                    |s: &mut State, _| {
                        s.frontmatter_editor = None;
                    },
                ))
                .child(button(
                    "frontmatter-save",
                    t.save,
                    p,
                    true,
                    |s: &mut State, tx| {
                        s.save_frontmatter(tx);
                    },
                )),
        );

    el().key("frontmatter-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| s.frontmatter_editor = None)
        .child(panel)
}

fn button(
    key: &'static str,
    label: &'static str,
    p: &Palette,
    primary: bool,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .h(30.0)
        .px(14.0)
        .center()
        .radius(7.0)
        .fill(if primary { p.accent } else { p.bg })
        .border(if primary { 0.0 } else { 1.0 }, p.border)
        .hover(if primary {
            p.accent.alpha(0.88)
        } else {
            p.hover
        })
        .on_press_tx(f)
        .child(
            text(label)
                .font(type_::label())
                .color(if primary { p.editor } else { p.text }),
        )
}
