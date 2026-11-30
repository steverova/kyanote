//! Command palette (`⌘P`).

use rune::tok::type_;
use rune::{Color, El, TextStyle, Tx, col, el, icon, row, text, text_input};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let Some(palette) = &s.palette else {
        return el();
    };
    let t = s.t();
    let items = s.palette_items();

    let field = text_input(&palette.query, TextStyle::new(16.0, 400.0).lh(22.0))
        .key("palette-input")
        .autofocus()
        .single_line()
        .w_full()
        .label(t.commands)
        .color(p.text)
        .placeholder(t.command_placeholder, p.faint)
        .caret(p.accent, p.accent.alpha(0.24))
        .on_edit(|s: &mut State| &mut s.palette.as_mut().expect("palette open").query)
        .on_input_key(|s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| s.palette_key(ev, tx))
        .on_submit(|s: &mut State, tx: &mut Tx| {
            let id = s.palette_items().first().map(|command| command.id);
            if let Some(id) = id {
                s.palette = None;
                s.run_command(id, tx);
            }
        });

    let mut list = col().key("palette-results").w_full().gap(1.0).padding(4.0);
    if items.is_empty() {
        list = list.child(
            text(t.search_no_results)
                .key("palette-empty")
                .font(type_::SECTION)
                .color(p.faint)
                .padding(8.0),
        );
    }
    for (index, command) in items.iter().enumerate() {
        let selected = index == palette.selected;
        let id = command.id;
        list = list.child(
            row()
                .key(format!("command-{index}"))
                .role("button")
                .focusable(true)
                .label(command.label.clone())
                .w_full()
                .h(34.0)
                .px(8.0)
                .gap(9.0)
                .center_y()
                .radius(5.0)
                .fill(if selected {
                    p.accent_soft
                } else {
                    Color::BLACK.alpha(0.0)
                })
                .hover(p.hover)
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    s.palette = None;
                    s.run_command(id, tx);
                })
                .child(icon(command.icon, 14.0).color(if selected { p.accent } else { p.muted }))
                .child(
                    text(command.label.clone())
                        .font(type_::LABEL)
                        .color(p.text)
                        .truncate()
                        .grow(1.0),
                )
                .child(text(command.shortcut).font(type_::SECTION).color(p.faint)),
        );
    }

    let panel = col()
        .key("command-palette")
        .w(560.0)
        .max_w(560.0)
        .gap(6.0)
        .padding(10.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .px(6.0)
                .py(4.0)
                .center_y()
                .gap(8.0)
                .child(icon(&icons::COMMAND, 14.0).color(p.accent))
                .child(text(t.commands).font(type_::SECTION).color(p.faint)),
        )
        .child(el().px(6.0).child(field))
        .child(el().w_full().h(1.0).fill(p.border))
        .child(
            list.scroll(rune::ScrollSpec {
                stick_bottom: false,
            })
            .w_full()
            .max_h(380.0)
            .min_h(0.0),
        );

    el().key("palette-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::BLACK.alpha(0.38))
        .center()
        .modal(true, |s: &mut State| s.palette = None)
        .child(panel)
}
