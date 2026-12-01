//! The vault tree: folders, notes and the buttons above them.

use crate::ui::type_;
use rune::{El, ScrollSpec, Tx, col, el, icon, row, text};

use super::{icon_button, icon_label_button, icon_toggle, open_folder};
use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{MenuTarget, SidebarView, State};
use crate::theme::{Palette, accent};

pub fn view(s: &State, p: &Palette, dark: bool) -> El {
    let t = s.t();
    let mut list = col()
        .key("tree")
        .role("tree")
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
            .role("treeitem")
            .label(entry.name.clone())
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
                .expanded(open)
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
                        .font(type_::label())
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
                        .font(type_::label())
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
                        .font(type_::label())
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
                .focusable(true)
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
                .child(
                    text(t.new_note)
                        .font(type_::label())
                        .color(p.muted)
                        .grow(1.0),
                ),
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
                .font(type_::label())
                .color(p.faint)
                .grow(1.0),
        )
        .child(text("⌘O").font(type_::section()).color(p.faint));

    let search_all = row()
        .key("search-all")
        .role("button")
        .focusable(true)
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
                .font(type_::label())
                .color(p.muted)
                .grow(1.0),
        )
        .child(text("⌘⇧F").font(type_::section()).color(p.faint));

    let empty = if s.rows.is_empty() {
        Some(
            row()
                .key("empty-tree")
                .gap(8.0)
                .padding(10.0)
                .child(icon(&icons::INFO, 14.0).color(p.faint))
                .child(
                    text(t.empty_vault)
                        .font(type_::section())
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
    let content = match s.sidebar_view {
        SidebarView::Files => col()
            .key("files-pane")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(boards_section(s, p, t))
            .child(tree),
        SidebarView::Bookmarks => notes_view(s, p, t, true),
        SidebarView::Recent => notes_view(s, p, t, false),
        SidebarView::Tags => tags_view(s, p, t),
    };

    col()
        .key("sidebar")
        .w(s.sidebar_w)
        .h_full()
        .fill(p.sidebar)
        .border_sides([0.0, 1.0, 0.0, 0.0], p.border)
        .on_secondary_press(|s: &mut State, press, _| {
            s.open_menu(press.x, press.y, MenuTarget::Sidebar)
        })
        .child(views_bar(s, p, t))
        .child(header)
        .child(el().px(10.0).pb(4.0).child(search))
        .child(el().px(10.0).pb(6.0).child(search_all))
        .child(content)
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
                    "sidebar-trash",
                    &icons::TRASH,
                    t.trash,
                    p,
                    |s: &mut State, _| s.open_trash(),
                ))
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

fn views_bar(s: &State, p: &Palette, t: &crate::i18n::Strings) -> El {
    row()
        .key("sidebar-views")
        .w_full()
        .h(40.0)
        .px(6.0)
        .gap(3.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .micro_chrome()
        .child(icon_toggle(
            "view-files",
            &icons::FOLDER,
            t.folders_view,
            s.sidebar_view == SidebarView::Files,
            p,
            |s: &mut State, _| s.set_sidebar_view(SidebarView::Files),
        ))
        .child(icon_toggle(
            "view-search",
            &icons::SEARCH,
            t.search,
            false,
            p,
            |s: &mut State, _| s.open_search(),
        ))
        .child(icon_toggle(
            "view-bookmarks",
            &icons::PIN,
            t.bookmarks_view,
            s.sidebar_view == SidebarView::Bookmarks,
            p,
            |s: &mut State, _| s.set_sidebar_view(SidebarView::Bookmarks),
        ))
        .child(icon_toggle(
            "view-tags",
            &icons::TAG,
            t.tags,
            s.sidebar_view == SidebarView::Tags,
            p,
            |s: &mut State, _| s.set_sidebar_view(SidebarView::Tags),
        ))
        .child(icon_toggle(
            "view-recent",
            &icons::CLOCK,
            t.recent_view,
            s.sidebar_view == SidebarView::Recent,
            p,
            |s: &mut State, _| s.set_sidebar_view(SidebarView::Recent),
        ))
}

fn boards_section(s: &State, p: &Palette, t: &crate::i18n::Strings) -> El {
    let mut section = col()
        .key("boards-section")
        .w_full()
        .gap(1.0)
        .px(6.0)
        .pt(4.0)
        .pb(2.0);
    section = section.child(
        row()
            .key("boards-head")
            .w_full()
            .h(24.0)
            .px(6.0)
            .center_y()
            .gap(6.0)
            .child(icon(&icons::BOARD, 13.0).color(p.accent))
            .child(
                text(t.boards)
                    .font(type_::section())
                    .color(p.accent)
                    .grow(1.0),
            )
            .child(
                row()
                    .key("new-board-sidebar")
                    .role("button")
                    .focusable(true)
                    .label(t.new_board)
                    .size(22.0, 22.0)
                    .center()
                    .radius(5.0)
                    .hover(p.hover)
                    .on_press(|s: &mut State| s.new_board_file())
                    .micro_press()
                    .child(icon(&icons::PLUS, 13.0).color(p.faint)),
            ),
    );
    for name in &s.board_files {
        let selected = s.board_open && s.board_file == *name;
        let file = name.clone();
        section = section.child(
            row()
                .key(format!("board-row-{name}"))
                .role("button")
                .focusable(true)
                .label(name.clone())
                .w_full()
                .h(26.0)
                .px(6.0)
                .gap(6.0)
                .center_y()
                .radius(5.0)
                .fill(if selected { p.accent_soft } else { p.sidebar })
                .hover(p.hover)
                .on_press(move |s: &mut State| s.open_board_file(&file))
                .on_secondary_press({
                    let file = name.clone();
                    move |s: &mut State, press, _| {
                        s.open_menu(
                            press.x,
                            press.y,
                            crate::state::MenuTarget::Board(file.clone()),
                        );
                    }
                })
                .child(icon(&icons::BOARD, 13.0).color(if selected { p.accent } else { p.faint }))
                .child(
                    text(name.clone())
                        .font(type_::label())
                        .color(if selected { p.text } else { p.muted })
                        .truncate()
                        .grow(1.0),
                ),
        );
    }
    section
}

fn tags_view(s: &State, p: &Palette, t: &crate::i18n::Strings) -> El {
    let mut list = col().key("tags-list").w_full().gap(1.0).px(6.0).py(6.0);
    let tags = s.tag_counts();
    if tags.is_empty() {
        list = list.child(
            text(t.tags)
                .font(type_::section())
                .color(p.faint)
                .padding(10.0),
        );
    }
    for (tag, count) in tags {
        let selected = tag.clone();
        let menu_tag = tag.clone();
        list = list.child(
            row()
                .key(format!("tag-view-{tag}"))
                .role("button")
                .focusable(true)
                .label(format!("#{tag} ({count})"))
                .w_full()
                .h(28.0)
                .px(7.0)
                .gap(7.0)
                .center_y()
                .radius(5.0)
                .hover(p.hover)
                .on_press(move |s: &mut State| s.search_tag(&selected))
                .on_secondary_press(move |s: &mut State, press, _| {
                    s.open_menu(
                        press.x,
                        press.y,
                        crate::state::MenuTarget::Tag(menu_tag.clone()),
                    );
                })
                .child(icon(&icons::TAG, 13.0).color(p.faint))
                .child(
                    text(format!("#{tag}"))
                        .font(type_::label())
                        .color(p.text)
                        .truncate()
                        .grow(1.0),
                )
                .child(
                    text(count.to_string())
                        .font(type_::section())
                        .color(p.faint),
                ),
        );
    }
    col()
        .key("tags-view")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(rune::ScrollSpec {
            stick_bottom: false,
        })
        .child(list)
}

fn notes_view(s: &State, p: &Palette, t: &crate::i18n::Strings, bookmarks: bool) -> El {
    let key = if bookmarks {
        "bookmarks"
    } else {
        "recent-notes"
    };
    let empty = if bookmarks {
        t.bookmarks_empty
    } else {
        t.recent_empty
    };
    let mut list = col()
        .key(key)
        .w_full()
        .gap(1.0)
        .px(6.0)
        .py(6.0)
        .micro_controls()
        .instant_changes();
    let items: Vec<&crate::vault::NoteMeta> = if bookmarks {
        s.notes
            .iter()
            .filter(|note| s.is_pinned(&note.path))
            .collect()
    } else {
        s.recent_notes
            .iter()
            .filter_map(|path| s.notes.iter().find(|note| &note.path == path))
            .collect()
    };
    if items.is_empty() {
        list = list.child(
            row()
                .key(format!("{key}-empty"))
                .w_full()
                .gap(8.0)
                .padding(10.0)
                .child(icon(&icons::INFO, 14.0).color(p.faint))
                .child(
                    text(empty)
                        .font(type_::section())
                        .color(p.faint)
                        .wrap()
                        .grow(1.0),
                ),
        );
    }
    for note in items {
        let selected = s.current.as_deref() == Some(note.path.as_str());
        let path = note.path.clone();
        let menu = path.clone();
        let parent = note.path.rsplit_once('/').map(|(dir, _)| dir.to_string());
        let mut row = row()
            .key(format!("{key}-{}", note.path))
            .w_full()
            .h(32.0)
            .px(6.0)
            .gap(7.0)
            .center_y()
            .radius(5.0)
            .fill(if selected {
                p.accent_soft
            } else {
                rune::Color::BLACK.alpha(0.0)
            })
            .hover(p.hover)
            .on_press_tx(move |s: &mut State, tx: &mut Tx| s.open_note(&path, tx))
            .on_secondary_press(move |s: &mut State, press, _| {
                s.open_menu(press.x, press.y, MenuTarget::Note(menu.clone()));
            })
            .micro_press()
            .child(
                icon(
                    if bookmarks {
                        &icons::PIN
                    } else {
                        &icons::CLOCK
                    },
                    12.0,
                )
                .color(if selected { p.accent } else { p.faint }),
            )
            .child(
                col().gap(0.0).grow(1.0).min_w(0.0).child(
                    text(note.title.clone())
                        .font(type_::label())
                        .color(if selected { p.text } else { p.muted })
                        .truncate(),
                ),
            );
        if let Some(parent) = parent {
            row = row.child(
                text(parent)
                    .font(type_::section())
                    .color(p.faint)
                    .truncate(),
            );
        }
        list = list.child(row);
    }
    col()
        .key(format!("{key}-pane"))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(list)
}

fn vaults_section(s: &State, p: &Palette, t: &crate::i18n::Strings) -> El {
    col()
        .key("sidebar-vaults")
        .w_full()
        .px(8.0)
        .py(6.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.border)
        .child(
            row()
                .key("vault-switch")
                .role("button")
                .focusable(true)
                .label(t.switch_vault)
                .help(t.switch_vault)
                .w_full()
                .h(30.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(7.0)
                .hover(p.hover)
                .on_press(|s: &mut State| s.open_vault_menu())
                .micro_press()
                .child(icon(&icons::VAULTS, 13.0).color(p.accent))
                .child(
                    text(s.vault_name())
                        .font(type_::label())
                        .color(p.text)
                        .truncate()
                        .grow(1.0),
                )
                .child(icon(&icons::CHEVRON_DOWN, 12.0).color(p.faint)),
        )
}
