//! The note pane: tabs, the source editor and the rendered preview.

use crate::ui::type_;
use rune::{Align, El, Family, ScrollSpec, TextStyle, Tx, col, el, icon, row, text, text_input};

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
    let body = if let Some(split) = &s.split {
        row()
            .key("split-view")
            .w_full()
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .child(
                col()
                    .key("split-primary")
                    .w(0.0)
                    .grow(1.0)
                    .min_w(0.0)
                    .h_full()
                    .child(body),
            )
            .child(el().w(1.0).h_full().fill(p.border))
            .child(split_pane(s, p, dark, split))
    } else {
        body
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
        .children(matches!(s.mode, Mode::Source | Mode::Hybrid).then(|| super::toolbar::view(s, p)))
        .children(s.find.is_some().then(|| super::find_bar::view(s, p)))
        .children(s.external_change.is_some().then(|| external_banner(s, p)))
        .child(body)
}

fn tab_bar(s: &State, p: &Palette, t: &Strings) -> El {
    let mut strip = row()
        .key("tabs")
        .role("tablist")
        .h_full()
        .gap(3.0)
        .px(4.0)
        .scroll_x();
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
            .child(
                text(title)
                    .font(if active {
                        type_::title()
                    } else {
                        type_::label()
                    })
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
            .focusable(true)
            .label(t.close_tab)
            .size(20.0, 20.0)
            .center()
            .self_center()
            .radius(4.0)
            .hover(p.hover)
            .on_press_tx(move |s: &mut State, tx: &mut Tx| s.close_tab(index, tx))
            .micro_press()
            .child(icon(&icons::CLOSE, 13.0).color(if active { p.muted } else { p.faint }));
        let tab = row()
            .key(format!("tab-{index}"))
            .role("tab")
            .label(title)
            .h_full()
            .max_w(196.0)
            .min_w(108.0)
            .pr(6.0)
            .corners([8.0, 8.0, 0.0, 0.0])
            .fill(if active { p.editor } else { p.panel })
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
    strip = strip.child(
        row()
            .key("new-tab")
            .role("button")
            .focusable(true)
            .label(t.new_note)
            .help(t.new_note)
            .size(30.0, 30.0)
            .center()
            .radius(6.0)
            .hover(p.hover)
            .on_press(|s: &mut State| s.new_note())
            .micro_press()
            .self_center()
            .child(icon(&icons::PLUS, 15.0).color(p.muted)),
    );

    row()
        .key("tabbar")
        .w_full()
        .h(38.0)
        .pt(4.0)
        .fill(p.sidebar)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .child(strip.grow(1.0).min_w(0.0).h_full())
}

fn external_banner(s: &State, p: &Palette) -> El {
    let t = s.t();
    row()
        .key("external-change")
        .w_full()
        .h(38.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .fill(p.accent_soft)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.accent.alpha(0.4))
        .child(icon(&icons::INFO, 15.0).color(p.accent))
        .child(
            text(t.external_change)
                .font(type_::section())
                .color(p.text)
                .grow(1.0),
        )
        .child(
            row()
                .key("external-reload")
                .role("button")
                .focusable(true)
                .label(t.reload)
                .h(26.0)
                .px(9.0)
                .center()
                .radius(5.0)
                .fill(p.accent)
                .on_press_tx(|s: &mut State, tx: &mut Tx| s.reload_external_change(tx))
                .micro_press()
                .child(text(t.reload).font(type_::section()).color(p.editor)),
        )
        .child(
            row()
                .key("external-dismiss")
                .role("button")
                .focusable(true)
                .label(t.close)
                .size(24.0, 24.0)
                .center()
                .radius(5.0)
                .hover(p.hover)
                .on_press(|s: &mut State| s.dismiss_external_change())
                .child(icon(&icons::CLOSE, 13.0).color(p.muted)),
        )
}

fn split_pane(s: &State, p: &Palette, dark: bool, split: &crate::state::SplitPreview) -> El {
    let t = s.t();
    let title = if split.live {
        t.preview.to_string()
    } else {
        split
            .path
            .rsplit('/')
            .next()
            .unwrap_or(&split.path)
            .trim_end_matches(".md")
            .to_string()
    };
    let path = split.path.clone();
    let rendered = if split.live {
        super::markdown::render(s, p, dark, &s.editor.text, false)
    } else if split.text.is_empty() {
        text(t.loading_note)
            .font(type_::body())
            .color(p.faint)
            .padding(24.0)
    } else {
        super::markdown::render(s, p, dark, &split.text, false)
    };
    let mut head = row()
        .key("split-head")
        .w_full()
        .h(38.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .fill(p.sidebar)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .child(icon(&icons::FILE_TEXT, 13.0).color(p.muted))
        .child(
            text(title)
                .font(type_::label())
                .color(p.muted)
                .truncate()
                .grow(1.0),
        );
    if !split.live {
        head = head.child(
            row()
                .key("split-edit")
                .role("button")
                .focusable(true)
                .label(t.edit)
                .h(24.0)
                .px(7.0)
                .center()
                .radius(5.0)
                .hover(p.hover)
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    let path = path.clone();
                    s.split = None;
                    s.open_note(&path, tx);
                })
                .micro_press()
                .child(text(t.edit).font(type_::section()).color(p.accent)),
        );
    }
    head = head.child(
        row()
            .key("split-close")
            .role("button")
            .focusable(true)
            .label(t.close)
            .size(22.0, 22.0)
            .center()
            .radius(5.0)
            .hover(p.hover)
            .on_press(|s: &mut State| s.split = None)
            .micro_press()
            .child(icon(&icons::CLOSE, 12.0).color(p.faint)),
    );
    col()
        .key("split-pane")
        .w(0.0)
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .fill(p.editor)
        .child(head)
        .child(
            col()
                .key("split-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .on_secondary_press(|s: &mut State, press, tx: &mut Tx| {
                    if let Some(text) = tx.text_selection().map(|sel| sel.text().to_string())
                        && !text.is_empty()
                    {
                        s.open_menu(press.x, press.y, MenuTarget::Selection(text));
                    }
                })
                .child(el().w_full().max_w(760.0).padding(24.0).child(rendered)),
        )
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
    // Wrapping is independent of numbering: the gutter leaves a blank row under each soft wrap
    // so the next number still sits on its source line.
    let wrap = s.wrap_lines;
    let lines = s.editor.text.split('\n').count().max(1);
    let digits = lines.to_string().len();
    let numbers = if s.wrap_lines {
        s.gutter_text.clone()
    } else {
        (1..=lines)
            .map(|n| format!("{n:>digits$}"))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let mut field = text_input(&s.editor, style)
        .key("editor")
        .w_full()
        .label(s.t().editor)
        .color(p.text)
        .caret(p.accent, p.accent.alpha(0.24))
        .on_edit(|s: &mut State| &mut s.editor)
        .on_press(|s: &mut State| s.tree_focus = false)
        .on_input_change(|s: &mut State, _: &mut Tx| s.on_text_changed())
        .on_input_paste(|s: &mut State, content, _: &mut Tx| {
            content
                .image()
                .is_some_and(|image| s.paste_image(image.png().to_vec()))
        })
        .on_input_selection(|s: &mut State, _: &mut Tx| s.caret_moved())
        .on_secondary_press(|s: &mut State, press, _: &mut Tx| {
            s.open_menu(press.x, press.y, MenuTarget::Editor);
        })
        .on_input_key(|s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| s.link_key(ev, tx))
        .on_submit(|s: &mut State, tx: &mut Tx| s.newline(tx));
    if !wrap {
        field = field.nowrap();
    }
    if wrap && s.line_numbers {
        // The gutter follows the field's visual lines, which depend on its width.
        field = field.on_layout_tx(|s: &mut State, rect: [f32; 4], tx: &mut Tx| {
            if !s.gutter_layout((rect[2], rect[3]), tx) {
                tx.live_only();
            }
        });
    }

    let mut content = row()
        .key("editor-content")
        .w_full()
        .items_start()
        .min_w(0.0);
    if s.line_numbers {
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
    let scroll_live = s.scroll_live.clone();
    scroll = scroll.on_scroll_offset(move |pos| {
        scroll_live.set(pos.offset[1]);
    });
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
    let scroll_live = s.scroll_live.clone();
    col()
        .key("preview")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .on_scroll_offset(move |pos| {
            scroll_live.set(pos.offset[1]);
        })
        .on_secondary_press(|s: &mut State, press, tx: &mut Tx| {
            if let Some(text) = tx.text_selection().map(|sel| sel.text().to_string())
                && !text.is_empty()
            {
                s.open_menu(press.x, press.y, MenuTarget::Selection(text));
            }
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
        .child(text(message).font(type_::body()).color(p.faint).wrap())
}
