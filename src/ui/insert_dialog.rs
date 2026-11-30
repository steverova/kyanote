//! Insert-link and insert-image modals, shared by Source and Hybrid editing.

use crate::ui::type_;
use rune::{El, FileDialogOptions, TextStyle, Tx, col, el, row, text, text_input};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{ImageTab, State};
use crate::theme::Palette;

pub fn link(s: &State, p: &Palette) -> El {
    let Some(dialog) = &s.link_dialog else {
        return el();
    };
    let t = s.t();
    let label = text_input(
        &dialog.label,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("link-label")
    .single_line()
    .label(t.link_text)
    .w_full()
    .placeholder(t.link_text_placeholder, p.faint)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.link_dialog.as_mut().expect("link dialog open").label);
    let url = text_input(
        &dialog.url,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("link-url")
    .autofocus()
    .single_line()
    .label(t.link_url)
    .w_full()
    .placeholder(t.link_url_placeholder, p.faint)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.link_dialog.as_mut().expect("link dialog open").url)
    .on_submit(|s: &mut State, tx: &mut Tx| s.submit_link(tx));

    let panel = col()
        .key("link-dialog")
        .w(460.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(icon(&icons::LINK, 16.0, p.accent))
                .child(
                    text(t.insert_link_title)
                        .font(type_::title())
                        .color(p.text)
                        .grow(1.0),
                ),
        )
        .child(field(t.link_text, label, p))
        .child(field(t.link_url, url, p))
        .child(dialog_buttons(
            "link-cancel",
            "link-insert",
            p,
            t,
            |s: &mut State| s.link_dialog = None,
            |s: &mut State, tx: &mut Tx| s.submit_link(tx),
        ));

    layer("link-dialog-layer", panel)
}

pub fn code(s: &State, p: &Palette) -> El {
    let Some(dialog) = &s.code_dialog else {
        return el();
    };
    let t = s.t();
    let language = text_input(
        &dialog.language,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("code-language")
    .autofocus()
    .single_line()
    .w_full()
    .label(t.code_language)
    .placeholder(t.code_language_placeholder, p.faint)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.code_dialog.as_mut().expect("code dialog open").language)
    .on_submit(|s: &mut State, tx: &mut Tx| s.submit_code(tx));

    let panel = col()
        .key("code-dialog")
        .w(420.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(icon(&icons::CODE_BLOCK, 16.0, p.accent))
                .child(
                    text(t.insert_code_block)
                        .font(type_::title())
                        .color(p.text)
                        .grow(1.0),
                ),
        )
        .child(field(t.code_language, language, p))
        .child(dialog_buttons(
            "code-cancel",
            "code-insert",
            p,
            t,
            |s: &mut State| s.code_dialog = None,
            |s: &mut State, tx: &mut Tx| s.submit_code(tx),
        ));

    layer("code-dialog-layer", panel)
}

