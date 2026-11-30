//! “Link to note” modal: search the vault, pick a note and optionally add visible text.

use crate::ui::type_;
use rune::{El, Key, ScrollSpec, TextStyle, Tx, col, el, icon, row, text, text_input};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let Some(dialog) = &s.note_link_dialog else {
        return el();
    };
    let t = s.t();
    let results = s.note_link_results();
    let count = results.len();

    let query = text_input(
        &dialog.query,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("note-link-query")
    .autofocus()
    .single_line()
    .w_full()
    .label(t.wikilink)
    .placeholder(t.link_hint, p.faint)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.note_link_dialog.as_mut().expect("note link open").query)
    .on_input_change(|s: &mut State, _: &mut Tx| {
        if let Some(dialog) = &mut s.note_link_dialog {
            dialog.selected = 0;
        }
    })
    .on_input_key(move |s: &mut State, ev, tx| match ev.key {
        Key::Up | Key::Down if count > 0 => {
            if let Some(dialog) = &mut s.note_link_dialog {
                dialog.selected = if ev.key == Key::Up {
                    (dialog.selected + count - 1) % count
                } else {
                    (dialog.selected + 1) % count
                };
            }
            true
        }
        Key::Enter | Key::Tab if count > 0 => {
            s.submit_note_link(tx);
            true
        }
        _ => false,
    });

    let display = text_input(
        &dialog.display,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("note-link-display")
    .single_line()
    .w_full()
    .label(t.link_text_placeholder)
    .placeholder(t.link_text_placeholder, p.faint)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.note_link_dialog.as_mut().expect("note link open").display)
    .on_submit(|s: &mut State, tx: &mut Tx| s.submit_note_link(tx));

    let mut list = col().key("note-link-results").w_full().gap(1.0);
    if results.is_empty() {
        list = list.child(
            text(t.link_none)
                .font(type_::section())
                .color(p.faint)
                .padding(10.0),
        );
    }
    for (index, note) in results.iter().enumerate() {
        let selected = index == dialog.selected;
        let title = note.title.clone();
        let query_title = title.clone();
        let parent = note.path.rsplit_once('/').map(|(dir, _)| dir.to_string());
        list = list.child(
            row()
                .key(format!("note-link-option-{}", note.path))
                .role("button")
                .focusable(true)
                .label(title.clone())
                .w_full()
                .h(38.0)
                .px(8.0)
                .gap(9.0)
                .center_y()
                .radius(5.0)
                .fill(if selected {
                    p.accent_soft
                } else {
                    rune::Color::BLACK.alpha(0.0)
                })
                .hover(p.hover)
                .on_press(move |s: &mut State| {
                    if let Some(dialog) = &mut s.note_link_dialog {
                        dialog.selected = index;
                        dialog.query = rune::TextEdit::new(query_title.clone());
                    }
                })
                .child(icon(&icons::FILE_TEXT, 14.0).color(if selected {
                    p.accent
                } else {
                    p.faint
                }))
                .child(
                    col()
                        .gap(0.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(text(title).font(type_::label()).color(p.text).truncate())
                        .children(parent.map(|parent| {
                            text(parent)
                                .font(type_::section())
                                .color(p.faint)
                                .truncate()
                        })),
                ),
        );
    }

    let panel = col()
        .key("note-link-dialog")
        .w(520.0)
        .max_h(620.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(icon(&icons::LINK2, 16.0).color(p.accent))
                .child(
                    text(t.wikilink)
                        .font(type_::title())
                        .color(p.text)
                        .grow(1.0),
                ),
        )
        .child(query)
        .child(
            el().key("note-link-scroll")
                .w_full()
                .max_h(300.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(list),
        )
        .child(display)
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(button(
                    "note-link-cancel",
                    t.cancel,
                    p,
                    false,
                    |s: &mut State, _| s.note_link_dialog = None,
                ))
                .child(button(
                    "note-link-insert",
                    t.insert,
                    p,
                    true,
                    |s: &mut State, tx| s.submit_note_link(tx),
                )),
        );

    el().key("note-link-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| s.note_link_dialog = None)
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
        .border(1.0, if primary { p.accent } else { p.border })
        .hover(if primary {
            p.accent.alpha(0.88)
        } else {
            p.hover
        })
        .on_press_tx(f)
        .micro_press()
        .child(
            text(label)
                .font(type_::label())
                .color(if primary { p.editor } else { p.text }),
        )
}
