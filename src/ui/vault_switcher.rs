//! Vault list: switch between recent vaults or forget one.

use std::path::PathBuf;

use crate::ui::type_;
use rune::{El, Tx, col, el, icon, row, text};

use super::open_folder;
use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let t = s.t();
    let current = s.root.as_ref().map(|root| root.display().to_string());
    let mut list = col().key("vault-list").w_full().gap(1.0).padding(4.0);

    if s.recent.is_empty() {
        list = list.child(
            text(t.vaults_empty)
                .key("vaults-empty")
                .font(type_::section())
                .color(p.faint)
                .padding(10.0)
                .wrap(),
        );
    }
    for path in &s.recent {
        let full = PathBuf::from(path);
        let name = full
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone());
        let is_current = current.as_deref() == Some(path.as_str());
        let target = full.clone();
        let remove = path.clone();
        list = list.child(
            row()
                .key(format!("vault-{path}"))
                .w_full()
                .h(46.0)
                .px(8.0)
                .gap(9.0)
                .center_y()
                .radius(6.0)
                .fill(if is_current {
                    p.accent_soft
                } else {
                    rune::Color::BLACK.alpha(0.0)
                })
                .hover(p.hover)
                .child(
                    row()
                        .key("vault-open")
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(9.0)
                        .center_y()
                        .on_press_tx(move |s: &mut State, _: &mut Tx| {
                            s.vault_switcher = false;
                            s.open_vault(target.clone());
                        })
                        .child(icon(&icons::FOLDER, 15.0).color(if is_current {
                            p.accent
                        } else {
                            p.muted
                        }))
                        .child(
                            col()
                                .gap(0.0)
                                .grow(1.0)
                                .min_w(0.0)
                                .child(text(name).font(type_::label()).color(p.text).truncate())
                                .child(
                                    text(path.clone())
                                        .font(type_::section())
                                        .color(p.faint)
                                        .truncate(),
                                ),
                        )
                        .children(is_current.then(|| icon(&icons::CHECK, 14.0).color(p.accent))),
                )
                .child(
                    row()
                        .key("vault-remove")
                        .role("button")
                        .focusable(true)
                        .label(t.remove_vault)
                        .help(t.remove_vault)
                        .size(22.0, 22.0)
                        .center()
                        .radius(4.0)
                        .hover(p.hover)
                        .on_press(move |s: &mut State| s.remove_vault(&remove))
                        .child(icon(&icons::CLOSE, 12.0).color(p.faint)),
                ),
        );
    }

    let panel = col()
        .key("vault-switcher")
        .w(560.0)
        .max_w(560.0)
        .gap(8.0)
        .padding(12.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 52.0, rune::Color::BLACK.alpha(0.4))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(icon(&icons::VAULTS, 16.0).color(p.accent))
                .child(text(t.vaults).font(type_::title()).color(p.text).grow(1.0))
                .child(
                    row()
                        .key("vaults-close")
                        .role("button")
                        .focusable(true)
                        .label(t.cancel)
                        .size(24.0, 24.0)
                        .center()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.vault_switcher = false)
                        .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
                ),
        )
        .child(
            list.scroll(rune::ScrollSpec {
                stick_bottom: false,
            })
            .w_full()
            .max_h(300.0)
            .min_h(0.0),
        )
        .child(
            row()
                .key("vault-open-another")
                .role("button")
                .focusable(true)
                .label(t.open_another)
                .w_full()
                .h(32.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .hover(p.hover)
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    s.vault_switcher = false;
                    open_folder(tx, s.t().open_vault_title);
                })
                .child(icon(&icons::FOLDER_PLUS, 14.0).color(p.accent))
                .child(
                    text(t.open_another)
                        .font(type_::label())
                        .color(p.muted)
                        .grow(1.0),
                ),
        );

    el().key("vault-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| s.vault_switcher = false)
        .child(panel)
}