pub fn image(s: &State, p: &Palette) -> El {
    let Some(dialog) = &s.image_dialog else {
        return el();
    };
    let t = s.t();
    let file_selected = dialog
        .file
        .as_ref()
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| t.no_file_chosen.to_string());

    let file_tab = tab_button(
        "image-tab-file",
        t.image_from_file,
        dialog.tab == ImageTab::File,
        p,
        |s: &mut State, _: &mut Tx| {
            if let Some(dialog) = &mut s.image_dialog {
                dialog.tab = ImageTab::File;
            }
        },
    );
    let url_tab = tab_button(
        "image-tab-url",
        t.image_from_url,
        dialog.tab == ImageTab::Url,
        p,
        |s: &mut State, tx: &mut Tx| {
            if let Some(dialog) = &mut s.image_dialog {
                dialog.tab = ImageTab::Url;
            }
            tx.focus_when_shown("image-url", false);
        },
    );

    let source = match dialog.tab {
        ImageTab::File => col()
            .w_full()
            .gap(8.0)
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .center_y()
                    .child(
                        row()
                            .key("image-choose-file")
                            .role("button")
                            .focusable(true)
                            .label(t.choose_file)
                            .h(30.0)
                            .px(12.0)
                            .center()
                            .radius(7.0)
                            .fill(p.bg)
                            .border(1.0, p.border)
                            .hover(p.hover)
                            .on_press_tx(|s: &mut State, tx: &mut Tx| {
                                let options = FileDialogOptions {
                                    title: s.t().choose_file.into(),
                                    ..Default::default()
                                }
                                .filter(
                                    "Images",
                                    &["png", "jpg", "jpeg", "gif", "webp", "svg", "avif", "bmp"],
                                );
                                tx.open_file(options, |s: &mut State, result, _| match result {
                                    Ok(Some(path)) => {
                                        if let Some(dialog) = &mut s.image_dialog {
                                            dialog.file = Some(path);
                                            dialog.tab = ImageTab::File;
                                        }
                                    }
                                    Ok(None) => {}
                                    Err(err) => s.error = Some(err.to_string()),
                                });
                            })
                            .child(text(t.choose_file).font(type_::section()).color(p.muted)),
                    )
                    .child(
                        text(file_selected)
                            .font(type_::section())
                            .color(p.faint)
                            .truncate()
                            .grow(1.0),
                    ),
            )
            .child(alt_field(dialog, p, t)),
        ImageTab::Url => col()
            .w_full()
            .gap(8.0)
            .child(
                text_input(
                    &dialog.url,
                    type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
                )
                .key("image-url")
                .autofocus()
                .single_line()
                .label(t.link_url)
                .w_full()
                .placeholder(t.link_url_placeholder, p.faint)
                .color(p.text)
                .caret(p.accent, p.accent.alpha(0.24))
                .on_edit(|s: &mut State| {
                    &mut s.image_dialog.as_mut().expect("image dialog open").url
                })
                .on_submit(|s: &mut State, tx: &mut Tx| s.submit_image(tx)),
            )
            .child(alt_field(dialog, p, t)),
    };

    let panel = col()
        .key("image-dialog")
        .w(520.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(icon(&icons::IMAGE, 16.0, p.accent))
                .child(
                    text(t.insert_image_title)
                        .font(type_::title())
                        .color(p.text)
                        .grow(1.0),
                ),
        )
        .child(row().w_full().gap(4.0).child(file_tab).child(url_tab))
        .child(source)
        .child(dialog_buttons(
            "image-cancel",
            "image-insert",
            p,
            t,
            |s: &mut State| s.image_dialog = None,
            |s: &mut State, tx: &mut Tx| s.submit_image(tx),
        ));

    layer("image-dialog-layer", panel)
}

fn alt_field(dialog: &crate::state::ImageDialog, p: &Palette, t: &crate::i18n::Strings) -> El {
    let input = text_input(
        &dialog.alt,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("image-alt")
    .single_line()
    .label(t.image_alt)
    .w_full()
    .placeholder(t.image_alt_placeholder, p.faint)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.image_dialog.as_mut().expect("image dialog open").alt)
    .on_submit(|s: &mut State, tx: &mut Tx| s.submit_image(tx));
    field(t.image_alt, input, p)
}

fn field(label: &str, input: El, p: &Palette) -> El {
    col()
        .w_full()
        .gap(4.0)
        .child(text(label).font(type_::section()).color(p.faint))
        .child(input)
}

fn tab_button(
    key: &'static str,
    label: &str,
    on: bool,
    p: &Palette,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let mut button = row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .h(28.0)
        .px(12.0)
        .center()
        .radius(6.0)
        .on_press_tx(f);
    button = if on {
        button.fill(p.accent_soft).border(1.0, p.accent)
    } else {
        button.fill(p.bg).border(1.0, p.border).hover(p.hover)
    };
    button.child(
        text(label)
            .font(type_::section())
            .color(if on { p.accent } else { p.muted }),
    )
}

fn dialog_buttons(
    cancel_key: &'static str,
    submit_key: &'static str,
    p: &Palette,
    t: &crate::i18n::Strings,
    cancel: impl Fn(&mut State) + 'static,
    submit: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    row()
        .w_full()
        .justify_end()
        .gap(8.0)
        .child(
            row()
                .key(cancel_key)
                .role("button")
                .focusable(true)
                .label(t.cancel)
                .h(30.0)
                .px(14.0)
                .center()
                .radius(7.0)
                .fill(p.bg)
                .border(1.0, p.border)
                .hover(p.hover)
                .on_press(cancel)
                .child(text(t.cancel).font(type_::label()).color(p.text)),
        )
        .child(
            row()
                .key(submit_key)
                .role("button")
                .focusable(true)
                .label(t.insert)
                .h(30.0)
                .px(14.0)
                .center()
                .radius(7.0)
                .fill(p.accent)
                .hover(p.accent.alpha(0.86))
                .on_press_tx(submit)
                .child(text(t.insert).font(type_::label()).color(p.editor)),
        )
}

fn icon(glyph: &'static rune::Icon, size: f32, color: rune::Color) -> El {
    rune::icon(glyph, size).color(color)
}

fn layer(key: &'static str, panel: El) -> El {
    el().key(key)
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| {
            s.link_dialog = None;
            s.image_dialog = None;
        })
        .child(panel)
}
