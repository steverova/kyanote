//! Shared Markdown rendering for preview and hybrid blocks.

use std::collections::HashMap;
use std::time::Duration;

use crate::ui::type_;
use rune::{El, Image, Span, Tx, col, el, icon, row, text};
use rune_kit::{Highlight, Markdown, MarkdownStyle};

use crate::icons;
use crate::motion::{MicroMotion, copy_feedback};
use crate::state::State;
use crate::theme::Palette;
use crate::wikilink;

fn strip_frontmatter(text: &str) -> &str {
    let Some(rest) = text.strip_prefix("---") else {
        return text;
    };
    let rest = rest
        .strip_prefix("\r\n")
        .or_else(|| rest.strip_prefix('\n'));
    let Some(rest) = rest else { return text };
    let mut offset = text.len() - rest.len();
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\n', '\r']);
        if trimmed.trim() == "---" {
            return &text[offset + line.len()..];
        }
        offset += line.len();
    }
    text
}

fn html_color(spec: &str) -> Option<rune::Color> {
    wikilink::html_color(spec)
}

/// A safe HTML subset inside Markdown: `<u>text</u>` becomes an underline-only link and
/// `<span style="color:…">text</span>` a coloured run. Other tags stay as text.
fn rewrite_html(source: &str) -> (String, Vec<(std::ops::Range<usize>, Highlight)>) {
    let mut out = String::with_capacity(source.len());
    let mut colors = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        if let Some(after) = tail.strip_prefix("<u>")
            && let Some(end) = after.find("</u>")
        {
            let inner = &after[..end];
            out.push('[');
            out.push_str(&inner.replace(']', "\\]"));
            out.push_str("](kyanote://underline)");
            rest = &after[end + 4..];
            continue;
        }
        if let Some(after) = tail.strip_prefix("<span")
            && let Some(gt) = after.find('>')
        {
            let tag = &after[..gt];
            let body = &after[gt + 1..];
            if let Some(color) = html_color(tag)
                && let Some(end) = body.find("</span>")
            {
                let inner = &body[..end];
                let start = out.len();
                out.push_str(inner);
                let finish = out.len();
                if finish > start {
                    colors.push((
                        start..finish,
                        Highlight::new()
                            .bg(rune::Color::TRANSPARENT)
                            .fg(color)
                            .pad(0.0)
                            .radius(0.0),
                    ));
                }
                rest = &body[end + 7..];
                continue;
            }
        }
        out.push('<');
        rest = &rest[at + 1..];
    }
    out.push_str(rest);
    (out, colors)
}

fn expand_block_embeds(s: &State, source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut fence = false;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let fence_line = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if fence || fence_line {
            out.push_str(line);
            if fence_line {
                fence = !fence;
            }
            continue;
        }
        out.push_str(&expand_embed_line(s, line));
    }
    out
}

fn expand_embed_line(s: &State, line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find("![[") {
        out.push_str(&rest[..at]);
        let after = &rest[at + 3..];
        let Some(end) = after.find("]]") else {
            out.push_str(&rest[at..at + 3]);
            rest = &rest[at + 3..];
            continue;
        };
        let full = &rest[at..at + 3 + end + 2];
        let inner = &after[..end];
        let target = inner.split('|').next().unwrap_or(inner);
        let (name, anchor) = match target.split_once('#') {
            Some((name, anchor)) => (name.trim(), Some(anchor.trim())),
            None => (target.trim(), None),
        };
        let mut replaced = false;
        if !wikilink::is_image(name) {
            let path = if name.is_empty() {
                s.current.clone()
            } else {
                s.resolve(name)
            };
            if let Some(path) = path {
                let text = if s.current.as_deref() == Some(path.as_str()) {
                    Some(s.editor.text.as_str())
                } else {
                    s.embeds.get(&path).map(String::as_str)
                };
                if let Some(text) = text {
                    let body = match anchor {
                        Some(anchor) if anchor.starts_with('^') => {
                            wikilink::block_text(text, anchor)
                        }
                        Some(anchor) => wikilink::heading_text(text, anchor),
                        None => Some(strip_frontmatter(text).to_string()),
                    };
                    if let Some(body) = body
                        && !body.trim().is_empty()
                    {
                        out.push_str("\n\n");
                        out.push_str(body.trim());
                        out.push_str("\n\n");
                        replaced = true;
                    }
                }
            }
        }
        if !replaced {
            out.push_str(full);
        }
        rest = &rest[at + 3 + end + 2..];
    }
    out.push_str(rest);
    out
}

