//! Grid editor for a GFM table: each cell is a text field.
//!
//! The same grid is used as a modal in Source mode and inline inside a Hybrid block.

use crate::ui::type_;
use rune::{El, Key, TextStyle, Tx, col, el, icon, row, text, text_input};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    if s.table_editor.as_ref().is_none_or(|editor| editor.inline) {
        return el();
    }
    el().key("table-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| s.table_editor = None)
        .child(panel(s, p))
}

/// The table editor rendered in place inside a Hybrid block.
pub fn inline_view(s: &State, p: &Palette) -> El {
    col()
        .key("inline-table")
        .w_full()
        .padding(6.0)
        .child(panel(s, p))
}

fn panel(s: &State, p: &Palette) -> El {
    let Some(editor) = &s.table_editor else {
        return el();
    };
    let t = s.t();
    let columns = editor.header.len().max(1);
    let style = type_::scaled(TextStyle::new(13.0, 400.0).lh(20.0));

    let mut head = row().gap(3.0);
    for column in 0..columns {
        head = head.child(
            text_input(&editor.header[column], style)
                .key(format!("table-head-{column}"))
                .single_line()
                .w(150.0)
                .label(format!("{} 1:{}", t.table, column + 1))
                .color(p.text)
                .on_edit(move |s: &mut State| {
                    &mut s.table_editor.as_mut().expect("table open").header[column]
                })
                .on_input_key(move |s: &mut State, ev, tx| {
                    if ev.key == Key::Escape {
                        s.table_editor = None;
                        true
                    } else if ev.key == Key::Tab {
                        s.table_tab(None, column, ev.mods.shift, tx);
                        true
                    } else {
                        false
                    }
                }),
        );
    }

    let mut body = col().gap(3.0);
    for (index, row_edits) in editor.rows.iter().enumerate() {
        let mut line = row().gap(3.0);
        for (column, cell) in row_edits.iter().enumerate() {
            line = line.child(
                text_input(cell, style)
                    .key(format!("table-{index}-{column}"))
                    .single_line()
                    .w(150.0)
                    .label(format!("{} {}:{}", t.table, index + 2, column + 1))
                    .color(p.text)
                    .on_edit(move |s: &mut State| {
                        &mut s.table_editor.as_mut().expect("table open").rows[index][column]
                    })
                    .on_input_key(move |s: &mut State, ev, tx| {
                        if ev.key == Key::Escape {
                            s.table_editor = None;
                            true
                        } else if ev.key == Key::Tab {
                            s.table_tab(Some(index), column, ev.mods.shift, tx);
                            true
                        } else {
                            false
                        }
                    }),
            );
        }
        body = body.child(line);
    }

    col()
        .key("table-editor")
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
                .child(icon(&icons::TABLE, 16.0).color(p.accent))
                .child(
                    text(t.edit_table)
                        .font(type_::title())
                        .color(p.text)
                        .grow(1.0),
                )
                .child(
                    row()
                        .key("table-close")
                        .role("button")
                        .focusable(true)
                        .label(t.cancel)
                        .size(24.0, 24.0)
                        .center()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.table_editor = None)
                        .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
                ),
        )
        .child(
            el().key("table-grid-scroll")
                .w_full()
                .scroll_x()
                .max_w(820.0)
                .child(
                    col()
                        .key("table-grid")
                        .gap(3.0)
                        .child(head)
                        .child(el().w_full().h(1.0).fill(p.border))
                        .child(body),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(6.0)
                .child(
                    row()
                        .key("table-add-row")
                        .role("button")
                        .focusable(true)
                        .label(t.add_row)
                        .h(28.0)
                        .px(10.0)
                        .center()
                        .radius(6.0)
                        .fill(p.bg)
                        .border(1.0, p.border)
                        .hover(p.hover)
                        .on_press(|s: &mut State| {
                            if let Some(editor) = &mut s.table_editor {
                                let width = editor.header.len();
                                editor
                                    .rows
                                    .push((0..width).map(|_| rune::TextEdit::new("")).collect());
                            }
                        })
                        .child(text(t.add_row).font(type_::section()).color(p.muted)),
                )
                .child(
                    row()
                        .key("table-add-column")
                        .role("button")
                        .focusable(true)
                        .label(t.add_column)
                        .h(28.0)
                        .px(10.0)
                        .center()
                        .radius(6.0)
                        .fill(p.bg)
                        .border(1.0, p.border)
                        .hover(p.hover)
                        .on_press(|s: &mut State| {
                            if let Some(editor) = &mut s.table_editor {
                                editor.header.push(rune::TextEdit::new(""));
                                for line in &mut editor.rows {
                                    line.push(rune::TextEdit::new(""));
                                }
                            }
                        })
                        .child(text(t.add_column).font(type_::section()).color(p.muted)),
                )
                .child(el().grow(1.0))
                .child(
                    row()
                        .key("table-cancel")
                        .role("button")
                        .focusable(true)
                        .label(t.cancel)
                        .h(28.0)
                        .px(12.0)
                        .center()
                        .radius(6.0)
                        .fill(p.bg)
                        .border(1.0, p.border)
                        .on_press(|s: &mut State| s.table_editor = None)
                        .child(text(t.cancel).font(type_::label()).color(p.text)),
                )
                .child(
                    row()
                        .key("table-save")
                        .role("button")
                        .focusable(true)
                        .label(t.save)
                        .h(28.0)
                        .px(12.0)
                        .center()
                        .radius(6.0)
                        .fill(p.accent)
                        .on_press_tx(|s: &mut State, tx: &mut Tx| s.save_table(tx))
                        .child(text(t.save).font(type_::label()).color(p.editor)),
                ),
        )
}
