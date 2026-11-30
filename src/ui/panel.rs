//! The right panel: backlinks, outgoing links and note properties.

use crate::ui::type_;
use rune::{El, Icon, ScrollSpec, Tx, col, el, icon, row, text};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{MenuTarget, State};
use crate::theme::Palette;

pub fn view(s: &State, p: &Palette) -> El {
    let t = s.t();
    let mut content = col()
        .key("panel-content")
        .w_full()
        .gap(6.0)
        .padding(12.0)
        .micro_controls()
        .instant_changes();

    if s.current.is_none() {
        content = content.child(
            text(t.panel_empty)
                .key("panel-empty")
                .font(type_::section())
                .color(p.faint),
        );
    } else {
        let tags = s.current_tags();
        if !tags.is_empty() {
            content = content.child(section(p, &icons::TAGS, t.tags, tags.len()));
            for tag in tags {
                let target = tag.clone();
                content = content.child(
                    row()
                        .key(format!("tag-{tag}"))
                        .role("button")
                        .focusable(true)
                        .label(format!("#{tag}"))
                        .w_full()
                        .h(26.0)
                        .px(5.0)
                        .gap(6.0)
                        .center_y()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press_tx(move |s: &mut State, _: &mut Tx| s.open_tag_search(&target))
                        .child(icon(&icons::TAG, 12.0).color(p.accent))
                        .child(
                            text(format!("#{tag}"))
                                .font(type_::label())
                                .color(p.text)
                                .truncate(),
                        ),
                );
            }
        }

        let backlinks = s.backlinks();
        content = content.child(section(p, &icons::LINK, t.backlinks, backlinks.len()));
        if backlinks.is_empty() {
            content = content.child(empty(p, t.no_backlinks));
        }
        for note in &backlinks {
            content = content.child(link_row("back", note, p));
        }

        let outgoing = s.outgoing();
        content = content.child(el().h(10.0));
        content = content.child(section(p, &icons::OUTGOING, t.outgoing, outgoing.len()));
        if outgoing.is_empty() {
            content = content.child(empty(p, t.no_outgoing));
        }
        for note in &outgoing {
            content = content.child(link_row("out", note, p));
        }

        if let Some(meta) = s.current_meta() {
            content = content.child(el().h(10.0));
            content = content.child(section(p, &icons::INFO, t.properties, 0));
            content = content.child(prop(p, &icons::FILE, t.path, &meta.path));
            content = content.child(prop(p, &icons::FONT, t.words, &s.word_count().to_string()));
            let front = s.current_frontmatter();
            if front.fields.is_empty() {
                content = content.child(empty(p, t.properties_empty));
            } else {
                for (key, value) in front.fields {
                    content = content.child(prop(p, &icons::TAG, &key, &value));
                }
            }
            content = content.child(
                row()
                    .key("edit-properties")
                    .role("button")
                    .focusable(true)
                    .label(t.edit_properties)
                    .w_full()
                    .h(28.0)
                    .px(6.0)
                    .gap(7.0)
                    .center_y()
                    .radius(5.0)
                    .hover(p.hover)
                    .on_press(|s: &mut State| s.open_frontmatter_editor())
                    .child(icon(&icons::PENCIL, 12.0).color(p.accent))
                    .child(
                        text(t.edit_properties)
                            .font(type_::section())
                            .color(p.muted),
                    ),
            );
        }
    }

    col()
        .key("panel")
        .w(s.panel_w)
        .h_full()
        .fill(p.panel)
        .border_sides([0.0, 0.0, 0.0, 1.0], p.border)
        .child(
            row()
                .key("panel-head")
                .w_full()
                .h(38.0)
                .px(12.0)
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
                .child(icon(&icons::PANEL, 14.0).color(p.accent))
                .child(text(t.panel).font(type_::title()).color(p.text))
                .child(el().grow(1.0))
                .child(text("⌘B").font(type_::section()).color(p.faint)),
        )
        .child(
            content
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .w_full()
                .grow(1.0)
                .min_h(0.0),
        )
}

fn section(p: &Palette, glyph: &'static Icon, title: &str, count: usize) -> El {
    row()
        .key(format!("section-{title}"))
        .w_full()
        .gap(6.0)
        .center_y()
        .child(icon(glyph, 12.0).color(p.accent))
        .child(text(title).font(type_::section()).color(p.faint))
        .child(el().grow(1.0))
        .child(if count > 0 {
            text(count.to_string())
                .font(type_::section())
                .color(p.faint)
        } else {
            text("").font(type_::section())
        })
}

fn link_row(prefix: &str, note: &crate::vault::NoteMeta, p: &Palette) -> El {
    let path = note.path.clone();
    let parent = note.path.rsplit_once('/').map(|(dir, _)| dir.to_string());
    let mut item = row()
        .key(format!("link-{prefix}-{}", note.path))
        .w_full()
        .gap(7.0)
        .center_y()
        .padding(5.0)
        .radius(5.0)
        .hover(p.hover)
        .on_press_tx(move |s: &mut State, tx: &mut Tx| s.open_note(&path, tx))
        .on_secondary_press({
            let path = note.path.clone();
            move |s: &mut State, press, _| {
                s.open_menu(press.x, press.y, MenuTarget::Note(path.clone()));
            }
        })
        .child(icon(&icons::FILE_TEXT, 13.0).color(p.accent));
    let mut labels = col().gap(1.0).grow(1.0).min_w(0.0);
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
    item = item.child(labels);
    item
}

fn empty(p: &Palette, message: &str) -> El {
    text(message)
        .key(format!("empty-{message}"))
        .font(type_::section())
        .color(p.faint.alpha(0.8))
        .wrap()
}

fn prop(p: &Palette, glyph: &'static Icon, key: &str, value: &str) -> El {
    row()
        .key(format!("prop-{key}"))
        .w_full()
        .gap(7.0)
        .padding(4.0)
        .center_y()
        .child(icon(glyph, 12.0).color(p.faint))
        .child(text(key).font(type_::section()).color(p.faint))
        .child(el().grow(1.0))
        .child(text(value).font(type_::section()).color(p.muted).truncate())
}
