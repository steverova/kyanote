//! Formatting toolbar for the source editor.

use rune::{El, Icon, Tx, el, icon, row};

use crate::format::Format;
use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{Mode, State};
use crate::theme::Palette;

pub fn view(s: &State, p: &Palette) -> El {
    let t = s.t();
    row()
        .key("format-toolbar")
        .w_full()
        .h(36.0)
        .px(8.0)
        .gap(1.0)
        .center_y()
        .fill(p.sidebar)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .scroll_x()
        .child(tool("undo", &icons::UNDO, t.undo, p, s, Format::Undo))
        .child(tool("redo", &icons::REDO, t.redo, p, s, Format::Redo))
        .children((s.mode == Mode::Source).then(|| {
            let on = s.split.as_ref().is_some_and(|split| split.live);
            let mut button = row()
                .key("live-split")
                .role("button")
                .focusable(true)
                .label(t.preview)
                .help(t.preview)
                .size(27.0, 27.0)
                .center()
                .radius(5.0)
                .on_press(|s: &mut State| s.toggle_live_split())
                .micro_press();
            button = if on {
                button.fill(p.accent_soft)
            } else {
                button.hover(p.hover)
            };
            button.child(icon(&icons::COLUMNS, 15.0).color(if on { p.accent } else { p.muted }))
        }))
        .child(separator(p))
        .child(tool("bold", &icons::BOLD, t.bold, p, s, Format::Bold))
        .child(tool(
            "italic",
            &icons::ITALIC,
            t.italic,
            p,
            s,
            Format::Italic,
        ))
        .child(tool(
            "underline",
            &icons::UNDERLINE,
            t.underline,
            p,
            s,
            Format::Underline,
        ))
        .child(tool(
            "strike",
            &icons::STRIKE,
            t.strike,
            p,
            s,
            Format::Strike,
        ))
        .child(separator(p))
        .child(tool(
            "h1",
            &icons::HEADING_1,
            t.heading1,
            p,
            s,
            Format::Heading1,
        ))
        .child(tool(
            "h2",
            &icons::HEADING_2,
            t.heading2,
            p,
            s,
            Format::Heading2,
        ))
        .child(tool(
            "h3",
            &icons::HEADING_3,
            t.heading3,
            p,
            s,
            Format::Heading3,
        ))
        .child(separator(p))
        .child(tool(
            "bullet",
            &icons::BULLET_LIST,
            t.bullet_list,
            p,
            s,
            Format::BulletList,
        ))
        .child(tool(
            "numbered",
            &icons::NUMBERED_LIST,
            t.numbered_list,
            p,
            s,
            Format::NumberedList,
        ))
        .child(tool(
            "task",
            &icons::TASK_LIST,
            t.task_list,
            p,
            s,
            Format::TaskList,
        ))
        .child(tool("quote", &icons::QUOTE, t.quote, p, s, Format::Quote))
        .child(tool(
            "inline-code",
            &icons::CODE,
            t.inline_code,
            p,
            s,
            Format::InlineCode,
        ))
        .child(dialog_tool(
            "code-block",
            &icons::CODE_BLOCK,
            t.code_block,
            p,
            |s: &mut State| s.open_code_dialog(),
        ))
        .child(tool(
            "mermaid",
            &icons::GRAPH,
            t.mermaid,
            p,
            s,
            Format::Mermaid,
        ))
        .child(tool(
            "callout",
            &icons::INFO,
            t.callout,
            p,
            s,
            Format::Callout,
        ))
        .child(separator(p))
        .child(dialog_tool(
            "link",
            &icons::LINK,
            t.link,
            p,
            |s: &mut State| s.open_link_dialog(),
        ))
        .child(dialog_tool(
            "wikilink",
            &icons::LINK2,
            t.wikilink,
            p,
            |s: &mut State| s.open_note_link_dialog(),
        ))
        .child(dialog_tool(
            "image",
            &icons::IMAGE,
            t.image,
            p,
            |s: &mut State| s.open_image_dialog(),
        ))
        .child(tool("table", &icons::TABLE, t.table, p, s, Format::Table))
        .child(tool("rule", &icons::RULE, t.rule, p, s, Format::Rule))
        .child(separator(p))
        .child(tool(
            "clear",
            &icons::ERASER,
            t.clear_format,
            p,
            s,
            Format::Clear,
        ))
        .child(separator(p))
        .child(
            row()
                .key("properties-tool")
                .role("button")
                .focusable(true)
                .label(t.edit_properties)
                .help(t.edit_properties)
                .size(27.0, 27.0)
                .center()
                .radius(5.0)
                .hover(p.hover)
                .on_press(|s: &mut State| s.open_frontmatter_editor())
                .micro_press()
                .child(icon(&icons::PENCIL, 15.0).color(p.muted)),
        )
        .child(dialog_tool(
            "history-tool",
            &icons::HISTORY,
            t.history,
            p,
            |s: &mut State| s.open_history(),
        ))
}

fn tool(
    key: &'static str,
    glyph: &'static Icon,
    label: &str,
    p: &Palette,
    s: &State,
    format: Format,
) -> El {
    let on = s
        .active_edit()
        .is_some_and(|editor| crate::format::active(editor, format));
    let mut button = row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .help(label)
        .size(27.0, 27.0)
        .center()
        .radius(5.0)
        .on_press_tx(move |s: &mut State, tx: &mut Tx| s.apply_format(format, tx))
        .micro_press();
    if on {
        button = button.fill(p.accent_soft);
    } else {
        button = button.hover(p.hover);
    }
    button.child(icon(glyph, 15.0).color(if on { p.accent } else { p.muted }))
}

fn dialog_tool(
    key: &'static str,
    glyph: &'static Icon,
    label: &str,
    p: &Palette,
    open: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .help(label)
        .size(27.0, 27.0)
        .center()
        .radius(5.0)
        .hover(p.hover)
        .on_press(open)
        .micro_press()
        .child(icon(glyph, 15.0).color(p.muted))
}

fn separator(p: &Palette) -> El {
    el().w(9.0)
        .h_full()
        .center()
        .child(el().w(1.0).h(18.0).fill(p.border))
}
