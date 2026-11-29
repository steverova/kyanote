//! The vault tree: folders, notes and the buttons above them.

use std::path::PathBuf;

use rune::tok::type_;
use rune::{El, ScrollSpec, Tx, col, el, icon, row, text};

use super::{icon_button, icon_label_button, open_folder};
use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{MenuTarget, State};
use crate::theme::{Palette, accent};

pub fn view(s: &State, p: &Palette, dark: bool) -> El {
    let t = s.t();
    let mut list = col()
        .key("tree")
        .w_full()
        .gap(1.0)
        .px(6.0)
        .py(6.0)
        .micro_controls()
        .instant_changes();
    for (i, entry) in s.rows.iter().enumerate() {
        if !s.row_visible(i) {
            continue;
        }
        let selected = !entry.is_dir && s.current.as_deref() == Some(entry.path.as_str());
        let mut item = row()
            .key(format!("row-{}", entry.path))
            .w_full()
            .h(26.0)
            .gap(6.0)
            .center_y()
            .radius(5.0)
            .pl(6.0 + entry.depth as f32 * 13.0)
            .pr(6.0);
        let tint = s.icon_color(&entry.path).map(|index| accent(index, dark));
        if selected {
            item = item.fill(tint.map(|color| color.alpha(0.14)).unwrap_or(p.accent_soft));
        } else {
            item = item.hover(p.hover);
        }
        if entry.is_dir {
            let open = s.expanded.contains(&entry.path);
            let path = entry.path.clone();
            let menu_path = entry.path.clone();
            item = item
                .child(
                    icon(
                        if open {
                            &icons::CHEVRON_DOWN
                        } else {
                            &icons::CHEVRON_RIGHT
                        },
                        12.0,
                    )
                    .color(p.faint),
                )
                .child(
                    icon(
                        if open {
                            &icons::FOLDER_OPEN
                        } else {
                            &icons::FOLDER
                        },
                        14.0,
                    )
                    .color(tint.unwrap_or(if open {
                        p.accent
                    } else {
                        p.faint
                    })),
                )
                .child(
                    text(entry.name.clone())
                        .font(type_::LABEL)
                        .color(if open { p.text } else { p.muted })
                        .truncate()
                        .grow(1.0),
                )
                .children(tint.map(|color| el().size(5.0, 5.0).radius(2.5).fill(color)))
                .children(
                    s.is_pinned(&entry.path)
                        .then(|| icon(&icons::PIN, 11.0).color(p.faint)),
                )
                .on_press_tx(move |s: &mut State, _| s.toggle_dir(&path))
                .on_secondary_press(move |s: &mut State, press, _| {
                    s.open_menu(press.x, press.y, MenuTarget::Folder(menu_path.clone()));
                });
        } else {
            let path = entry.path.clone();
            let menu_path = entry.path.clone();
            item = item
                .child(
                    icon(&icons::FILE_TEXT, 14.0).color(tint.unwrap_or(if selected {
                        p.accent
                    } else {
                        p.faint
                    })),
                )
                .child(
                    text(entry.name.trim_end_matches(".md"))
                        .font(type_::LABEL)
                        .color(if selected { p.text } else { p.muted })
                        .truncate()
                        .grow(1.0),
                )
                .children(tint.map(|color| el().size(5.0, 5.0).radius(2.5).fill(color)))
                .children(
                    s.is_pinned(&entry.path)
                        .then(|| icon(&icons::PIN, 11.0).color(p.faint)),
                )
                .on_press_tx(move |s: &mut State, tx: &mut Tx| s.open_note(&path, tx))
                .on_secondary_press(move |s: &mut State, press, _| {
                    s.open_menu(press.x, press.y, MenuTarget::Note(menu_path.clone()));
                });
        }
        list = list.child(item);
    }

    let header = col()
        .key("sidebar-header")
        .w_full()
        .gap(6.0)
        .px(10.0)
        .pt(12.0)
        .pb(8.0)
        .child(
            row()
                .key("vault-head")
                .w_full()
                .gap(7.0)
                .center_y()
                .radius(5.0)
                .hover(p.hover)
                .on_secondary_press(|s: &mut State, press, _| {
                    s.open_menu(press.x, press.y, MenuTarget::Vault);
                })
                .child(icon(&icons::FOLDER, 13.0).color(p.accent))
                .child(
                    text(s.vault_name())
                        .font(type_::LABEL)
                        .color(p.text)
                        .truncate()
                        .grow(1.0),
                )
                .child(icon_button(
                    "refresh",
                    &icons::REFRESH,
                    t.refresh,
                    p,
                    |s: &mut State, _| {
                        s.rescan();
                    },
                ))
                .child(icon_button(
                    "open-other",
                    &icons::FOLDER_PLUS,
                    t.open_vault,
                    p,
                    |s: &mut State, tx: &mut Tx| open_folder(tx, s.t().open_vault_title),
                )),
        )
        .child(
            row()
                .key("new-note")
                .role("button")
                .label(t.new_note)
                .w_full()
                .h(28.0)
                .px(8.0)
                .gap(7.0)
                .center_y()
                .radius(6.0)
                .hover(p.hover)
                .on_press_tx(|s: &mut State, _| s.new_note())
                .child(icon(&icons::FILE_PLUS, 14.0).color(p.accent))
                .child(text(t.new_note).font(type_::LABEL).color(p.muted).grow(1.0)),
        );

    let search = row()
        .key("search")
        .w_full()
        .h(30.0)
        .px(8.0)
        .gap(7.0)
        .center_y()
        .radius(6.0)
        .fill(p.bg)
        .border(1.0, p.border)
        .hover(p.hover)
        .on_press(|s: &mut State| s.open_switcher())
        .child(icon(&icons::SEARCH, 13.0).color(p.faint))
        .child(
            text(t.search_placeholder)
                .font(type_::LABEL)
                .color(p.faint)
                .grow(1.0),
        )
        .child(text("⌘O").font(type_::SECTION).color(p.faint));

    let search_all = row()
        .key("search-all")
        .role("button")
        .label(t.search_all)
        .w_full()
        .h(28.0)
        .px(8.0)
        .gap(7.0)
        .center_y()
        .radius(6.0)
        .hover(p.hover)
        .on_press(|s: &mut State| s.open_search())
        .child(icon(&icons::SEARCH, 13.0).color(p.accent))
        .child(
            text(t.search_all)
                .font(type_::LABEL)
                .color(p.muted)
                .grow(1.0),
        )
        .child(text("⌘⇧F").font(type_::SECTION).color(p.faint));

    let empty = if s.rows.is_empty() {
        Some(
            row()
                .key("empty-tree")
                .gap(8.0)
                .padding(10.0)
                .child(icon(&icons::INFO, 14.0).color(p.faint))
                .child(
                    text(t.empty_vault)
                        .font(type_::SECTION)
                        .color(p.faint)
                        .wrap(),
                ),
        )
    } else {
        None
    };

    let mut tree = list
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .w_full()
        .grow(1.0)
        .min_h(0.0);
    if let Some(empty) = empty {
        tree = tree.child(empty);
    }

    col()
        .key("sidebar")
        .w(s.sidebar_w)
        .h_full()
        .fill(p.sidebar)
        .border_sides([0.0, 1.0, 0.0, 0.0], p.border)
        .child(header)
        .child(el().px(10.0).pb(4.0).child(search))
        .child(el().px(10.0).pb(6.0).child(search_all))
        .child(tree)
        .child(vaults_section(s, p, t))
        .child(
            row()
                .key("sidebar-footer")
                .w_full()
                .h(38.0)
                .px(8.0)
                .gap(4.0)
                .center_y()
                .border_sides([1.0, 0.0, 0.0, 0.0], p.border)
                .child(
                    icon_label_button(
                        "sidebar-settings",
                        &icons::SETTINGS,
                        t.settings,
                        p,
                        |s: &mut State, _| s.open_settings(),
                    )
                    .grow(1.0),
                )
                .child(icon_button(
                    "sidebar-theme",
                    if s.dark(s.system_dark.get()) {
                        &icons::SUN
                    } else {
                        &icons::MOON
                    },
                    if s.dark(s.system_dark.get()) {
                        t.light
                    } else {
                        t.dark
                    },
                    p,
                    |s: &mut State, _| s.toggle_theme(),
                )),
        )
}

