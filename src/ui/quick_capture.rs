//! Global quick capture: one line that becomes a note under Capturas/.

use crate::ui::type_;
use rune::{El, Key, TextStyle, Tx, col, el, icon, row, text, text_input};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let Some(edit) = &s.quick_capture else {
        return el();
    };
    let t = s.t();
    let field = text_input(edit, type_::scaled(TextStyle::new(16.0, 400.0).lh(22.0)))
        .key("capture-input")
        .autofocus()
        .single_line()
        .w_full()
        .label(t.quick_capture)
        .color(p.text)
        .placeholder(t.quick_capture_placeholder, p.faint)
        .caret(p.accent, p.accent.alpha(0.24))
        .on_edit(|s: &mut State| s.quick_capture.as_mut().expect("quick capture open"))
        .on_submit(|s: &mut State, tx: &mut Tx| s.submit_quick_capture(tx))
        .on_input_key(|s: &mut State, ev: &rune::KeyEvent, _: &mut Tx| {
            if ev.key == Key::Escape {
                s.quick_capture = None;
                true
            } else {
                false
            }
        });

    let panel = col()
        .key("quick-capture")
        .w(540.0)
        .max_w(540.0)
        .gap(10.0)
        .padding(16.0)
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.4))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(icon(&icons::PLUS, 16.0).color(p.accent))
                .child(
                    text(t.quick_capture)
                        .font(type_::title())
                        .color(p.text)
                        .grow(1.0),
                )
                .child(
                    row()
                        .key("capture-close")
                        .role("button")
                        .focusable(true)
                        .label(t.close)
                        .size(26.0, 26.0)
                        .center()
                        .radius(6.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.quick_capture = None)
                        .micro_press()
                        .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
                ),
        )
        .child(field)
        .child(
            text(t.quick_capture_hint)
                .font(type_::section())
                .color(p.faint),
        );

    el().key("capture-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.38))
        .center()
        .modal(true, |s: &mut State| s.quick_capture = None)
        .child(panel)
}
