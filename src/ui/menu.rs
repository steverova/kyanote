//! The in-window context menu opened by right-clicking tabs, notes, folders or the vault.

use crate::ui::type_;
use rune::{El, Icon, Tx, col, el, icon, row, text};

use super::open_folder;
use crate::format::Format;
use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{MenuTarget, State};
use crate::theme::{ACCENT_COUNT, Palette, accent};

pub fn view(s: &State, p: &Palette, dark: bool) -> El {
    let Some(menu) = &s.menu else { return el() };
    let t = s.t();
    let target = menu.target.clone();
    let (view_w, view_h) = s.viewport.get();
    let width = 248.0;
    let height: f32 = match target {
        MenuTarget::Note(_) => 640.0,
        MenuTarget::Folder(_) => 360.0,
        MenuTarget::Vault => 300.0,
        MenuTarget::Sidebar => 520.0,
        MenuTarget::Actions => 150.0,
        MenuTarget::Selection(_) => 170.0,
        MenuTarget::Tag(_) => 150.0,
        MenuTarget::Board(_) => 320.0,
        MenuTarget::Editor => 600.0,
    };
    let height = height.min((view_h - 16.0).max(200.0));
    let x = menu.x.clamp(8.0, (view_w - width - 8.0).max(8.0));
    let y = menu.y.clamp(8.0, (view_h - height - 8.0).max(8.0));

    let mut separator_index = 0usize;
    let mut panel = col()
        .key("context-menu")
        .w(width)
        .gap(1.0)
        .padding(6.0)
        .radius(10.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(22.0, 45.0, rune::Color::BLACK.alpha(0.38))
        .max_h((view_h - 16.0).max(200.0))
        .scroll(rune::ScrollSpec {
            stick_bottom: false,
        })
        .micro_popover();

    match &target {
        MenuTarget::Note(path) => {
            panel = panel.child(heading(p, note_name(path)));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-new-tab",
                &icons::TAB,
                t.new_tab,
                p,
                false,
                move |s, tx| {
                    s.open_note_in_new_tab(&pth, tx);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-split",
                &icons::COLUMNS,
                t.open_side,
                p,
                false,
                move |s, _| {
                    s.open_split_preview(&pth);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-new-window",
                &icons::WINDOW,
                t.new_window,
                p,
                false,
                move |s, _| {
                    s.open_in_new_window(&pth);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-duplicate",
                &icons::COPY,
                t.duplicate,
                p,
                false,
                move |s, _| {
                    s.duplicate_note(&pth);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-note-info",
                &icons::INFO,
                t.note_info,
                p,
                false,
                move |s, _| {
                    s.open_note_info(&pth);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-note-graph",
                &icons::GRAPH,
                t.graph_local,
                p,
                false,
                move |s, _| {
                    s.open_note_graph(&pth);
                },
            ));
            if let Some(index) = s.tabs.iter().position(|tab| tab == path) {
                panel = panel.child(separator(p, &mut separator_index));
                panel = panel.child(
                    item(
                        "ctx-tab-left",
                        &icons::ARROW_LEFT,
                        t.move_tab_left,
                        p,
                        false,
                        move |s, _| {
                            if index > 0 {
                                s.move_tab(index, index - 1);
                            }
                        },
                    )
                    .disabled(index == 0),
                );
                panel = panel.child(
                    item(
                        "ctx-tab-right",
                        &icons::ARROW_RIGHT,
                        t.move_tab_right,
                        p,
                        false,
                        move |s, _| s.move_tab(index, index + 1),
                    )
                    .disabled(index + 1 >= s.tabs.len()),
                );
                panel = panel.child(item(
                    "ctx-tab-close",
                    &icons::CLOSE,
                    t.close_tab,
                    p,
                    false,
                    move |s, tx| s.close_tab(index, tx),
                ));
            }
            let folder = path
                .rsplit_once('/')
                .map(|(dir, _)| dir.to_string())
                .unwrap_or_default();
            panel = panel.child(item(
                "ctx-new-folder",
                &icons::FOLDER_PLUS,
                t.new_folder,
                p,
                false,
                move |s, _| {
                    s.start_new_folder(&folder);
                },
            ));
            let pinned = s.is_pinned(path);
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-pin",
                if pinned { &icons::PIN_OFF } else { &icons::PIN },
                if pinned { t.unpin } else { t.pin },
                p,
                false,
                move |s, _| {
                    s.toggle_pin(&pth);
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-rename",
                &icons::PENCIL,
                t.rename,
                p,
                false,
                move |s, _| {
                    s.start_rename(&pth);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-delete",
                &icons::TRASH,
                t.delete,
                p,
                true,
                move |s, _| {
                    s.request_delete(&pth);
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-copy-wikilink",
                &icons::LINK,
                t.copy_wikilink,
                p,
                false,
                move |s, tx| {
                    s.copy_wikilink(&pth, tx);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-copy",
                &icons::COPY,
                t.copy_path,
                p,
                false,
                move |s, tx| {
                    s.copy_path(&pth, tx);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-reveal",
                &icons::EXTERNAL,
                t.reveal,
                p,
                false,
                move |s, tx| {
                    s.reveal_path(&pth, tx);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-open-external",
                &icons::FOLDER_OPEN,
                t.open_external,
                p,
                false,
                move |s, tx| {
                    s.open_path_external(&pth, tx);
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-export-note-md",
                &icons::FILE_TEXT,
                t.export_md,
                p,
                false,
                move |s, tx| s.export_markdown_note(&pth, tx),
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-export-note-html",
                &icons::FILE_CODE,
                t.export_html,
                p,
                false,
                move |s, tx| s.export_html_note(&pth, tx),
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-export-note-pdf",
                &icons::FILE_DOWN,
                t.export_pdf,
                p,
                false,
                move |s, tx| s.export_pdf_note(&pth, tx),
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(color_label(p, t));
            panel = panel.child(color_row(s, p, dark, path));
        }
        MenuTarget::Folder(path) => {
            panel = panel.child(heading(p, note_name(path)));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-new-here",
                &icons::FILE_PLUS,
                t.new_note_here,
                p,
                false,
                move |s, _| {
                    s.new_note_in(&pth);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-new-folder-here",
                &icons::FOLDER_PLUS,
                t.new_folder,
                p,
                false,
                move |s, _| {
                    s.start_new_folder(&pth);
                },
            ));
            if s.board_enabled {
                let pth = path.clone();
                panel = panel.child(item(
                    "ctx-new-board-here",
                    &icons::BOARD,
                    t.new_board,
                    p,
                    false,
                    move |s, _| s.new_board_in(&pth),
                ));
            }
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-folder-rename",
                &icons::PENCIL,
                t.rename,
                p,
                false,
                move |s, _| {
                    s.start_folder_rename(&pth);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-folder-search",
                &icons::SEARCH,
                t.search_in_folder,
                p,
                false,
                move |s, _| {
                    s.search_in_folder(&pth);
                },
            ));
            let pinned = s.is_pinned(path);
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-pin",
                if pinned { &icons::PIN_OFF } else { &icons::PIN },
                if pinned { t.unpin } else { t.pin },
                p,
                false,
                move |s, _| {
                    s.toggle_pin(&pth);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-delete",
                &icons::TRASH,
                t.delete,
                p,
                true,
                move |s, _| {
                    s.request_delete(&pth);
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-copy-relative",
                &icons::LINK,
                t.copy_relative_path,
                p,
                false,
                move |s, tx| {
                    s.copy_relative_path(&pth, tx);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-copy",
                &icons::COPY,
                t.copy_path,
                p,
                false,
                move |s, tx| {
                    s.copy_path(&pth, tx);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-reveal",
                &icons::EXTERNAL,
                t.reveal,
                p,
                false,
                move |s, tx| {
                    s.reveal_path(&pth, tx);
                },
            ));
            let pth = path.clone();
            panel = panel.child(item(
                "ctx-folder-open",
                &icons::FOLDER_OPEN,
                t.open_in_explorer,
                p,
                false,
                move |s, tx| {
                    s.open_path_external(&pth, tx);
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(color_label(p, t));
            panel = panel.child(color_row(s, p, dark, path));
        }
        MenuTarget::Board(path) => {
            panel = panel.child(heading(p, note_name(path)));
            let file = path.clone();
            panel = panel.child(item(
                "ctx-board-open",
                &icons::BOARD,
                t.edit,
                p,
                false,
                move |s, _| s.open_board_file(&file),
            ));
            let file = path.clone();
            panel = panel.child(item(
                "ctx-board-rename",
                &icons::PENCIL,
                t.rename,
                p,
                false,
                move |s, _| s.start_board_rename(&file),
            ));
            let file = path.clone();
            panel = panel.child(item(
                "ctx-board-duplicate",
                &icons::COPY,
                t.duplicate_board,
                p,
                false,
                move |s, _| s.duplicate_board(&file),
            ));
            let file = path.clone();
            panel = panel.child(item(
                "ctx-board-png",
                &icons::FILE_DOWN,
                t.export_png,
                p,
                false,
                move |s, tx| s.export_board_png_file(&file, tx),
            ));
            panel = panel.child(separator(p, &mut separator_index));
            let file = path.clone();
            panel = panel.child(item(
                "ctx-board-copy",
                &icons::COPY,
                t.copy_path,
                p,
                false,
                move |s, tx| s.copy_path(&file, tx),
            ));
            let file = path.clone();
            panel = panel.child(item(
                "ctx-board-reveal",
                &icons::EXTERNAL,
                t.reveal,
                p,
                false,
                move |s, tx| s.reveal_path(&file, tx),
            ));
            let file = path.clone();
            panel = panel.child(item(
                "ctx-board-external",
                &icons::FOLDER_OPEN,
                t.open_external,
                p,
                false,
                move |s, tx| s.open_path_external(&file, tx),
            ));
            let file = path.clone();
            panel = panel.child(item(
                "ctx-board-new-window",
                &icons::WINDOW,
                t.new_window,
                p,
                false,
                move |s, _| s.open_board_in_new_window(&file),
            ));
            panel = panel.child(separator(p, &mut separator_index));
            let file = path.clone();
            panel = panel.child(item(
                "ctx-board-delete",
                &icons::TRASH,
                t.delete,
                p,
                true,
                move |s, _| s.delete_board_file(&file),
            ));
        }
        MenuTarget::Tag(tag) => {
            panel = panel.child(heading(p, &format!("#{tag}")));
            let selected = tag.clone();
            panel = panel.child(item(
                "ctx-tag-rename",
                &icons::PENCIL,
                t.rename,
                p,
                false,
                move |s, _| s.start_tag_rename(&selected),
            ));
            let selected = tag.clone();
            panel = panel.child(item(
                "ctx-tag-filter",
                &icons::SEARCH,
                t.search,
                p,
                false,
                move |s, _| {
                    s.menu = None;
                    s.search_tag(&selected);
                },
            ));
            let selected = tag.clone();
            panel = panel.child(item(
                "ctx-tag-copy",
                &icons::COPY,
                t.copy_tag,
                p,
                false,
                move |s, tx| s.copy_tag(&selected, tx),
            ));
        }
        MenuTarget::Editor => {
            panel = panel.child(heading(p, t.editor));
            panel = panel.child(item(
                "ctx-editor-cut",
                &icons::SCISSORS,
                t.cut,
                p,
                false,
                |s, tx| {
                    s.cut_text_selection(tx);
                    s.menu = None;
                },
            ));
            panel = panel.child(item(
                "ctx-editor-copy",
                &icons::COPY,
                t.copy,
                p,
                false,
                |s, tx| {
                    s.copy_text_selection(tx);
                    s.menu = None;
                },
            ));
            panel = panel.child(item(
                "ctx-editor-paste",
                &icons::CLIPBOARD,
                t.paste,
                p,
                false,
                |s, tx| {
                    s.paste_text_selection(tx);
                    s.menu = None;
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-editor-select-all",
                &icons::SELECT_ALL,
                t.select_all,
                p,
                false,
                |s, tx| {
                    s.select_all_text(tx);
                    s.menu = None;
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(group_label(p, t.format));
            for (key, glyph, label, format) in [
                ("ctx-format-bold", &icons::BOLD, t.bold, Format::Bold),
                (
                    "ctx-format-italic",
                    &icons::ITALIC,
                    t.italic,
                    Format::Italic,
                ),
                (
                    "ctx-format-strike",
                    &icons::STRIKE,
                    t.strike,
                    Format::Strike,
                ),
                (
                    "ctx-format-h1",
                    &icons::HEADING_1,
                    t.heading1,
                    Format::Heading1,
                ),
                (
                    "ctx-format-bullet",
                    &icons::BULLET_LIST,
                    t.bullet_list,
                    Format::BulletList,
                ),
                (
                    "ctx-format-task",
                    &icons::TASK_LIST,
                    t.task_list,
                    Format::TaskList,
                ),
                ("ctx-format-quote", &icons::QUOTE, t.quote, Format::Quote),
                (
                    "ctx-format-code",
                    &icons::CODE,
                    t.inline_code,
                    Format::InlineCode,
                ),
                (
                    "ctx-format-clear",
                    &icons::ERASER,
                    t.clear_format,
                    Format::Clear,
                ),
            ] {
                panel = panel.child(item(key, glyph, label, p, false, move |s, tx| {
                    s.apply_format(format, tx);
                    s.menu = None;
                }));
            }
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-insert-note-link",
                &icons::LINK,
                t.wikilink,
                p,
                false,
                |s, _| {
                    s.open_note_link_dialog();
                    s.menu = None;
                },
            ));
            panel = panel.child(item(
                "ctx-insert-link",
                &icons::LINK2,
                t.link,
                p,
                false,
                |s, _| {
                    s.open_link_dialog();
                    s.menu = None;
                },
            ));
            panel = panel.child(item(
                "ctx-insert-image",
                &icons::IMAGE,
                t.image,
                p,
                false,
                |s, _| {
                    s.open_image_dialog();
                    s.menu = None;
                },
            ));
            panel = panel.child(item(
                "ctx-insert-table",
                &icons::TABLE,
                t.table,
                p,
                false,
                |s, tx| {
                    s.apply_format(Format::Table, tx);
                    s.menu = None;
                },
            ));
            panel = panel.child(item(
                "ctx-insert-code",
                &icons::CODE_BLOCK,
                t.code_block,
                p,
                false,
                |s, _| {
                    s.open_code_dialog();
                    s.menu = None;
                },
            ));
            panel = panel.child(item(
                "ctx-insert-rule",
                &icons::RULE,
                t.rule,
                p,
                false,
                |s, tx| {
                    s.apply_format(Format::Rule, tx);
                    s.menu = None;
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-format-json",
                &icons::BRACES,
                t.format_json,
                p,
                false,
                |s, tx| {
                    s.format_json(tx);
                    s.menu = None;
                },
            ));
            panel = panel.child(item(
                "ctx-edit-properties",
                &icons::FILE_TEXT,
                t.edit_properties,
                p,
                false,
                |s, _| {
                    s.open_frontmatter_editor();
                    s.menu = None;
                },
            ));
            panel = panel.child(item(
                "ctx-edit-table",
                &icons::TABLE,
                t.edit_table,
                p,
                false,
                |s, tx| {
                    s.edit_table_at_cursor(tx);
                    s.menu = None;
                },
            ));
        }
        MenuTarget::Selection(text) => {
            panel = panel.child(heading(p, t.copy_selection));
            let selected = text.clone();
            panel = panel.child(item(
                "ctx-copy-selection",
                &icons::COPY,
                t.copy_selection,
                p,
                false,
                move |s, tx| {
                    tx.copy(selected.clone());
                    s.menu = None;
                },
            ));
            let selected = text.clone();
            panel = panel.child(item(
                "ctx-search-selection",
                &icons::SEARCH,
                t.search_selection,
                p,
                false,
                move |s, _| {
                    s.menu = None;
                    s.search_for(&selected);
                },
            ));
            let selected = text.clone();
            panel = panel.child(item(
                "ctx-note-from-selection",
                &icons::FILE_PLUS,
                t.create_note_from_selection,
                p,
                false,
                move |s, _| {
                    s.menu = None;
                    s.create_note_from_selection(&selected);
                },
            ));
        }
        MenuTarget::Vault => {
            panel = panel.child(heading(p, &s.vault_name()));
            panel = panel.child(item(
                "ctx-new-note",
                &icons::FILE_PLUS,
                t.new_note,
                p,
                false,
                |s, _| {
                    s.new_note();
                },
            ));
            panel = panel.child(item(
                "ctx-new-folder",
                &icons::FOLDER_PLUS,
                t.new_folder,
                p,
                false,
                |s, _| s.start_new_folder(""),
            ));
            panel = panel.child(item(
                "ctx-vault-search",
                &icons::SEARCH,
                t.search_all,
                p,
                false,
                |s, _| s.open_search(),
            ));
            panel = panel.child(item(
                "ctx-vault-daily",
                &icons::CALENDAR,
                t.daily_note,
                p,
                false,
                |s, tx| s.open_daily_note(tx),
            ));
            panel = panel.child(item(
                "ctx-refresh",
                &icons::REFRESH,
                t.refresh,
                p,
                false,
                |s, _| {
                    s.rescan();
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-vault-expand-all",
                &icons::CHEVRON_DOWN,
                t.expand_all,
                p,
                false,
                |s, _| s.expand_all(),
            ));
            panel = panel.child(item(
                "ctx-vault-collapse-all",
                &icons::CHEVRON_UP,
                t.collapse_all,
                p,
                false,
                |s, _| s.collapse_all(),
            ));
            panel = panel.child(item(
                "ctx-vault-backup",
                &icons::HISTORY,
                t.backup_now,
                p,
                false,
                |s, _| s.backup_now(),
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-copy",
                &icons::COPY,
                t.copy_path,
                p,
                false,
                |s, tx| {
                    s.copy_path("", tx);
                },
            ));
            panel = panel.child(item(
                "ctx-reveal",
                &icons::EXTERNAL,
                t.reveal,
                p,
                false,
                |s, tx| {
                    s.reveal_path("", tx);
                },
            ));
            panel = panel.child(item(
                "ctx-vault-open-external",
                &icons::FOLDER_OPEN,
                t.open_in_explorer,
                p,
                false,
                |s, tx| {
                    s.open_path_external("", tx);
                },
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-settings",
                &icons::SETTINGS,
                t.settings,
                p,
                false,
                |s, _| {
                    s.open_settings();
                },
            ));
        }
        MenuTarget::Sidebar => {
            panel = panel.child(heading(p, &s.vault_name()));
            panel = panel.child(item(
                "ctx-sidebar-new-note",
                &icons::FILE_PLUS,
                t.new_note,
                p,
                false,
                |s, _| s.new_note(),
            ));
            panel = panel.child(item(
                "ctx-sidebar-new-folder",
                &icons::FOLDER_PLUS,
                t.new_folder,
                p,
                false,
                |s, _| s.start_new_folder(""),
            ));
            if s.board_enabled {
                panel = panel.child(item(
                    "ctx-sidebar-new-board",
                    &icons::BOARD,
                    t.new_board,
                    p,
                    false,
                    |s, _| s.new_board_in(""),
                ));
            }
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-sidebar-search",
                &icons::SEARCH,
                t.search_all,
                p,
                false,
                |s, _| s.open_search(),
            ));
            panel = panel.child(item(
                "ctx-sidebar-palette",
                &icons::COMMAND,
                t.commands,
                p,
                false,
                |s, _| s.open_palette(),
            ));
            panel = panel.child(item(
                "ctx-sidebar-daily",
                &icons::CALENDAR,
                t.daily_note,
                p,
                false,
                |s, tx| s.open_daily_note(tx),
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-sidebar-refresh",
                &icons::REFRESH,
                t.refresh,
                p,
                false,
                |s, _| s.rescan(),
            ));
            panel = panel.child(item(
                "ctx-sidebar-expand-all",
                &icons::CHEVRON_DOWN,
                t.expand_all,
                p,
                false,
                |s, _| s.expand_all(),
            ));
            panel = panel.child(item(
                "ctx-sidebar-collapse-all",
                &icons::CHEVRON_UP,
                t.collapse_all,
                p,
                false,
                |s, _| s.collapse_all(),
            ));
            panel = panel.child(item(
                "ctx-sidebar-backup",
                &icons::HISTORY,
                t.backup_now,
                p,
                false,
                |s, _| s.backup_now(),
            ));
            panel = panel.child(item(
                "ctx-sidebar-import",
                &icons::FILE_PLUS,
                t.import_files,
                p,
                false,
                |s, tx| s.import_files_dialog(tx),
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-sidebar-open",
                &icons::FOLDER_OPEN,
                t.open_another,
                p,
                false,
                |s, tx| open_folder(tx, s.t().open_vault_title),
            ));
            panel = panel.child(item(
                "ctx-sidebar-new-window",
                &icons::WINDOW,
                t.new_window,
                p,
                false,
                |s, _| s.open_new_window(),
            ));
            panel = panel.child(item(
                "ctx-sidebar-reveal",
                &icons::EXTERNAL,
                t.reveal,
                p,
                false,
                |s, tx| {
                    s.reveal_path("", tx);
                },
            ));
            panel = panel.child(item(
                "ctx-sidebar-hide",
                &icons::PANEL_LEFT,
                t.hide_sidebar,
                p,
                false,
                |s, _| s.toggle_sidebar(),
            ));
            panel = panel.child(separator(p, &mut separator_index));
            panel = panel.child(item(
                "ctx-sidebar-settings",
                &icons::SETTINGS,
                t.settings,
                p,
                false,
                |s, _| s.open_settings(),
            ));
        }
        MenuTarget::Actions => {
            panel = panel.child(heading(p, t.export));
            panel = panel.child(item(
                "ctx-export-pdf",
                &icons::FILE_DOWN,
                t.export_pdf,
                p,
                false,
                |s, tx| s.export_pdf(tx),
            ));
            panel = panel.child(item(
                "ctx-export-md",
                &icons::FILE_TEXT,
                t.export_md,
                p,
                false,
                |s, tx| s.export_markdown(tx),
            ));
            panel = panel.child(item(
                "ctx-export-html",
                &icons::FILE_CODE,
                t.export_html,
                p,
                false,
                |s, tx| s.export_html(tx),
            ));
        }
    }

    el().key("menu-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.18))
        .modal(true, |s: &mut State| s.menu = None)
        .child(
            el().key("menu-scrim")
                .w_full()
                .h_full()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .on_background_press(|s: &mut State| s.menu = None),
        )
        .child(panel.pin(Some(x), Some(y), None, None))
}

fn group_label(p: &Palette, label: &str) -> El {
    row()
        .key(format!("ctx-group-{label}"))
        .w_full()
        .gap(7.0)
        .px(8.0)
        .pt(4.0)
        .center_y()
        .child(
            text(label.to_string())
                .font(type_::section())
                .color(p.faint),
        )
}

fn color_label(p: &Palette, t: &crate::i18n::Strings) -> El {
    row()
        .key("ctx-color-label")
        .w_full()
        .gap(7.0)
        .px(8.0)
        .pt(4.0)
        .center_y()
        .child(icon(&icons::PALETTE, 12.0).color(p.faint))
        .child(text(t.icon_color).font(type_::section()).color(p.faint))
}

fn color_row(s: &State, p: &Palette, dark: bool, path: &str) -> El {
    let current = s.icon_color(path);
    let mut row = row().w_full().gap(5.0).px(7.0).pb(4.0).center_y();
    row = row.child(swatch(path, None, current.is_none(), p, p.bg));
    for index in 0..ACCENT_COUNT {
        row = row.child(swatch(
            path,
            Some(index),
            current == Some(index),
            p,
            accent(index, dark),
        ));
    }
    row
}

fn swatch(path: &str, index: Option<usize>, selected: bool, p: &Palette, fill: rune::Color) -> El {
    let path = path.to_string();
    let label = index.map_or_else(
        || "Predeterminado".to_string(),
        |index| format!("Color {}", index + 1),
    );
    let mut swatch = el()
        .key(format!(
            "icon-color-{}",
            index.map_or_else(|| "default".to_string(), |index| index.to_string())
        ))
        .role("radio")
        .label(label)
        .checked(selected)
        .size(22.0, 22.0)
        .radius(11.0)
        .fill(fill)
        .border(
            if selected { 2.0 } else { 1.0 },
            if selected { p.text } else { p.border },
        )
        .hover(p.hover)
        .on_press(move |s: &mut State| s.set_icon_color(&path, index))
        .micro_press();
    if index.is_none() {
        swatch = swatch.child(icon(&icons::ERASER, 11.0).color(p.faint));
    } else if selected {
        swatch = swatch.child(el().size(6.0, 6.0).radius(3.0).fill(p.editor));
    }
    swatch
}

fn heading(p: &Palette, label: &str) -> El {
    text(label)
        .key("ctx-heading")
        .font(type_::section())
        .color(p.faint)
        .truncate()
        .w_full()
        .padding(7.0)
}

fn separator(p: &Palette, index: &mut usize) -> El {
    let key = format!("ctx-sep-{}", *index);
    *index += 1;
    el().key(key)
        .w_full()
        .padding(3.0)
        .child(el().h(1.0).w_full().fill(p.border))
}

fn item(
    key: &'static str,
    glyph: &'static Icon,
    label: &str,
    p: &Palette,
    danger: bool,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let shortcut = shortcut_for(key);
    let mut item = row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .w_full()
        .h(28.0)
        .px(8.0)
        .gap(9.0)
        .center_y()
        .radius(5.0)
        .hover(p.hover)
        .on_press_tx(move |s: &mut State, tx: &mut Tx| {
            s.menu = None;
            f(s, tx);
        })
        .micro_press()
        .child(icon(glyph, 14.0).color(if danger { p.danger } else { p.muted }))
        .child(
            text(label)
                .font(type_::label())
                .color(if danger { p.danger } else { p.text })
                .grow(1.0),
        );
    if !shortcut.is_empty() {
        item = item.child(text(shortcut).font(type_::section()).color(p.faint));
    }
    item
}

fn shortcut_for(key: &str) -> &'static str {
    match key {
        "ctx-new-note" | "ctx-sidebar-new-note" => "⌘N",
        "ctx-new-tab" => "⌘T",
        "ctx-tab-close" => "⌘W",
        "ctx-editor-cut" => "⌘X",
        "ctx-editor-copy" => "⌘C",
        "ctx-editor-paste" => "⌘V",
        "ctx-editor-select-all" => "⌘A",
        "ctx-format-bold" => "⌘B",
        "ctx-format-italic" => "⌘I",
        "ctx-sidebar-search" => "⌘⇧F",
        "ctx-sidebar-palette" => "⌘O",
        "ctx-sidebar-daily" => "⌘⇧D",
        "ctx-sidebar-refresh" => "⌘R",
        _ => "",
    }
}

fn note_name(path: &str) -> &str {
    path.rsplit('/')
        .next()
        .unwrap_or(path)
        .trim_end_matches(".md")
}
