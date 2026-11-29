//! The note pane: tabs, the source editor and the rendered preview.

use rune::tok::type_;
use rune::{Align, El, Family, ScrollSpec, TextStyle, Tx, col, el, icon, row, text, text_input};

use super::icon_button;
use crate::i18n::Strings;
use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{FontChoice, MenuTarget, Mode, State};
use crate::theme::Palette;

pub fn view(s: &State, p: &Palette, dark: bool) -> El {
    let t = s.t();
    let tabs = tab_bar(s, p, t);

    let body = if s.tabs.is_empty() {
        centered(p, t.choose_note)
    } else if s.loading {
        centered(p, t.loading_note)
    } else {
        match s.mode {
            Mode::Source => source(s, p),
            Mode::Hybrid => super::hybrid::view(s, p, dark),
            Mode::Preview => preview(s, p, dark),
        }
    };

    col()
        .key("note-pane")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(p.editor)
        .border(if s.drop_hover { 2.0 } else { 0.0 }, p.accent)
        .on_drop_files(|s: &mut State, paths, tx| s.import_files(paths, tx))
        .on_drop_hover(|s: &mut State, over, _| s.drop_hover = over)
        .child(tabs)
        .children((s.mode == Mode::Source).then(|| super::toolbar::view(s, p)))
        .child(body)
}

fn tab_bar(s: &State, p: &Palette, t: &Strings) -> El {
    let mut strip = row().key("tabs").h_full().gap(1.0).scroll_x();
    for (index, path) in s.tabs.iter().enumerate() {
        let active = index == s.active_tab;
        let dirty = if active {
            s.dirty
        } else {
            s.parked.get(path).is_some_and(|tab| tab.dirty)
        };
        let title = path
            .rsplit('/')
            .next()
            .unwrap_or(path)
            .trim_end_matches(".md");
        let menu_path = path.clone();
        let inner = row()
            .key("tab-inner")
            .h_full()
            .grow(1.0)
            .min_w(0.0)
            .gap(6.0)
            .center_y()
            .pl(10.0)
            .on_press_tx(move |s: &mut State, tx: &mut Tx| s.activate_tab(index, tx))
            .micro_press()
            .on_secondary_press(move |s: &mut State, press, _| {
                s.open_menu(press.x, press.y, MenuTarget::Note(menu_path.clone()));
            })
            .child(icon(&icons::FILE_TEXT, 13.0).color(if active { p.accent } else { p.faint }))
            .child(
                text(title)
                    .font(type_::LABEL)
                    .color(if active { p.text } else { p.muted })
                    .truncate()
                    .grow(1.0),
            );
        let inner = if dirty {
            inner.child(
                el().key("tab-dirty")
                    .size(5.0, 5.0)
                    .radius(3.0)
                    .fill(p.accent),
            )
        } else {
            inner
        };
        let close = row()
            .key("tab-close")
            .role("button")
            .label(t.close_tab)
            .size(20.0, 20.0)
            .center()
            .radius(4.0)
            .hover(p.hover)
            .on_press_tx(move |s: &mut State, tx: &mut Tx| s.close_tab(index, tx))
            .micro_press()
            .child(icon(&icons::CLOSE, 12.0).color(p.faint));
        let tab = row()
            .key(format!("tab-{index}"))
            .h_full()
            .max_w(196.0)
            .min_w(108.0)
            .fill(if active { p.editor } else { p.sidebar })
            .border_sides([if active { 2.0 } else { 0.0 }, 0.0, 0.0, 0.0], p.accent)
            .on_secondary_press({
                let path = path.clone();
                move |s: &mut State, press, _| {
                    s.open_menu(press.x, press.y, MenuTarget::Note(path.clone()));
                }
            })
            .child(inner)
            .child(close);
        strip = strip.child(tab);
    }

    row()
        .key("tabbar")
        .w_full()
        .h(38.0)
        .fill(p.sidebar)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .child(strip.grow(1.0).min_w(0.0).h_full())
        .child(el().key("new-tab-wrap").px(6.0).center().child(icon_button(
            "new-tab",
            &icons::PLUS,
            t.new_note,
            p,
            |s: &mut State, _| {
                s.new_note();
            },
        )))
}

