//! Shared Markdown rendering for preview and hybrid blocks.

use std::collections::HashMap;

use rune::tok::type_;
use rune::{El, Image, Tx, col, el, icon, row, text};
use rune_kit::{Markdown, MarkdownStyle};

use crate::icons;
use crate::state::State;
use crate::theme::Palette;
use crate::wikilink;

pub fn render(s: &State, p: &Palette, dark: bool, source: &str, interactive_tasks: bool) -> El {
    let copy_label = s.t().copy_code;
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
            block.image_menu(rune::ImageMenu::new(frame.image).address(frame.src))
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
                        .child(
                            row()
                                .key("copy-code")
                                .role("button")
                                .label(copy_label)
                                .gap(4.0)
                                .center_y()
                                .on_press_tx(move |_: &mut State, tx: &mut Tx| {
                                    tx.copy(code.clone())
                                })
                                .child(icon(&icons::COPY, 11.0).color(palette.faint))
                                .child(text(copy_label).font(type_::SECTION).color(palette.faint)),
                        ),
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
