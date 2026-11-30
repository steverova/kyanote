//! Hybrid view: every top-level block is rendered like preview; clicking one edits only that
//! block. Tables open the grid editor instead of showing pipe syntax.

use rune::tok::type_;
use rune::{El, Family, ScrollSpec, TextStyle, Tx, col, el, row, text, text_input};

use crate::blocks;
use crate::state::{Mode, State};
use crate::theme::Palette;

pub fn view(s: &State, p: &Palette, dark: bool) -> El {
    let t = s.t();
    let front = crate::frontmatter::parse(&s.editor.text);
    let base = front.as_ref().map(|front| front.range.end).unwrap_or(0);
    let source = &s.editor.text[base..];
    let ranges = blocks::ranges(source);

    if ranges.is_empty() {
        return col()
            .key("hybrid-empty")
            .w_full()
            .h_full()
            .center()
            .gap(10.0)
            .child(text(t.hybrid_empty).font(type_::BODY).color(p.faint))
            .child(
                row()
                    .key("hybrid-source")
                    .role("button")
                    .label(t.source_mode)
                    .h(28.0)
                    .px(12.0)
                    .center()
                    .radius(6.0)
                    .fill(p.accent_soft)
                    .on_press(|s: &mut State| s.set_mode(Mode::Source))
                    .child(text(t.source_mode).font(type_::LABEL).color(p.accent)),
            );
    }

    let mut pane = col().key("hybrid-blocks").w_full().gap(2.0).padding(24.0);
    if s.readable_width {
        pane = pane.max_w(760.0);
    }
    for (index, range) in ranges.iter().enumerate() {
        let absolute = base + range.start..base + range.end;
        let block_source = &source[range.clone()];
        if s.table_editor
            .as_ref()
            .is_some_and(|editor| editor.inline && editor.block == Some(index))
        {
            pane = pane.child(super::table_editor::inline_view(s, p));
            continue;
        }
        if s.hybrid_active == Some(index) {
            let field = text_input(
                &s.hybrid_edit,
                TextStyle::new(14.5, 400.0).lh(23.0).family(Family::Mono),
            )
            .key("hybrid-editor")
            .w_full()
            .color(p.text)
            .caret(p.accent, p.accent.alpha(0.24))
            .on_edit(|s: &mut State| &mut s.hybrid_edit)
            .on_input_change(|s: &mut State, _: &mut Tx| s.hybrid_changed())
            .on_input_paste(|s: &mut State, content, _: &mut Tx| {
                content
                    .image()
                    .is_some_and(|image| s.paste_image(image.png().to_vec()))
            })
            .on_input_key(|s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| {
                if ev.key == rune::Key::Escape {
                    s.hybrid_active = None;
                    true
                } else if ev.is_command('z') {
                    if ev.mods.shift {
                        s.redo(tx);
                    } else {
                        s.undo(tx);
                    }
                    true
                } else {
                    false
                }
            })
            .on_submit(|s: &mut State, _: &mut Tx| {
                s.hybrid_edit.insert("\n");
                s.hybrid_changed();
            });
            pane = pane.child(
                col()
                    .key(format!("hybrid-edit-{index}"))
                    .w_full()
                    .gap(4.0)
                    .padding(10.0)
                    .radius(8.0)
                    .fill(p.card)
                    .border(1.0, p.accent)
                    .child(
                        row().w_full().justify_end().child(
                            text("✓")
                                .key("hybrid-done")
                                .role("button")
                                .label(t.save)
                                .font(type_::LABEL)
                                .color(p.accent)
                                .on_press(|s: &mut State| s.close_hybrid()),
                        ),
                    )
                    .child(field),
            );
        } else {
            let rendered = super::markdown::render(s, p, dark, block_source, false);
            let target = absolute.clone();
            pane = pane.child(
                el().key(format!("hybrid-block-{index}"))
                    .w_full()
                    .padding(6.0)
                    .radius(6.0)
                    .hover(p.hover)
                    .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                        s.activate_hybrid(index, target.clone(), tx);
                    })
                    .child(rendered),
            );
        }
    }

    col()
        .key("hybrid")
        .w_full()
        .h_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(row().w_full().justify_center().child(pane))
}
