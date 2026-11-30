//! Shared Markdown rendering for preview and hybrid blocks.

use std::collections::HashMap;
use std::time::Duration;

use rune::tok::type_;
use rune::{El, Image, Tx, col, el, icon, row, text};
use rune_kit::{Markdown, MarkdownStyle};

use crate::icons;
use crate::motion::{MicroMotion, copy_feedback};
use crate::state::State;
use crate::theme::Palette;
use crate::wikilink;

pub fn render(s: &State, p: &Palette, dark: bool, source: &str, interactive_tasks: bool) -> El {
    let copy_label = s.t().copy_code;
    let copied_label = s.t().code_copied;
    let copied_code = s.copied_code;
    let palette = *p;
    let note = s.current.clone().unwrap_or_default();
    let prefix = format!("{note}\u{1f}");
    let images: HashMap<String, Image> = s
        .images
        .iter()
        .filter_map(|(key, entry)| {
            let src = key.strip_prefix(&prefix)?;
            entry.image.clone().map(|image| (src.to_string(), image))
        })
        .collect();
    let style = MarkdownStyle::neutral(dark)
        .link(p.accent)
        .heading_color(p.accent)
        .rule(p.accent.alpha(0.35))
        .quote(p.accent.alpha(0.6), 3.0, 14.0, p.muted);
    let mut markdown = Markdown::new(wikilink::to_markdown(source))
        .selectable(true)
        .copy_source(true)
        .image_frame(|block, frame| {
            let src = frame.src.to_string();
            let block = block.image_menu(rune::ImageMenu::new(frame.image).address(frame.src));
            if src.starts_with("http://") || src.starts_with("https://") {
                block.on_press_tx(move |_: &mut State, tx: &mut Tx| {
                    let _ = tx.open_url(&src);
                })
            } else {
                block
            }
        })
        .images(move |src| {
            images
                .get(src)
                .cloned()
                .or_else(|| images.get(&wikilink::decode(src)).cloned())
        })
        .on_link_tx(|s: &mut State, url: &str, tx: &mut Tx| s.follow_link(url, tx))
        .code_frame(move |block, frame| {
            let code = frame.source.to_string();
            let language = frame.language.unwrap_or("code").to_string();
            col()
                .key(format!("code-{}", frame.index))
                .gap(0.0)
                .child(
                    row()
                        .w_full()
                        .h(24.0)
                        .px(8.0)
                        .gap(6.0)
                        .center_y()
                        .fill(palette.sidebar)
                        .border_sides([1.0, 1.0, 0.0, 1.0], palette.border)
                        .child(text(language).font(type_::SECTION).color(palette.faint))
                        .child(el().grow(1.0))
                        .child({
                            let index = frame.index;
                            let copied = copied_code == Some(index);
                            let mut button = row()
                                .key("copy-code")
                                .role("button")
                                .focusable(true)
                                .label(copy_label)
                                .gap(4.0)
                                .center_y()
                                .px(6.0)
                                .py(2.0)
                                .radius(5.0)
                                .hover(palette.hover)
                                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                                    s.mark_code_copied(index);
                                    tx.copy(code.clone());
                                    tx.wake_after(Duration::from_millis(1500));
                                })
                                .micro_press();
                            if copied {
                                button = button.fill(palette.accent_soft).child(
                                    row()
                                        .key("copy-feedback")
                                        .gap(4.0)
                                        .center_y()
                                        .transition(copy_feedback())
                                        .child(icon(&icons::CHECK, 11.0).color(palette.accent))
                                        .child(
                                            text(copied_label)
                                                .font(type_::SECTION)
                                                .color(palette.accent),
                                        ),
                                );
                            } else {
                                button = button
                                    .child(icon(&icons::COPY, 11.0).color(palette.faint))
                                    .child(
                                        text(copy_label).font(type_::SECTION).color(palette.faint),
                                    );
                            }
                            button
                        }),
                )
                .child(block)
        });
    if interactive_tasks {
        markdown = markdown.on_task_tx(
            |s: &mut State, _key: &str, offset: usize, checked: bool, tx: &mut Tx| {
                s.toggle_task(offset, checked, tx);
            },
        );
    } else {
        markdown = markdown.tasks_read_only();
    }
    markdown.render(&style)
}
