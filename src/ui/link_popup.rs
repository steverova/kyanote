//! Suggestions while typing `[[`: pick a note or create one.

use crate::ui::type_;
use rune::{El, ScrollSpec, Tx, col, el, icon, row, text};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let Some(popup) = &s.link_popup else {
        return el();
    };
    let t = s.t();
    let results = s.link_results();
    let mut list = col().key("link-results").w_full().gap(1.0).padding(4.0);

    if results.is_empty() && !popup.query.is_empty() {
        let label = t.link_create.replace("{}", &popup.query);
        let query = popup.query.clone();
        list = list.child(
            row()
                .key("link-create")
                .role("button")
                .focusable(true)
                .label(label.clone())
                .w_full()
                .h(34.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(5.0)
                .fill(p.accent_soft)
                .hover(p.hover)
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    s.accept_link(Some(query.clone()), tx);
                })
                .child(icon(&icons::PLUS, 14.0).color(p.accent))
                .child(
                    text(label)
                        .font(type_::label())
                        .color(p.text)
                        .truncate()
                        .grow(1.0),
                ),
        );
    } else if results.is_empty() {
        list = list.child(
            text(t.link_none)
                .key("link-none")
                .font(type_::section())
                .color(p.faint)
                .padding(8.0),
        );
    }

    for (index, note) in results.iter().enumerate() {
        let target = s.link_target(note);
        let selected = index == popup.selected;
        let parent = note.path.rsplit_once('/').map(|(dir, _)| dir.to_string());
        list = list.child(
            row()
                .key(format!("link-option-{}", note.path))
                .role("button")
                .focusable(true)
                .label(note.title.clone())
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
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    s.accept_link(Some(target.clone()), tx);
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
                        .child(
                            text(note.title.clone())
                                .font(type_::label())
                                .color(p.text)
                                .truncate(),
                        )
                        .children(parent.map(|parent| {
                            text(parent)
                                .font(type_::section())
                                .color(p.faint)
                                .truncate()
                        })),
                )
                .child(if selected {
                    text("↵").font(type_::section()).color(p.faint)
                } else {
                    text("").font(type_::section())
                }),
        );
    }

    let panel = col()
        .key("link-popup")
        .w(380.0)
        .max_w(380.0)
        .gap(4.0)
        .padding(6.0)
        .radius(10.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(20.0, 40.0, rune::Color::BLACK.alpha(0.36))
        .micro_popover()
        .child(
            row()
                .w_full()
                .h(24.0)
                .px(6.0)
                .center_y()
                .gap(6.0)
                .child(icon(&icons::LINK, 12.0).color(p.accent))
                .child(text(t.link_hint).font(type_::section()).color(p.faint)),
        )
        .child(
            list.scroll(ScrollSpec {
                stick_bottom: false,
            })
            .w_full()
            .max_h(260.0)
            .min_h(0.0),
        );

    el().key("link-popup-layer")
        .label(t.link_hint)
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.02))
        .on_press(|s: &mut State| s.link_popup = None)
        .child(panel.on_press(|_: &mut State| {}).pin(
            Some(s.sidebar_w + 24.0),
            None,
            None,
            Some(46.0),
        ))
}
