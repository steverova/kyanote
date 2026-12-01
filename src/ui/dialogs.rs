//! Small modal dialogs: rename and delete confirmation.

use crate::ui::type_;
use rune::{El, TextStyle, Tx, col, el, row, text, text_input};

use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn rename(s: &State, p: &Palette) -> El {
    let Some(dialog) = &s.rename else { return el() };
    let t = s.t();
    let field = text_input(
        &dialog.value,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("rename-input")
    .autofocus()
    .single_line()
    .w_full()
    .label(t.rename_title)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.rename.as_mut().expect("rename open").value)
    .on_submit(|s: &mut State, _: &mut Tx| s.submit_rename());

    let panel = col()
        .key("rename-dialog")
        .w(440.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(text(t.rename_title).font(type_::title()).color(p.text))
        .child(
            text(t.rename_hint)
                .font(type_::section())
                .color(p.faint)
                .wrap(),
        )
        .child(el().py(2.0).child(field))
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(button(
                    "rename-cancel",
                    t.cancel,
                    p,
                    ButtonKind::Secondary,
                    |s: &mut State, _| {
                        s.rename = None;
                    },
                ))
                .child(button(
                    "rename-submit",
                    t.rename,
                    p,
                    ButtonKind::Primary,
                    |s: &mut State, _| {
                        s.submit_rename();
                    },
                )),
        );

    layer("rename-layer", panel)
}

pub fn tag_rename(s: &State, p: &Palette) -> El {
    let Some(dialog) = &s.tag_rename else {
        return el();
    };
    let t = s.t();
    let field = text_input(
        &dialog.value,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("tag-rename-input")
    .autofocus()
    .single_line()
    .w_full()
    .label(t.rename_tag)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.tag_rename.as_mut().expect("tag rename open").value)
    .on_submit(|s: &mut State, _: &mut Tx| s.submit_tag_rename());

    let panel = col()
        .key("tag-rename-dialog")
        .w(440.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(text(t.rename_tag).font(type_::title()).color(p.text))
        .child(
            text(format!("#{} → #", dialog.from))
                .font(type_::section())
                .color(p.faint)
                .wrap(),
        )
        .child(el().py(2.0).child(field))
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(button(
                    "tag-rename-cancel",
                    t.cancel,
                    p,
                    ButtonKind::Secondary,
                    |s: &mut State, _| {
                        s.tag_rename = None;
                    },
                ))
                .child(button(
                    "tag-rename-submit",
                    t.rename,
                    p,
                    ButtonKind::Primary,
                    |s: &mut State, _| {
                        s.submit_tag_rename();
                    },
                )),
        );

    layer("tag-rename-layer", panel)
}

pub fn board_rename(s: &State, p: &Palette) -> El {
    let Some(dialog) = &s.rename_board else {
        return el();
    };
    let t = s.t();
    let field = text_input(
        &dialog.value,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("board-rename-input")
    .autofocus()
    .single_line()
    .w_full()
    .label(t.rename)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.rename_board.as_mut().expect("board rename open").value)
    .on_submit(|s: &mut State, _: &mut Tx| s.submit_board_rename());

    let panel = col()
        .key("board-rename-dialog")
        .w(440.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(text(t.rename).font(type_::title()).color(p.text))
        .child(
            text(dialog.from.clone())
                .font(type_::section())
                .color(p.faint)
                .wrap(),
        )
        .child(el().py(2.0).child(field))
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(button(
                    "board-rename-cancel",
                    t.cancel,
                    p,
                    ButtonKind::Secondary,
                    |s: &mut State, _| {
                        s.rename_board = None;
                    },
                ))
                .child(button(
                    "board-rename-submit",
                    t.rename,
                    p,
                    ButtonKind::Primary,
                    |s: &mut State, _| {
                        s.submit_board_rename();
                    },
                )),
        );

    layer("board-rename-layer", panel)
}

pub fn new_folder(s: &State, p: &Palette) -> El {
    let Some(dialog) = &s.new_folder else {
        return el();
    };
    let t = s.t();
    let field = text_input(
        &dialog.value,
        type_::scaled(TextStyle::new(15.0, 400.0).lh(21.0)),
    )
    .key("new-folder-input")
    .autofocus()
    .single_line()
    .w_full()
    .label(t.new_folder)
    .color(p.text)
    .caret(p.accent, p.accent.alpha(0.24))
    .on_edit(|s: &mut State| &mut s.new_folder.as_mut().expect("new folder open").value)
    .on_submit(|s: &mut State, _: &mut Tx| s.submit_new_folder());

    let panel = col()
        .key("new-folder-dialog")
        .w(420.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .micro_dialog()
        .child(text(t.new_folder).font(type_::title()).color(p.text))
        .child(
            text(t.new_folder_hint)
                .font(type_::section())
                .color(p.faint)
                .wrap(),
        )
        .child(el().py(2.0).child(field))
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(button(
                    "new-folder-cancel",
                    t.cancel,
                    p,
                    ButtonKind::Secondary,
                    |s: &mut State, _| s.new_folder = None,
                ))
                .child(button(
                    "new-folder-create",
                    t.create,
                    p,
                    ButtonKind::Primary,
                    |s: &mut State, _| s.submit_new_folder(),
                )),
        );

    layer("new-folder-layer", panel)
}

pub fn confirm(s: &State, p: &Palette) -> El {
    let Some(confirm) = &s.confirm else {
        return el();
    };
    let t = s.t();
    let name = confirm
        .path
        .rsplit('/')
        .next()
        .unwrap_or(&confirm.path)
        .trim_end_matches(".md");
    let body = t.confirm_body.replace("{}", name);

    let panel = col()
        .key("confirm-dialog")
        .w(400.0)
        .gap(10.0)
        .padding(18.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.38))
        .child(text(t.confirm_title).font(type_::title()).color(p.text))
        .child(text(body).font(type_::body()).color(p.muted).wrap())
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(button(
                    "delete-cancel",
                    t.cancel,
                    p,
                    ButtonKind::Secondary,
                    |s: &mut State, _| {
                        s.confirm = None;
                    },
                ))
                .child(button(
                    "delete-confirm",
                    t.delete,
                    p,
                    ButtonKind::Danger,
                    |s: &mut State, _| {
                        s.confirm_delete();
                    },
                )),
        );

    layer("confirm-layer", panel)
}

fn layer(key: &'static str, panel: El) -> El {
    el().key(key)
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| {
            if s.rename.is_some() {
                s.rename = None;
            } else if s.new_folder.is_some() {
                s.new_folder = None;
            } else {
                s.confirm = None;
            }
        })
        .child(panel)
}

#[derive(Clone, Copy)]
enum ButtonKind {
    Primary,
    Secondary,
    Danger,
}

fn button(
    key: &'static str,
    label: &'static str,
    p: &Palette,
    kind: ButtonKind,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let fill = match kind {
        ButtonKind::Primary => p.accent,
        ButtonKind::Secondary => p.bg,
        ButtonKind::Danger => p.danger,
    };
    row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .h(30.0)
        .px(14.0)
        .center()
        .radius(7.0)
        .fill(fill)
        .border(
            if matches!(kind, ButtonKind::Secondary) {
                1.0
            } else {
                0.0
            },
            p.border,
        )
        .hover(fill.alpha(0.86))
        .on_press_tx(f)
        .child(
            text(label)
                .font(type_::label())
                .color(if matches!(kind, ButtonKind::Secondary) {
                    p.text
                } else {
                    p.editor
                }),
        )
}