pub fn render(s: &State, p: &Palette, dark: bool, source: &str, interactive_tasks: bool) -> El {
    let source = expand_block_embeds(s, source);
    let markdown_source = wikilink::to_markdown(&source);
    let (source, colors) = rewrite_html(&markdown_source);
    let text_color = p.text;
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
    let mut markdown = Markdown::new(source)
        .highlights(colors)
        .link_style(move |url| {
            if url == "kyanote://underline" {
                Some((
                    Span {
                        color: Some(text_color),
                        underline: Some(text_color),
                        ..Span::new(0, 0)
                    },
                    rune::LinkPaint::new(),
                ))
            } else {
                None
            }
        })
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
                        .child(text(language).font(type_::section()).color(palette.faint))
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
                                                .font(type_::section())
                                                .color(palette.accent),
                                        ),
                                );
                            } else {
                                button = button
                                    .child(icon(&icons::COPY, 11.0).color(palette.faint))
                                    .child(
                                        text(copy_label)
                                            .font(type_::section())
                                            .color(palette.faint),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_html_underline_and_color() {
        let (source, colors) =
            rewrite_html("A <u>under</u> B <span style=\"color:#ff0000\">red</span>.");
        assert!(!source.contains("<u>"));
        assert!(!source.contains("<span"));
        assert!(source.contains("](kyanote://underline)"));
        assert_eq!(colors.len(), 1);
        let (range, _) = &colors[0];
        assert_eq!(&source[range.clone()], "red");
    }

    #[test]
    fn expands_a_heading_and_note_transclusion() {
        let mut s = crate::state::demo_state();
        s.current = Some("Note.md".into());
        s.notes.push(crate::vault::NoteMeta::from_text(
            "Target.md".into(),
            "# Target\n\nIntro\n\n## Part\n\nBody\n\n## Other\n\nEnd\n",
            0,
        ));
        s.embeds.insert(
            "Target.md".into(),
            "---\ntitle: Target\n---\n# Target\n\nIntro\n\n## Part\n\nBody\n\n## Other\n\nEnd\n"
                .into(),
        );
        let heading = expand_block_embeds(&s, "![[Target#Part]]\n");
        assert!(heading.contains("Body"));
        assert!(heading.contains("## Part"));
        assert!(!heading.contains("End"));
        let whole = expand_block_embeds(&s, "![[Target]]\n");
        assert!(whole.contains("Intro") && whole.contains("End"));
        assert!(
            !whole.contains("title: Target"),
            "frontmatter is not embedded"
        );
    }

    #[test]
    fn expands_a_block_transclusion() {
        let mut s = crate::state::demo_state();
        s.current = Some("Note.md".into());
        s.notes.push(crate::vault::NoteMeta::from_text(
            "Target.md".into(),
            "# Target\n\nHola mundo ^abc\n",
            0,
        ));
        s.embeds
            .insert("Target.md".into(), "# Target\n\nHola mundo ^abc\n".into());
        let source = expand_block_embeds(&s, "Antes\n\n![[Target#^abc]]\n\nDespués\n");
        assert!(source.contains("Hola mundo"));
        assert!(!source.contains("![[Target#^abc]]"));
        assert!(source.contains("Antes"));
        assert!(source.contains("Después"));
    }
}
