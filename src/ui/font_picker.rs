//! System font picker: search the installed families and choose one for the editor.

use crate::ui::type_;
use rune::{El, Icon, ScrollSpec, TextStyle, Tx, col, el, icon, row, text, text_input};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{FontChoice, State};
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let t = s.t();
    let field = text_input(
        &s.font_query,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("font-query")
    .autofocus()
    .single_line()
    .w_full()
    .label(t.choose_font)
    .color(p.text)
    .placeholder(t.font_search, p.faint)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.font_query)
    .on_submit(|s: &mut State, _: &mut Tx| {
        let first = s.filtered_fonts().first().map(|(name, _)| name.clone());
        if let Some(name) = first {
            s.choose_system_font(name);
        }
    });

    let mut list = col().key("font-list").w_full().gap(1.0).padding(4.0);
    let current_default = s.editor_font_name.is_none();
    list = list.child(choice(
        "font-default-sans",
        &icons::FONT,
        t.font_default,
        Some(t.font_sans),
        current_default && s.editor_font == FontChoice::Sans,
        p,
        |s: &mut State, tx| {
            s.set_editor_font(FontChoice::Sans);
            s.apply_font(tx);
        },
    ));
    list = list.child(choice(
        "font-default-mono",
        &icons::FONT,
        t.font_mono,
        None,
        current_default && s.editor_font == FontChoice::Mono,
        p,
        |s: &mut State, tx| {
            s.set_editor_font(FontChoice::Mono);
            s.apply_font(tx);
        },
    ));
    list = list.child(
        el().key("font-sep")
            .w_full()
            .padding(4.0)
            .child(el().h(1.0).w_full().fill(p.border)),
    );
    list = list.child(
        text(t.font_system)
            .key("font-system")
            .font(type_::section())
            .color(p.faint)
            .padding(6.0),
    );
    for (name, mono) in s.filtered_fonts() {
        let name = name.clone();
        let mono = *mono;
        let label = name.clone();
        let selected = s.editor_font_name.as_deref() == Some(name.as_str());
        list = list.child(choice(
            format!("font-{name}"),
            &icons::FONT,
            &label,
            if mono { Some(t.font_mono) } else { None },
            selected,
            p,
            move |s: &mut State, tx| {
                s.choose_system_font(name.clone());
                s.apply_font(tx);
            },
        ));
    }

    let panel = col()
        .key("font-picker")
        .w(500.0)
        .max_w(500.0)
        .gap(10.0)
        .padding(16.0)
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(26.0, 60.0, rune::Color::BLACK.alpha(0.42))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(icon(&icons::FONT, 16.0).color(p.accent))
                .child(
                    text(t.choose_font)
                        .font(type_::title())
                        .color(p.text)
                        .grow(1.0),
                )
                .child(
                    row()
                        .key("font-close")
                        .role("button")
                        .focusable(true)
                        .label(t.cancel)
                        .size(24.0, 24.0)
                        .center()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.font_picker = false)
                        .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
                ),
        )
        .child(el().py(2.0).child(field))
        .child(
            list.scroll(ScrollSpec {
                stick_bottom: false,
            })
            .w_full()
            .h(380.0)
            .min_h(0.0),
        );

    el().key("font-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| s.font_picker = false)
        .child(panel)
}

fn choice(
    key: impl Into<String>,
    glyph: &'static Icon,
    label: &str,
    detail: Option<&str>,
    selected: bool,
    p: &Palette,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let mut item = row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .w_full()
        .h(32.0)
        .px(8.0)
        .gap(9.0)
        .center_y()
        .radius(6.0)
        .hover(p.hover)
        .on_press_tx(f)
        .child(icon(glyph, 14.0).color(if selected { p.accent } else { p.faint }))
        .child(
            text(label.to_string())
                .font(type_::label())
                .color(p.text)
                .truncate()
                .grow(1.0),
        );
    if let Some(detail) = detail {
        item = item.child(
            text(detail.to_string())
                .font(type_::section())
                .color(p.faint),
        );
    }
    if selected {
        item = item.child(icon(&icons::CHECK, 14.0).color(p.accent));
    }
    item
}
