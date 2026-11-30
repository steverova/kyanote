//! Inline grid editor for a GFM table: each cell is a text field and edits reach the Markdown
//! immediately, so the table never opens a modal or needs a Save step.

use rune::{El, Key, TextStyle, Tx, col, el, row, text, text_input};

use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;
use crate::ui::type_;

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
    let style = TextStyle::new(14.0, 400.0).lh(22.4);
    let head_style = TextStyle::new(14.0, 600.0).lh(22.4);

    let mut head = row().w_full().gap(3.0);
    for column in 0..columns {
        head = head.child(
            text_input(&editor.header[column], head_style)
                .key(format!("table-head-{column}"))
                .single_line()
                .grow(1.0)
                .min_w(80.0)
                .label(format!("{} 1:{}", t.table, column + 1))
                .color(p.text)
                .caret(p.accent, p.accent.alpha(0.24))
                .on_edit(move |s: &mut State| {
                    &mut s.table_editor.as_mut().expect("table open").header[column]
                })
                .on_input_change(|s: &mut State, _: &mut Tx| s.sync_inline_table())
                .on_input_key(move |s: &mut State, ev, tx| {
                    if ev.key == Key::Escape {
                        s.sync_inline_table();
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

    let mut body = col().w_full().gap(3.0);
    for (index, row_edits) in editor.rows.iter().enumerate() {
        let mut line = row().w_full().gap(3.0);
        for (column, cell) in row_edits.iter().enumerate() {
            line = line.child(
                text_input(cell, style)
                    .key(format!("table-{index}-{column}"))
                    .single_line()
                    .grow(1.0)
                    .min_w(80.0)
                    .label(format!("{} {}:{}", t.table, index + 2, column + 1))
                    .color(p.text)
                    .caret(p.accent, p.accent.alpha(0.24))
                    .on_edit(move |s: &mut State| {
                        &mut s.table_editor.as_mut().expect("table open").rows[index][column]
                    })
                    .on_input_change(|s: &mut State, _: &mut Tx| s.sync_inline_table())
                    .on_input_key(move |s: &mut State, ev, tx| {
                        if ev.key == Key::Escape {
                            s.sync_inline_table();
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

    let tools = row()
        .key("table-tools")
        .w_full()
        .center_y()
        .gap(6.0)
        .child(tool("table-add-row", t.add_row, p, |s: &mut State| {
            if let Some(editor) = &mut s.table_editor {
                let width = editor.header.len();
                editor
                    .rows
                    .push((0..width).map(|_| rune::TextEdit::new("")).collect());
            }
            s.sync_inline_table();
        }))
        .child(tool(
            "table-add-column",
            t.add_column,
            p,
            |s: &mut State| {
                if let Some(editor) = &mut s.table_editor {
                    editor.header.push(rune::TextEdit::new(""));
                    for line in &mut editor.rows {
                        line.push(rune::TextEdit::new(""));
                    }
                }
                s.sync_inline_table();
            },
        ))
        .child(el().grow(1.0))
        .child(
            text("Tab · ⇧Tab")
                .font(type_::section())
                .color(p.faint.alpha(0.8)),
        );

    col()
        .key("table-editor")
        .w_full()
        .gap(4.0)
        .child(
            el().key("table-grid-scroll").w_full().scroll_x().child(
                col()
                    .key("table-grid")
                    .w_full()
                    .gap(3.0)
                    .child(head)
                    .child(el().w_full().h(1.0).fill(p.border))
                    .child(body),
            ),
        )
        .child(tools)
}

fn tool(
    key: &'static str,
    label: &'static str,
    p: &Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .h(24.0)
        .px(8.0)
        .center()
        .radius(5.0)
        .fill(p.bg)
        .border(1.0, p.border)
        .hover(p.hover)
        .on_press(f)
        .micro_press()
        .child(text(label).font(type_::section()).color(p.muted))
}
