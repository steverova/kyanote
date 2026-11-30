//! Read-only notes table over the index: title, tags, aliases and modified time.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::ui::type_;
use rune::{El, TextStyle, Tx, col, el, row, text, text_input};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let t = s.t();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or(0);
    let notes = s.bases_notes();
    let style = TextStyle::new(14.0, 400.0).lh(21.0);
    let field = text_input(&s.bases_query, style)
        .key("bases-query")
        .autofocus()
        .single_line()
        .w_full()
        .label(t.bases)
        .placeholder(t.bases_placeholder, p.faint)
        .color(p.text)
        .caret(p.accent, p.accent.alpha(0.24))
        .on_edit(|s: &mut State| &mut s.bases_query);

    let header = row()
        .key("bases-head")
        .w_full()
        .h(28.0)
        .px(8.0)
        .gap(10.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .children(
            [
                (t.notes, 0.38),
                (t.tags, 0.22),
                (t.aliases, 0.20),
                (t.modified, 0.20),
            ]
            .into_iter()
            .map(|(label, weight)| {
                text(label)
                    .font(type_::section())
                    .color(p.faint)
                    .w(0.0)
                    .grow(weight)
                    .min_w(0.0)
            }),
        );

    let mut rows = col().key("bases-rows").w_full().gap(1.0);
    if notes.is_empty() {
        rows = rows.child(
            text(t.bases_placeholder)
                .font(type_::body())
                .color(p.faint)
                .padding(18.0),
        );
    }
    for note in notes {
        let path = note.path.clone();
        let age = age(now.saturating_sub(note.modified));
        let tags = note
            .tags
            .iter()
            .map(|tag| format!("#{tag}"))
            .collect::<Vec<_>>()
            .join(" ");
        let aliases = note.aliases.join(", ");
        rows = rows.child(
            row()
                .key(format!("bases-row-{}", note.path))
                .role("button")
                .focusable(true)
                .label(format!("{} {}", note.title, path))
                .w_full()
                .h(34.0)
                .px(8.0)
                .gap(10.0)
                .center_y()
                .radius(5.0)
                .hover(p.hover)
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    s.bases_open = false;
                    s.open_note(&path, tx);
                })
                .child(cell(note.title.clone(), 0.38, p.text))
                .child(cell(tags, 0.22, p.accent))
                .child(cell(aliases, 0.20, p.muted))
                .child(cell(age, 0.20, p.faint)),
        );
    }

    let panel = col()
        .key("bases")
        .w(920.0)
        .h(620.0)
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
                .gap(8.0)
                .center_y()
                .child(rune::icon(&icons::TABLE, 16.0).color(p.accent))
                .child(text(t.bases).font(type_::title()).color(p.text).grow(1.0))
                .child(
                    row()
                        .key("bases-close")
                        .role("button")
                        .focusable(true)
                        .label(t.close)
                        .size(24.0, 24.0)
                        .center()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.close_bases())
                        .child(rune::icon(&icons::CLOSE, 14.0).color(p.faint)),
                ),
        )
        .child(field)
        .child(header)
        .child(
            el().key("bases-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(rune::ScrollSpec {
                    stick_bottom: false,
                })
                .child(rows),
        );

    el().key("bases-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| s.close_bases())
        .child(panel)
}

fn cell(value: String, weight: f32, color: rune::Color) -> El {
    text(value)
        .font(type_::section())
        .color(color)
        .truncate()
        .w(0.0)
        .grow(weight)
        .min_w(0.0)
}

fn age(seconds: u64) -> String {
    if seconds < 60 {
        "now".into()
    } else if seconds < 3_600 {
        format!("{}m", seconds / 60)
    } else if seconds < 86_400 {
        format!("{}h", seconds / 3_600)
    } else {
        format!("{}d", seconds / 86_400)
    }
}
