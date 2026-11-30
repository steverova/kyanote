//! Settings: language, theme, accent, editor font and text size.

use crate::ui::type_;
use rune::{Color, El, Icon, ScrollSpec, Tx, col, el, icon, row, text};

use crate::i18n::{LangSetting, Strings};
use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{State, ThemeSetting};
use crate::theme::{ACCENT_COUNT, Palette, accent, accent_name};

pub fn overlay(s: &State, p: &Palette, dark: bool) -> El {
    let t = s.t();
    let panel = col()
        .key("settings")
        .w(560.0)
        .max_w(560.0)
        .h_full()
        .max_h(728.0)
        .gap(6.0)
        .padding(16.0)
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(26.0, 60.0, Color::BLACK.alpha(0.4))
        .micro_dialog()
        .child(header(s, p, t))
        .child(
            col()
                .key("settings-body")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(6.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(el().h(2.0))
                .child(section_title(p, &icons::SUN, t.appearance))
                .child(setting_row(
                    p,
                    &icons::SUN,
                    t.theme,
                    segmented(
                        s,
                        p,
                        "theme",
                        &[
                            (
                                t.system,
                                matches!(s.theme_setting, ThemeSetting::System),
                                ThemeSetting::System as u8,
                            ),
                            (
                                t.light,
                                matches!(s.theme_setting, ThemeSetting::Light),
                                ThemeSetting::Light as u8,
                            ),
                            (
                                t.dark,
                                matches!(s.theme_setting, ThemeSetting::Dark),
                                ThemeSetting::Dark as u8,
                            ),
                        ],
                    ),
                ))
                .child(setting_row(
                    p,
                    &icons::PALETTE,
                    t.accent,
                    accents(s, p, dark),
                ))
                .child(setting_row(
                    p,
                    &icons::BOARD,
                    t.board_experimental,
                    toggle_switch(
                        p,
                        t,
                        "toggle-board",
                        t.board_experimental,
                        None,
                        s.board_enabled,
                        |s: &mut State| s.toggle_board(),
                    ),
                ))
                .child(setting_row(
                    p,
                    &icons::COMMAND,
                    t.quick_capture_shortcut,
                    toggle_switch(
                        p,
                        t,
                        "toggle-quick-shortcut",
                        t.quick_capture_shortcut,
                        Some("Ctrl+Alt+N"),
                        s.quick_capture_shortcut,
                        |s: &mut State| s.toggle_quick_capture_shortcut(),
                    ),
                ))
                .child(setting_row(
                    p,
                    &icons::WINDOW,
                    t.window_controls,
                    toggle_switch(
                        p,
                        t,
                        "toggle-window-controls",
                        t.window_controls,
                        Some(t.inside_app),
                        s.window_controls_inside,
                        |s: &mut State| s.toggle_window_controls(),
                    ),
                ))
                .child(setting_row(
                    p,
                    &icons::HISTORY,
                    t.auto_backups,
                    toggle_switch(
                        p,
                        t,
                        "toggle-auto-backups",
                        t.auto_backups,
                        None,
                        s.auto_backups,
                        |s: &mut State| s.toggle_auto_backups(),
                    ),
                ))
                .child(el().h(2.0))
                .child(section_title(p, &icons::GLOBE, t.language))
                .child(setting_row(
                    p,
                    &icons::GLOBE,
                    t.interface,
                    segmented(
                        s,
                        p,
                        "lang",
                        &[
                            (
                                t.system,
                                matches!(s.lang_setting, LangSetting::System),
                                LangSetting::System as u8,
                            ),
                            (
                                "Español",
                                matches!(s.lang_setting, LangSetting::Es),
                                LangSetting::Es as u8,
                            ),
                            (
                                "English",
                                matches!(s.lang_setting, LangSetting::En),
                                LangSetting::En as u8,
                            ),
                        ],
                    ),
                ))
                .child(el().h(2.0))
                .child(section_title(p, &icons::FONT, t.editor))
                .child(setting_row(p, &icons::FONT, t.font, font_control(s, p)))
                .child(setting_row(
                    p,
                    &icons::TEXT_SIZE,
                    t.text_size,
                    size_stepper(s, p),
                ))
                .child(setting_row(p, &icons::WINDOW, t.ui_size, ui_stepper(s, p)))
                .child(setting_row(
                    p,
                    &icons::NUMBERED_LIST,
                    t.line_numbers,
                    toggle_switch(
                        p,
                        t,
                        "toggle-line-numbers",
                        t.line_numbers,
                        Some(t.source_mode),
                        s.line_numbers,
                        |s: &mut State| s.toggle_line_numbers(),
                    ),
                ))
                .child(setting_row(
                    p,
                    &icons::SOURCE,
                    t.wrap_lines,
                    toggle_switch(
                        p,
                        t,
                        "toggle-wrap",
                        t.wrap_lines,
                        None,
                        s.wrap_lines,
                        |s: &mut State| s.toggle_wrap_lines(),
                    ),
                ))
                .child(setting_row(
                    p,
                    &icons::EYE,
                    t.live_source,
                    toggle_switch(
                        p,
                        t,
                        "toggle-live-source",
                        t.live_source,
                        Some(t.source_mode),
                        s.live_source,
                        |s: &mut State| s.toggle_live_source(),
                    ),
                ))
                .child(setting_row(
                    p,
                    &icons::COLUMNS,
                    t.readable_width,
                    toggle_switch(
                        p,
                        t,
                        "toggle-readable",
                        t.readable_width,
                        None,
                        s.readable_width,
                        |s: &mut State| s.toggle_readable_width(),
                    ),
                ))
                .child(
                    text(t.scroll_size_hint)
                        .font(type_::body())
                        .color(p.faint)
                        .wrap()
                        .pl(24.0),
                )
                .child(el().w_full().h(1.0).fill(p.border))
                .child(
                    row()
                        .key("settings-about")
                        .w_full()
                        .center_y()
                        .gap(7.0)
                        .child(icon(&icons::INFO, 12.0).color(p.faint))
                        .child(
                            text(format!("Kyanote {}", env!("CARGO_PKG_VERSION")))
                                .font(type_::section())
                                .color(p.faint),
                        )
                        .child(text("·").font(type_::section()).color(p.faint))
                        .child(text("Rust + Rune").font(type_::section()).color(p.faint))
                        .child(el().grow(1.0))
                        .child(
                            row()
                                .key("about-github")
                                .role("button")
                                .focusable(true)
                                .label("GitHub")
                                .h(22.0)
                                .px(6.0)
                                .gap(4.0)
                                .center_y()
                                .radius(5.0)
                                .hover(p.hover)
                                .on_press_tx(|_: &mut State, tx: &mut Tx| {
                                    let _ = tx.open_url("https://github.com/steverova/kyanote");
                                })
                                .micro_press()
                                .child(icon(&icons::EXTERNAL, 11.0).color(p.faint))
                                .child(text("GitHub").font(type_::section()).color(p.faint)),
                        ),
                ),
        )
        .child(
            row()
                .w_full()
                .justify_end()
                .child(primary(t.done, p, |s: &mut State| s.settings_open = false)),
        );

    el().key("settings-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::BLACK.alpha(0.42))
        .center()
        .padding(16.0)
        .modal(true, |s: &mut State| s.settings_open = false)
        .child(panel)
}

fn header(s: &State, p: &Palette, t: &Strings) -> El {
    let _ = s;
    row()
        .key("settings-head")
        .w_full()
        .center_y()
        .child(
            text(t.settings_title)
                .font(type_::title())
                .color(p.text)
                .grow(1.0),
        )
        .child(
            row()
                .key("settings-close")
                .role("button")
                .focusable(true)
                .label(t.close)
                .size(26.0, 26.0)
                .center()
                .radius(6.0)
                .hover(p.hover)
                .on_press(|s: &mut State| s.settings_open = false)
                .micro_press()
                .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
        )
}

fn section_title(p: &Palette, glyph: &'static Icon, label: &str) -> El {
    row()
        .key(format!("settings-section-{label}"))
        .gap(6.0)
        .center_y()
        .child(icon(glyph, 12.0).color(p.accent))
        .child(text(label).font(type_::section()).color(p.accent))
}

fn setting_row(p: &Palette, glyph: &'static Icon, label: &str, control: El) -> El {
    row()
        .key(format!("setting-{label}"))
        .w_full()
        .min_h(38.0)
        .gap(10.0)
        .center_y()
        .child(icon(glyph, 14.0).color(p.faint))
        .child(text(label).font(type_::label()).color(p.text).w(122.0))
        .child(control.grow(1.0))
}

fn segmented(s: &State, p: &Palette, group: &'static str, items: &[(&str, bool, u8)]) -> El {
    let _ = s;
    let mut bar = row()
        .w_full()
        .gap(4.0)
        .padding(3.0)
        .radius(8.0)
        .fill(p.bg)
        .border(1.0, p.border);
    for (label, selected, value) in items {
        let label = label.to_string();
        let value = *value;
        let selected = *selected;
        let mut item = row()
            .key(format!("seg-{group}-{value}"))
            .role("button")
            .focusable(true)
            .label(label.clone())
            .h(26.0)
            .px(12.0)
            .center()
            .radius(6.0)
            .on_press_tx(move |s: &mut State, tx: &mut Tx| set_choice(s, group, value, tx))
            .child(text(label).font(type_::label()).color(if selected {
                p.accent
            } else {
                p.muted
            }));
        if selected {
            item = item.fill(p.accent_soft);
        } else {
            item = item.hover(p.hover);
        }
        bar = bar.child(item);
    }
    bar
}

fn set_choice(s: &mut State, group: &str, value: u8, tx: &mut Tx) {
    match group {
        "theme" => {
            let setting = match value {
                1 => ThemeSetting::Light,
                2 => ThemeSetting::Dark,
                _ => ThemeSetting::System,
            };
            s.set_theme(setting);
            tx.color_motion(crate::motion::COLOR);
        }
        "lang" => {
            let setting = match value {
                1 => LangSetting::Es,
                2 => LangSetting::En,
                _ => LangSetting::System,
            };
            s.set_language(setting);
        }
        _ => {}
    }
}

fn font_control(s: &State, p: &Palette) -> El {
    let label = s.font_label();
    row()
        .key("font-select")
        .role("button")
        .focusable(true)
        .label(label.clone())
        .w_full()
        .h(30.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(7.0)
        .fill(p.bg)
        .border(1.0, p.border)
        .hover(p.hover)
        .on_press(|s: &mut State| s.open_font_picker())
        .micro_press()
        .child(
            text(label)
                .font(type_::label())
                .color(p.text)
                .truncate()
                .grow(1.0),
        )
        .child(icon(&icons::CHEVRON_DOWN, 13.0).color(p.faint))
}

fn accents(s: &State, p: &Palette, dark: bool) -> El {
    let mut bar = row().w_full().gap(8.0).center_y();
    for i in 0..ACCENT_COUNT {
        let selected = s.accent == i;
        let color = accent(i, dark);
        let mut swatch = el()
            .key(format!("accent-{i}"))
            .role("radio")
            .label(accent_name(i, s.lang))
            .checked(selected)
            .size(26.0, 26.0)
            .radius(13.0)
            .fill(color)
            .border(
                if selected { 2.0 } else { 1.0 },
                if selected { p.text } else { p.border },
            )
            .hover(p.hover)
            .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                s.set_accent(i);
                tx.color_motion(crate::motion::COLOR);
            })
            .micro_press();
        if selected {
            swatch = swatch.child(el().key("mark").size(8.0, 8.0).radius(4.0).fill(p.editor));
        }
        bar = bar.child(swatch);
    }
    bar.child(
        text(accent_name(s.accent, s.lang))
            .key("accent-name")
            .font(type_::section())
            .color(p.faint),
    )
}

fn size_stepper(s: &State, p: &Palette) -> El {
    row()
        .key("size")
        .gap(8.0)
        .center_y()
        .child(step_button("size-down", "−", p, |s: &mut State| {
            s.bump_editor_size(-1.0)
        }))
        .child(
            text(format!("{:.0}", s.editor_size))
                .key("size-value")
                .font(type_::label())
                .color(p.text)
                .w(28.0)
                .center(),
        )
        .child(step_button("size-up", "+", p, |s: &mut State| {
            s.bump_editor_size(1.0)
        }))
}

fn ui_stepper(s: &State, p: &Palette) -> El {
    row()
        .key("ui-size")
        .gap(8.0)
        .center_y()
        .child(step_button("ui-size-down", "−", p, |s: &mut State| {
            s.bump_ui_scale(-crate::ui::type_::STEP)
        }))
        .child(
            text(format!("{:.0}%", s.ui_scale * 100.0))
                .key("ui-size-value")
                .font(type_::label())
                .color(p.text)
                .w(44.0)
                .center(),
        )
        .child(step_button("ui-size-up", "+", p, |s: &mut State| {
            s.bump_ui_scale(crate::ui::type_::STEP)
        }))
}

fn step_button(
    key: &'static str,
    label: &'static str,
    p: &Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .size(26.0, 26.0)
        .center()
        .radius(7.0)
        .fill(p.bg)
        .border(1.0, p.border)
        .hover(p.hover)
        .on_press(f)
        .micro_press()
        .child(text(label).font(type_::label()).color(p.text))
}

fn toggle_switch(
    p: &Palette,
    t: &Strings,
    key: &'static str,
    label: &'static str,
    hint: Option<&'static str>,
    on: bool,
    f: impl Fn(&mut State) + 'static,
) -> El {
    let mut track = el()
        .key(key)
        .role("switch")
        .label(label)
        .checked(on)
        .w(44.0)
        .h(24.0)
        .radius(12.0)
        .fill(if on { p.accent } else { p.bg })
        .border(1.0, if on { p.accent } else { p.border })
        .hover(if on { p.accent.alpha(0.9) } else { p.hover })
        .on_press(f)
        .micro_controls();
    track = track.child(
        el().key("knob")
            .size(18.0, 18.0)
            .radius(9.0)
            .absolute(if on { 23.0 } else { 3.0 }, 2.0)
            .fill(if on { p.editor } else { p.faint })
            .micro_controls(),
    );
    let mut bar = row().w_full().justify_end().center_y().gap(10.0);
    if let Some(hint) = hint {
        bar = bar.child(text(hint).font(type_::section()).color(p.faint).pr(2.0));
    }
    bar.child(
        text(if on { t.toggle_on } else { t.toggle_off })
            .font(type_::label())
            .color(if on { p.accent } else { p.faint }),
    )
    .child(track)
}

fn primary(label: &'static str, p: &Palette, f: impl Fn(&mut State) + 'static) -> El {
    row()
        .key("settings-done")
        .role("button")
        .focusable(true)
        .label(label)
        .h(32.0)
        .px(16.0)
        .center()
        .radius(8.0)
        .fill(p.accent)
        .hover(p.accent.alpha(0.88))
        .on_press(f)
        .micro_press()
        .child(icon(&icons::CHECK, 14.0).color(p.editor))
        .child(text(label).font(type_::label()).color(p.editor))
}