fn source(s: &State, p: &Palette) -> El {
    let family = match s.editor_font {
        _ if s.editor_font_name.is_some() => Family::Sans,
        FontChoice::Sans => Family::Sans,
        FontChoice::Mono => Family::Mono,
    };
    let line_h = (s.editor_size * 1.58).round();
    let style = TextStyle::new(s.editor_size, 400.0)
        .lh(line_h)
        .family(family);
    // Numbers need one row per source line; wrapping would push the following numbers out of
    // step, so numbered mode is a code-style no-wrap view with sideways scrolling.
    let wrap = s.wrap_lines && !s.line_numbers;
    let lines = s.editor.text.split('\n').count().max(1);
    let digits = lines.to_string().len();

    let mut field = text_input(&s.editor, style)
        .key("editor")
        .w_full()
        .color(p.text)
        .caret(p.accent, p.accent.alpha(0.24))
        .on_edit(|s: &mut State| &mut s.editor)
        .on_input_change(|s: &mut State, _: &mut Tx| s.on_text_changed())
        .on_input_selection(|s: &mut State, _: &mut Tx| s.refresh_link_popup())
        .on_input_key(|s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| s.link_key(ev, tx))
        .on_submit(|s: &mut State, _: &mut Tx| {
            s.editor.insert("\n");
            s.on_text_changed();
        });
    if !wrap {
        field = field.nowrap();
    }

    let mut content = row()
        .key("editor-content")
        .w_full()
        .items_start()
        .min_w(0.0);
    if s.line_numbers {
        let numbers = (1..=lines)
            .map(|n| format!("{n:>digits$}"))
            .collect::<Vec<_>>()
            .join("\n");
        let gutter_w = (digits as f32 * s.editor_size * 0.62).max(16.0) + 12.0;
        content = content.child(
            el().key("line-numbers")
                .w(gutter_w)
                .pt(28.0)
                .pr(8.0)
                .self_stretch()
                .fill(p.editor)
                .border_sides([0.0, 0.0, 0.0, 1.0], p.border)
                .sticky_left(0.0)
                .child(
                    text(numbers)
                        .font(
                            TextStyle::new(s.editor_size, 400.0)
                                .lh(line_h)
                                .family(Family::Mono),
                        )
                        .color(p.faint)
                        .align(Align::End)
                        .w_full(),
                ),
        );
    }

    let mut editor_col = col()
        .key("editor-col")
        .grow(1.0)
        .min_w(0.0)
        .pt(28.0)
        .pb(28.0)
        .pl(if s.line_numbers { 12.0 } else { 28.0 })
        .pr(28.0)
        .child(field);
    if !wrap {
        let longest = s
            .editor
            .text
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| if c == '\t' { 4.0 } else { 1.0 })
                    .sum::<f32>()
            })
            .fold(0.0_f32, f32::max);
        let width = longest * s.editor_size * 0.72 + 96.0;
        editor_col = editor_col.min_w(width.max(240.0));
    }
    content = content.child(editor_col);

    let mut scroll = col().key("source").w_full().grow(1.0).min_h(0.0).on_wheel(
        |s: &mut State, e: rune::WheelEvent, _: &mut Tx| {
            if e.mods.cmd || e.mods.ctrl {
                s.zoom_by_wheel(e.dy, e.precise);
                true
            } else {
                false
            }
        },
    );
    scroll = if wrap {
        scroll.scroll(ScrollSpec {
            stick_bottom: false,
        })
    } else {
        scroll.scroll_xy()
    };
    if wrap && s.readable_width {
        scroll.child(
            row().key("editor-center").w_full().justify_center().child(
                col()
                    .key("editor-page")
                    .w_full()
                    .max_w(760.0)
                    .child(content),
            ),
        )
    } else {
        scroll.child(content)
    }
}

fn preview(s: &State, p: &Palette, dark: bool) -> El {
    let source = crate::frontmatter::parse(&s.editor.text)
        .map(|front| &s.editor.text[front.range.end..])
        .unwrap_or(&s.editor.text);
    let rendered = super::markdown::render(s, p, dark, source, true);

    let mut page = el().w_full().padding(32.0).child(rendered);
    if s.readable_width {
        page = page.max_w(760.0);
    }
    col()
        .key("preview")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(row().w_full().justify_center().child(page))
}

fn centered(p: &Palette, message: &str) -> El {
    col()
        .key("placeholder")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .center()
        .padding(40.0)
        .child(text(message).font(type_::BODY).color(p.faint).wrap())
}
