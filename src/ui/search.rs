//! Full-text and `#tag` search across the vault.

use crate::ui::type_;
use rune::{El, ScrollSpec, TextStyle, Tx, col, el, icon, row, text, text_input};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let Some(search) = &s.search else { return el() };
    let t = s.t();

    let field = text_input(
        &search.query,
        type_::scaled(TextStyle::new(16.0, 400.0).lh(22.0)),
    )
    .key("search-input")
    .autofocus()
    .single_line()
    .w_full()
    .label(t.search_all)
    .color(p.text)
    .placeholder(t.search_all_placeholder, p.faint)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.search.as_mut().expect("search open").query)
    .on_input_change(|s: &mut State, _: &mut Tx| s.search_changed())
    .on_input_key(|s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| s.search_key(ev, tx))
    .on_submit(|s: &mut State, tx: &mut Tx| {
        let path = s
            .search
            .as_ref()
            .and_then(|search| search.hits.first())
            .map(|hit| hit.path.clone());
        if let Some(path) = path {
            s.search = None;
            s.open_note(&path, tx);
        }
    });

    let replace_field = text_input(
        &search.replace,
        type_::scaled(TextStyle::new(14.0, 400.0).lh(20.0)),
    )
    .key("search-replace")
    .single_line()
    .w_full()
    .label(t.replace_hint)
    .color(p.text)
    .placeholder(t.replace_hint, p.faint)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.search.as_mut().expect("search open").replace)
    .on_input_change(|s: &mut State, _: &mut Tx| {
        if let Some(search) = &mut s.search {
            search.confirm_replace = false;
        }
    })
    .on_submit(|s: &mut State, tx: &mut Tx| s.replace_all(tx));

    let confirm_replace = search.confirm_replace;
    let replace_button = row()
        .key("replace-all")
        .role("button")
        .focusable(true)
        .label(if confirm_replace {
            t.confirm_replace
        } else {
            t.replace_all
        })
        .h(28.0)
        .px(9.0)
        .gap(5.0)
        .center_y()
        .radius(6.0)
        .fill(if confirm_replace {
            p.danger.alpha(0.18)
        } else {
            p.accent_soft
        })
        .hover(p.hover)
        .on_press_tx(|s: &mut State, tx: &mut Tx| s.replace_all(tx))
        .micro_press()
        .child(icon(&icons::SWITCH, 13.0).color(if confirm_replace { p.danger } else { p.accent }))
        .child(
            text(if confirm_replace {
                t.confirm_replace
            } else {
                t.replace_all
            })
            .font(type_::label())
            .color(if confirm_replace { p.danger } else { p.accent }),
        );

    let query = search.query.text.trim().to_string();
    let mut results = col().key("search-results").w_full().gap(1.0).padding(4.0);
    if let Some(scope) = search.scope.clone() {
        results = results.child(
            row()
                .key("search-scope")
                .w_full()
                .h(28.0)
                .px(8.0)
                .gap(6.0)
                .center_y()
                .radius(6.0)
                .fill(p.accent_soft)
                .child(icon(&icons::FOLDER, 12.0).color(p.accent))
                .child(
                    text(format!("{}: {scope}", t.search_scope))
                        .font(type_::section())
                        .color(p.text)
                        .truncate()
                        .grow(1.0),
                )
                .child(
                    row()
                        .key("search-scope-clear")
                        .role("button")
                        .focusable(true)
                        .label(t.close)
                        .size(20.0, 20.0)
                        .center()
                        .radius(4.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| {
                            if let Some(search) = &mut s.search {
                                search.scope = None;
                            }
                            s.search_changed();
                        })
                        .child(icon(&icons::CLOSE, 11.0).color(p.faint)),
                ),
        );
    }

    if query.is_empty() {
        let tags = s.all_tags();
        if tags.is_empty() {
            results = results.child(hint(p, t.search_hint));
        } else {
            results = results.child(
                text(t.tags)
                    .key("search-tags-head")
                    .font(type_::section())
                    .color(p.faint)
                    .padding(6.0),
            );
            for (tag, count) in tags.into_iter().take(24) {
                let target = tag.clone();
                results = results.child(
                    row()
                        .key(format!("search-tag-{tag}"))
                        .role("button")
                        .focusable(true)
                        .label(format!("#{tag}"))
                        .w_full()
                        .h(30.0)
                        .px(8.0)
                        .gap(8.0)
                        .center_y()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press_tx(move |s: &mut State, _: &mut Tx| s.open_tag_search(&target))
                        .child(icon(&icons::HASH, 13.0).color(p.accent))
                        .child(
                            text(format!("#{tag}"))
                                .font(type_::label())
                                .color(p.text)
                                .grow(1.0),
                        )
                        .child(
                            text(count.to_string())
                                .font(type_::section())
                                .color(p.faint),
                        ),
                );
            }
        }
    } else if search.hits.is_empty() {
        results = results.child(hint(
            p,
            if search.loading {
                t.search_loading
            } else {
                t.search_no_results
            },
        ));
    } else {
        for (index, hit) in search.hits.iter().enumerate() {
            let path = hit.path.clone();
            let selected = index == search.selected;
            let parent = hit.path.rsplit_once('/').map(|(dir, _)| dir.to_string());
            let mut labels = col().gap(0.0).grow(1.0).min_w(0.0);
            labels = labels.child(
                text(format!(
                    "{}{}",
                    hit.title,
                    if hit.line > 0 {
                        format!("  ·  línea {}", hit.line)
                    } else {
                        String::new()
                    }
                ))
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
            if !hit.snippet.is_empty() && hit.line > 0 {
                labels = labels.child(
                    text(hit.snippet.clone())
                        .font(type_::section())
                        .color(p.muted)
                        .truncate(),
                );
            }
            results = results.child(
                row()
                    .key(format!("search-hit-{index}"))
                    .role("button")
                    .focusable(true)
                    .label(hit.title.clone())
                    .w_full()
                    .h(52.0)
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
                        s.search = None;
                        s.open_note(&path, tx);
                    })
                    .child(icon(&icons::FILE_TEXT, 14.0).color(if selected {
                        p.accent
                    } else {
                        p.faint
                    }))
                    .child(labels)
                    .child(if selected {
                        text("↵").font(type_::section()).color(p.faint)
                    } else {
                        text("").font(type_::section())
                    }),
            );
        }
    }

    let panel = col()
        .key("search")
        .w(620.0)
        .max_w(620.0)
        .gap(8.0)
        .padding(12.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 52.0, rune::Color::BLACK.alpha(0.4))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(icon(&icons::SEARCH, 16.0).color(p.accent))
                .child(
                    text(t.search_all)
                        .font(type_::title())
                        .color(p.text)
                        .grow(1.0),
                )
                .child(
                    row()
                        .key("search-close")
                        .role("button")
                        .focusable(true)
                        .label(t.cancel)
                        .size(24.0, 24.0)
                        .center()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.search = None)
                        .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
                ),
        )
        .child(el().py(2.0).child(field))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(icon(&icons::SWITCH, 14.0).color(p.faint))
                .child(replace_field.grow(1.0))
                .child(replace_button),
        )
        .children(confirm_replace.then(|| {
            text(t.confirm_replace_hint)
                .key("replace-hint")
                .font(type_::section())
                .color(p.danger)
                .padding(4.0)
        }))
        .child(
            results
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .w_full()
                .h(300.0)
                .min_h(0.0),
        );

    el().key("search-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| s.search = None)
        .child(panel)
}

fn hint(p: &Palette, message: &str) -> El {
    text(message)
        .key("search-hint")
        .font(type_::section())
        .color(p.faint)
        .padding(8.0)
}