fn vaults_section(s: &State, p: &Palette, t: &crate::i18n::Strings) -> El {
    let current = s.root.as_ref().map(|root| root.display().to_string());
    let mut list = col().key("sidebar-vault-list").w_full().gap(1.0);
    for path in s.recent.iter().take(5) {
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
                .key(format!("sidebar-vault-{path}"))
                .w_full()
                .h(24.0)
                .px(5.0)
                .gap(6.0)
                .center_y()
                .radius(4.0)
                .fill(if is_current {
                    p.accent_soft
                } else {
                    rune::Color::BLACK.alpha(0.0)
                })
                .hover(p.hover)
                .child(
                    row()
                        .key("sidebar-vault-open")
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(6.0)
                        .center_y()
                        .on_press(move |s: &mut State| s.open_vault(target.clone()))
                        .child(icon(&icons::FOLDER, 12.0).color(if is_current {
                            p.accent
                        } else {
                            p.faint
                        }))
                        .child(
                            text(name)
                                .font(type_::SECTION)
                                .color(if is_current { p.text } else { p.muted })
                                .truncate()
                                .grow(1.0),
                        )
                        .children(is_current.then(|| icon(&icons::CHECK, 11.0).color(p.accent))),
                )
                .child(
                    text("×")
                        .key("sidebar-vault-remove")
                        .font(type_::SECTION)
                        .color(p.faint)
                        .on_press(move |s: &mut State| s.remove_vault(&remove)),
                ),
        );
    }
    if s.recent.is_empty() {
        list = list.child(
            text(t.vaults_empty)
                .key("sidebar-vaults-empty")
                .font(type_::SECTION)
                .color(p.faint)
                .wrap(),
        );
    }

    col()
        .key("sidebar-vaults")
        .w_full()
        .gap(3.0)
        .px(8.0)
        .py(6.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.border)
        .child(
            row()
                .key("sidebar-vaults-head")
                .w_full()
                .h(20.0)
                .center_y()
                .gap(6.0)
                .child(icon(&icons::VAULTS, 11.0).color(p.faint))
                .child(text(t.vaults).font(type_::SECTION).color(p.faint).grow(1.0))
                .child(
                    text("+")
                        .key("sidebar-vault-add")
                        .font(type_::LABEL)
                        .color(p.faint)
                        .help(t.open_another)
                        .on_press_tx(|s: &mut State, tx: &mut Tx| {
                            open_folder(tx, s.t().open_vault_title)
                        }),
                ),
        )
        .child(
            list.scroll(ScrollSpec {
                stick_bottom: false,
            })
            .w_full()
            .max_h(110.0)
            .min_h(0.0),
        )
}
