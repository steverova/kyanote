//! In-note find/replace bar for Source mode.

use crate::ui::type_;
use rune::{El, TextStyle, Tx, col, el, row, text, text_input};

use crate::icons;
use crate::state::State;
use crate::theme::Palette;

fn toggle_button(
    key: &'static str,
    label: &'static str,
    help: &str,
    on: bool,
    p: &Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    let mut button = row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(help)
        .help(help)
        .h(22.0)
        .px(6.0)
        .center()
        .radius(4.0)
        .on_press(move |s: &mut State| {
            f(s);
            s.find_changed();
        });
    button = if on {
        button.fill(p.accent_soft)
    } else {
        button.hover(p.hover)
    };
    button.child(
        text(label)
            .font(type_::section())
            .color(if on { p.accent } else { p.muted }),
    )
}

pub fn view(s: &State, p: &Palette) -> El {
    let Some(find) = &s.find else {
        return el();
    };
    let t = s.t();
    let style = type_::scaled(TextStyle::new(13.5, 400.0).lh(21.0));
    let count = if find.matches.is_empty() {
        "0 / 0".to_string()
    } else {
        format!("{} / {}", find.current + 1, find.matches.len())
    };

    let query = text_input(&find.query, style)
        .key("find-query")
        .autofocus()
        .single_line()
        .w(220.0)
        .label(t.find_in_note)
        .placeholder(t.find_placeholder, p.faint)
        .color(p.text)
        .caret(p.accent, p.accent.alpha(0.24))
        .on_edit(|s: &mut State| &mut s.find.as_mut().expect("find open").query)
        .on_input_change(|s: &mut State, _: &mut Tx| s.find_changed())
        .on_input_key(|s: &mut State, ev, _: &mut Tx| {
            if ev.key == rune::Key::Escape {
                s.close_find();
                true
            } else {
                false
            }
        })
        .on_submit(|s: &mut State, _: &mut Tx| s.find_step(1));

    let mut bar = row()
        .key("find-bar")
        .w_full()
        .h(38.0)
        .px(8.0)
        .gap(4.0)
        .center_y()
        .fill(p.sidebar)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .child(super::icon_button(
            "find-prev",
            &icons::CHEVRON_UP,
            t.previous,
            p,
            |s: &mut State, _| s.find_step(-1),
        ))
        .child(super::icon_button(
            "find-next",
            &icons::CHEVRON_DOWN,
            t.next,
            p,
            |s: &mut State, _| s.find_step(1),
        ))
        .child(text(count).font(type_::section()).color(p.faint))
        .child(toggle_button(
            "find-case",
            "Aa",
            t.match_case,
            find.case_sensitive,
            p,
            |s| {
                if let Some(find) = &mut s.find {
                    find.case_sensitive = !find.case_sensitive;
                }
            },
        ))
        .child(toggle_button(
            "find-word",
            "ab",
            t.whole_word,
            find.whole_word,
            p,
            |s| {
                if let Some(find) = &mut s.find {
                    find.whole_word = !find.whole_word;
                }
            },
        ))
        .child(query)
        .child(
            row()
                .key("find-replace-toggle")
                .role("button")
                .focusable(true)
                .label(t.replace)
                .h(26.0)
                .px(8.0)
                .center()
                .radius(5.0)
                .fill(if find.show_replace {
                    p.accent_soft
                } else {
                    p.sidebar
                })
                .hover(p.hover)
                .on_press(|s: &mut State| {
                    if let Some(find) = &mut s.find {
                        find.show_replace = !find.show_replace;
                    }
                })
                .child(
                    text(t.replace)
                        .font(type_::section())
                        .color(if find.show_replace { p.accent } else { p.muted }),
                ),
        );

    if find.show_replace {
        let replacement = text_input(&find.replacement, style)
            .key("find-replace")
            .single_line()
            .w(220.0)
            .label(t.replace_placeholder)
            .placeholder(t.replace_placeholder, p.faint)
            .color(p.text)
            .caret(p.accent, p.accent.alpha(0.24))
            .on_edit(|s: &mut State| &mut s.find.as_mut().expect("find open").replacement)
            .on_input_key(|s: &mut State, ev, _: &mut Tx| {
                if ev.key == rune::Key::Escape {
                    s.close_find();
                    true
                } else {
                    false
                }
            })
            .on_submit(|s: &mut State, tx: &mut Tx| s.replace_find(tx));
        bar = bar
            .child(replacement)
            .child(
                row()
                    .key("find-replace-one")
                    .role("button")
                    .focusable(true)
                    .label(t.replace)
                    .h(26.0)
                    .px(8.0)
                    .center()
                    .radius(5.0)
                    .fill(p.bg)
                    .border(1.0, p.border)
                    .hover(p.hover)
                    .on_press_tx(|s: &mut State, tx: &mut Tx| s.replace_find(tx))
                    .child(text(t.replace).font(type_::section()).color(p.muted)),
            )
            .child(
                row()
                    .key("find-replace-all")
                    .role("button")
                    .focusable(true)
                    .label(t.replace_all)
                    .h(26.0)
                    .px(8.0)
                    .center()
                    .radius(5.0)
                    .fill(p.accent)
                    .on_press_tx(|s: &mut State, tx: &mut Tx| s.replace_all_find(tx))
                    .child(text(t.replace_all).font(type_::section()).color(p.editor)),
            );
    }

    bar = bar.child(el().grow(1.0)).child(super::icon_button(
        "find-close",
        &icons::CLOSE,
        t.close,
        p,
        |s: &mut State, _| s.close_find(),
    ));

    col().w_full().child(bar)
}
