//! Quick switcher: `⌘O`, fuzzy over note titles, Enter opens the first match.

use crate::ui::type_;
use rune::{Color, El, TextStyle, Tx, col, el, row, text, text_input};

use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let Some(switcher) = &s.switcher else {
        return el();
    };
    let t = s.t();
    let results = s.switcher_results();

    let field = text_input(
        &switcher.query,
        type_::scaled(TextStyle::new(16.0, 400.0).lh(22.0)),
    )
    .key("switcher-input")
    .autofocus()
    .w_full()
    .label(t.search)
    .color(p.text)
    .placeholder(t.search_placeholder, p.faint)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.switcher.as_mut().expect("switcher open").query)
    .on_submit(|s: &mut State, tx: &mut Tx| {
        let query = s
            .switcher
            .as_ref()
            .map(|sw| sw.query.text.trim().to_string())
            .unwrap_or_default();
        let first = s.switcher_results().first().map(|n| n.path.clone());
        s.switcher = None;
        if let Some(path) = first {
            s.open_note(&path, tx);
        } else if !query.is_empty() {
            s.create_named(&query);
        }
    });

    let mut list = col().key("switcher-results").w_full().gap(1.0).padding(6.0);
    if results.is_empty() {
        list = list.child(
            text(t.no_matches)
                .key("switcher-empty")
                .font(type_::section())
                .color(p.faint)
                .wrap(),
        );
    }
    for (i, note) in results.iter().enumerate() {
        let path = note.path.clone();
        let parent = note.path.rsplit_once('/').map(|(dir, _)| dir.to_string());
        let mut labels = col().gap(0.0).grow(1.0).min_w(0.0);
        labels = labels.child(
            text(note.title.clone())
                .font(type_::label())
                .color(p.text)
                .truncate(),
        );
        if let Some(parent) = parent {
            labels = labels.child(
                text(parent)
                    .font(type_::section())
                    .color(p.faint)
                    .truncate(),
            );
        }
        list = list.child(
            row()
                .key(format!("switch-{}-{}", note.path, i))
                .w_full()
                .h(38.0)
                .px(10.0)
                .gap(10.0)
                .center_y()
                .radius(6.0)
                .fill(if i == 0 {
                    p.accent_soft
                } else {
                    Color::BLACK.alpha(0.0)
                })
                .hover(p.hover)
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    s.switcher = None;
                    s.open_note(&path, tx);
                })
                .child(el().key("dot").size(5.0, 5.0).radius(3.0).fill(p.accent))
                .child(labels)
                .child(
                    text(if i == 0 { "↵" } else { "" })
                        .font(type_::section())
                        .color(p.faint),
                ),
        );
    }

    let panel = col()
        .key("switcher")
        .w(560.0)
        .gap(4.0)
        .padding(10.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, Color::BLACK.alpha(0.35))
        .micro_dialog()
        .child(el().px(6.0).py(6.0).child(field))
        .child(el().w_full().h(1.0).fill(p.border))
        .child(list);

    el().key("switcher-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::BLACK.alpha(0.38))
        .center()
        .modal(true, |s: &mut State| s.switcher = None)
        .child(panel)
}
