//! Compact vault switcher anchored above the sidebar's vault button.

use std::path::PathBuf;

use crate::ui::type_;
use rune::{Color, El, col, el, icon, row, text};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let t = s.t();
    let current = s.root.as_ref().map(|root| root.display().to_string());
    let mut list = col().key("vault-menu-list").w_full().gap(1.0);

    if s.recent.is_empty() {
        list = list.child(
            text(t.vaults_empty)
                .key("vault-menu-empty")
                .font(type_::section())
                .color(p.faint)
                .padding(8.0)
                .wrap(),
        );
    }
    for path in s.recent.iter().take(6) {
        let full = PathBuf::from(path);
        let name = full
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone());
        let is_current = current.as_deref() == Some(path.as_str());
        let target = full.clone();
        list = list.child(
            row()
                .key(format!("vault-menu-{path}"))
                .role("button")
                .focusable(true)
                .label(name.clone())
                .w_full()
                .h(30.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .fill(if is_current {
                    p.accent_soft
                } else {
                    Color::BLACK.alpha(0.0)
                })
                .hover(p.hover)
                .on_press(move |s: &mut State| {
                    s.vault_menu = false;
                    s.open_vault(target.clone());
                })
                .micro_press()
                .child(
                    text(name)
                        .font(type_::label())
                        .color(if is_current { p.text } else { p.muted })
                        .truncate()
                        .grow(1.0),
                )
                .children(is_current.then(|| icon(&icons::CHECK, 12.0).color(p.accent))),
        );
    }

    let panel = col()
        .key("vault-menu")
        .w(248.0)
        .gap(1.0)
        .padding(6.0)
        .radius(11.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(22.0, 48.0, Color::BLACK.alpha(0.4))
        .micro_popover()
        .child(list)
        .child(
            el().w_full()
                .py(4.0)
                .child(el().h(1.0).w_full().fill(p.border)),
        )
        .child(
            row()
                .key("vault-manage")
                .role("button")
                .focusable(true)
                .label(t.manage_vaults)
                .w_full()
                .h(32.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .hover(p.hover)
                .on_press(|s: &mut State| {
                    s.vault_menu = false;
                    s.open_vault_switcher();
                })
                .micro_press()
                .child(icon(&icons::VAULTS, 14.0).color(p.accent))
                .child(
                    text(t.manage_vaults)
                        .font(type_::label())
                        .color(p.text)
                        .grow(1.0),
                ),
        );

    el().key("vault-menu-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::BLACK.alpha(0.0))
        .modal(true, |s: &mut State| s.vault_menu = false)
        .child(
            el().key("vault-menu-scrim")
                .w_full()
                .h_full()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .on_background_press(|s: &mut State| s.vault_menu = false),
        )
        .child(panel.pin(Some(8.0), None, None, Some(104.0)))
}
