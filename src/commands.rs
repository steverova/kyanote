//! Command palette entries and their actions.

use rune::{Icon, Tx};

use crate::format::Format;
use crate::icons;
use crate::state::State;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CommandId {
    NewNote,
    NewTab,
    CloseTab,
    DailyNote,
    SearchVault,
    QuickSwitcher,
    Settings,
    OpenTrash,
    History,
    Bases,
    OpenVault,
    Refresh,
    ToggleMode,
    TogglePanel,
    ToggleTheme,
    Undo,
    Redo,
    Bold,
    Italic,
    Strike,
    Heading1,
    Heading2,
    Heading3,
    BulletList,
    NumberedList,
    TaskList,
    Quote,
    CodeBlock,
    Link,
    Image,
    Table,
    FormatJson,
    EditProperties,
    EditTable,
    GraphLocal,
    GraphGlobal,
    ExportHtml,
    ExportPdf,
    ExportMarkdown,
    SwitchVault,
    RemoveVault,
    ToggleSidebar,
    PinCurrent,
    CopyPath,
    MinimizeWindow,
    MaximizeWindow,
    CloseWindow,
    ToggleWindowControls,
    QuickCapture,
    OpenSplit,
    Reveal,
    Back,
    Forward,
}

pub struct Command {
    pub id: CommandId,
    pub label: String,
    pub icon: &'static Icon,
    pub shortcut: &'static str,
}

impl State {
    pub fn commands(&self) -> Vec<Command> {
        let t = self.t();
        let mut out = vec![
            Command {
                id: CommandId::NewNote,
                label: t.new_note.into(),
                icon: &icons::FILE_PLUS,
                shortcut: "⌘N",
            },
            Command {
                id: CommandId::NewTab,
                label: t.new_tab.into(),
                icon: &icons::TAB,
                shortcut: "⌘T",
            },
            Command {
                id: CommandId::CloseTab,
                label: t.close_tab.into(),
                icon: &icons::CLOSE,
                shortcut: "⌘W",
            },
            Command {
                id: CommandId::DailyNote,
                label: t.daily_note.into(),
                icon: &icons::CALENDAR,
                shortcut: "⌘⇧D",
            },
            Command {
                id: CommandId::SearchVault,
                label: t.search_all.into(),
                icon: &icons::SEARCH,
                shortcut: "⌘⇧F",
            },
            Command {
                id: CommandId::QuickSwitcher,
                label: t.search.into(),
                icon: &icons::SEARCH,
                shortcut: "⌘O",
            },
            Command {
                id: CommandId::Settings,
                label: t.settings.into(),
                icon: &icons::SETTINGS,
                shortcut: "⌘,",
            },
            Command {
                id: CommandId::OpenTrash,
                label: t.trash.into(),
                icon: &icons::TRASH,
                shortcut: "",
            },
            Command {
                id: CommandId::History,
                label: t.history.into(),
                icon: &icons::HISTORY,
                shortcut: "",
            },
            Command {
                id: CommandId::Bases,
                label: t.bases.into(),
                icon: &icons::TABLE,
                shortcut: "",
            },
            Command {
                id: CommandId::OpenVault,
                label: t.open_vault.into(),
                icon: &icons::FOLDER_OPEN,
                shortcut: "",
            },
            Command {
                id: CommandId::Refresh,
                label: t.refresh.into(),
                icon: &icons::REFRESH,
                shortcut: "⌘R",
            },
            Command {
                id: CommandId::ToggleMode,
                label: t.preview.into(),
                icon: &icons::EYE,
                shortcut: "⌘E",
            },
            Command {
                id: CommandId::TogglePanel,
                label: if self.show_panel {
                    t.hide_panel.into()
                } else {
                    t.show_panel.into()
                },
                icon: &icons::PANEL,
                shortcut: "⌘B",
            },
            Command {
                id: CommandId::ToggleTheme,
                label: t.theme.into(),
                icon: &icons::SUN,
                shortcut: "⌘⇧L",
            },
            Command {
                id: CommandId::Undo,
                label: t.undo.into(),
                icon: &icons::UNDO,
                shortcut: "⌘Z",
            },
            Command {
                id: CommandId::Redo,
                label: t.redo.into(),
                icon: &icons::REDO,
                shortcut: "⇧⌘Z",
            },
            Command {
                id: CommandId::Bold,
                label: t.bold.into(),
                icon: &icons::BOLD,
                shortcut: "",
            },
            Command {
                id: CommandId::Italic,
                label: t.italic.into(),
                icon: &icons::ITALIC,
                shortcut: "",
            },
            Command {
                id: CommandId::Strike,
                label: t.strike.into(),
                icon: &icons::STRIKE,
                shortcut: "",
            },
            Command {
                id: CommandId::Heading1,
                label: t.heading1.into(),
                icon: &icons::HEADING_1,
                shortcut: "",
            },
            Command {
                id: CommandId::Heading2,
                label: t.heading2.into(),
                icon: &icons::HEADING_2,
                shortcut: "",
            },
            Command {
                id: CommandId::Heading3,
                label: t.heading3.into(),
                icon: &icons::HEADING_3,
                shortcut: "",
            },
            Command {
                id: CommandId::BulletList,
                label: t.bullet_list.into(),
                icon: &icons::BULLET_LIST,
                shortcut: "",
            },
            Command {
                id: CommandId::NumberedList,
                label: t.numbered_list.into(),
                icon: &icons::NUMBERED_LIST,
                shortcut: "",
            },
            Command {
                id: CommandId::TaskList,
                label: t.task_list.into(),
                icon: &icons::TASK_LIST,
                shortcut: "",
            },
            Command {
                id: CommandId::Quote,
                label: t.quote.into(),
                icon: &icons::QUOTE,
                shortcut: "",
            },
            Command {
                id: CommandId::CodeBlock,
                label: t.code_block.into(),
                icon: &icons::CODE_BLOCK,
                shortcut: "",
            },
            Command {
                id: CommandId::Link,
                label: t.link.into(),
                icon: &icons::LINK,
                shortcut: "",
            },
            Command {
                id: CommandId::Image,
                label: t.image.into(),
                icon: &icons::IMAGE,
                shortcut: "",
            },
            Command {
                id: CommandId::Table,
                label: t.table.into(),
                icon: &icons::TABLE,
                shortcut: "",
            },
            Command {
                id: CommandId::FormatJson,
                label: t.format_json.into(),
                icon: &icons::BRACES,
                shortcut: "⌘⇧J",
            },
            Command {
                id: CommandId::EditProperties,
                label: t.edit_properties.into(),
                icon: &icons::PENCIL,
                shortcut: "",
            },
            Command {
                id: CommandId::EditTable,
                label: t.edit_table.into(),
                icon: &icons::TABLE,
                shortcut: "",
            },
            Command {
                id: CommandId::GraphLocal,
                label: t.graph_local.into(),
                icon: &icons::GRAPH,
                shortcut: "",
            },
            Command {
                id: CommandId::GraphGlobal,
                label: t.graph_global.into(),
                icon: &icons::GLOBE,
                shortcut: "",
            },
            Command {
                id: CommandId::QuickCapture,
                label: t.quick_capture.into(),
                icon: &icons::PLUS,
                shortcut: "",
            },
            Command {
                id: CommandId::OpenSplit,
                label: t.open_side.into(),
                icon: &icons::COLUMNS,
                shortcut: "",
            },
            Command {
                id: CommandId::MinimizeWindow,
                label: t.minimize_window.into(),
                icon: &icons::MINIMIZE,
                shortcut: "",
            },
            Command {
                id: CommandId::MaximizeWindow,
                label: t.maximize_window.into(),
                icon: &icons::MAXIMIZE,
                shortcut: "",
            },
            Command {
                id: CommandId::CloseWindow,
                label: t.close_window.into(),
                icon: &icons::CLOSE,
                shortcut: "",
            },
            Command {
                id: CommandId::ToggleWindowControls,
                label: t.window_controls.into(),
                icon: &icons::WINDOW,
                shortcut: "",
            },
            Command {
                id: CommandId::ExportHtml,
                label: t.export_html.into(),
                icon: &icons::FILE_CODE,
                shortcut: "",
            },
            Command {
                id: CommandId::ExportPdf,
                label: t.export_pdf.into(),
                icon: &icons::FILE_DOWN,
                shortcut: "",
            },
            Command {
                id: CommandId::ExportMarkdown,
                label: t.export_md.into(),
                icon: &icons::FILE_TEXT,
                shortcut: "",
            },
            Command {
                id: CommandId::SwitchVault,
                label: t.switch_vault.into(),
                icon: &icons::SWITCH,
                shortcut: "",
            },
            Command {
                id: CommandId::RemoveVault,
                label: t.remove_vault.into(),
                icon: &icons::TRASH,
                shortcut: "",
            },
            Command {
                id: CommandId::ToggleSidebar,
                label: if self.show_sidebar {
                    t.hide_sidebar.into()
                } else {
                    t.show_sidebar.into()
                },
                icon: &icons::PANEL_LEFT,
                shortcut: "⌘⇧B",
            },
            Command {
                id: CommandId::PinCurrent,
                label: if self
                    .current
                    .as_ref()
                    .is_some_and(|path| self.is_pinned(path))
                {
                    t.unpin.into()
                } else {
                    t.pin.into()
                },
                icon: &icons::PIN,
                shortcut: "",
            },
            Command {
                id: CommandId::CopyPath,
                label: t.copy_path.into(),
                icon: &icons::COPY,
                shortcut: "",
            },
            Command {
                id: CommandId::Reveal,
                label: t.reveal.into(),
                icon: &icons::EXTERNAL,
                shortcut: "",
            },
            Command {
                id: CommandId::Back,
                label: t.back.into(),
                icon: &icons::ARROW_LEFT,
                shortcut: "⌘[",
            },
            Command {
                id: CommandId::Forward,
                label: t.forward.into(),
                icon: &icons::ARROW_RIGHT,
                shortcut: "⌘]",
            },
        ];
        out.retain(|command| match command.id {
            CommandId::ToggleMode
            | CommandId::Undo
            | CommandId::Redo
            | CommandId::Bold
            | CommandId::Italic
            | CommandId::Strike
            | CommandId::Heading1
            | CommandId::Heading2
            | CommandId::Heading3
            | CommandId::BulletList
            | CommandId::NumberedList
            | CommandId::TaskList
            | CommandId::Quote
            | CommandId::CodeBlock
            | CommandId::Link
            | CommandId::Image
            | CommandId::Table
            | CommandId::FormatJson
            | CommandId::EditProperties
            | CommandId::EditTable
            | CommandId::PinCurrent
            | CommandId::CopyPath
            | CommandId::Reveal
            | CommandId::History
            | CommandId::CloseTab => self.current.is_some(),
            _ => true,
        });
        out
    }

    pub fn run_command(&mut self, id: CommandId, tx: &mut Tx) {
        match id {
            CommandId::NewNote | CommandId::NewTab => self.new_note(),
            CommandId::CloseTab => self.close_active_tab(tx),
            CommandId::DailyNote => self.open_daily_note(tx),
            CommandId::SearchVault => self.open_search(),
            CommandId::QuickSwitcher => self.open_switcher(),
            CommandId::Settings => self.open_settings(),
            CommandId::OpenTrash => self.open_trash(),
            CommandId::History => self.open_history(),
            CommandId::Bases => self.open_bases(),
            CommandId::OpenVault => crate::ui::open_folder(tx, self.t().open_vault_title),
            CommandId::Refresh => self.rescan(),
            CommandId::ToggleMode => {
                self.mode = self.mode.toggle();
                self.link_popup = None;
            }
            CommandId::TogglePanel => self.show_panel = !self.show_panel,
            CommandId::ToggleTheme => self.toggle_theme(),
            CommandId::Undo => self.apply_format(Format::Undo, tx),
            CommandId::Redo => self.apply_format(Format::Redo, tx),
            CommandId::Bold => self.apply_format(Format::Bold, tx),
            CommandId::Italic => self.apply_format(Format::Italic, tx),
            CommandId::Strike => self.apply_format(Format::Strike, tx),
            CommandId::Heading1 => self.apply_format(Format::Heading1, tx),
            CommandId::Heading2 => self.apply_format(Format::Heading2, tx),
            CommandId::Heading3 => self.apply_format(Format::Heading3, tx),
            CommandId::BulletList => self.apply_format(Format::BulletList, tx),
            CommandId::NumberedList => self.apply_format(Format::NumberedList, tx),
            CommandId::TaskList => self.apply_format(Format::TaskList, tx),
            CommandId::Quote => self.apply_format(Format::Quote, tx),
            CommandId::CodeBlock => self.open_code_dialog(),
            CommandId::Link => self.open_link_dialog(),
            CommandId::Image => self.open_image_dialog(),
            CommandId::Table => self.apply_format(Format::Table, tx),
            CommandId::FormatJson => self.format_json(tx),
            CommandId::EditProperties => self.open_frontmatter_editor(),
            CommandId::EditTable => self.edit_table_at_cursor(tx),
            CommandId::GraphLocal => self.open_graph(false),
            CommandId::GraphGlobal => self.open_graph(true),
            CommandId::QuickCapture => self.open_quick_capture(),
            CommandId::OpenSplit => {
                if let Some(path) = self.current.clone() {
                    let other = self
                        .notes
                        .iter()
                        .find(|note| note.path != path)
                        .map(|note| note.path.clone());
                    if let Some(other) = other {
                        self.open_split_preview(&other);
                    }
                }
            }
            CommandId::MinimizeWindow => tx.minimize(),
            CommandId::MaximizeWindow => tx.toggle_maximized(),
            CommandId::CloseWindow => tx.close_window(),
            CommandId::ToggleWindowControls => self.toggle_window_controls(),
            CommandId::ExportHtml => self.export_html(tx),
            CommandId::ExportPdf => self.export_pdf(tx),
            CommandId::ExportMarkdown => self.export_markdown(tx),
            CommandId::SwitchVault => self.open_vault_switcher(),
            CommandId::RemoveVault => self.remove_current_vault(),
            CommandId::ToggleSidebar => self.toggle_sidebar(),
            CommandId::PinCurrent => {
                if let Some(path) = self.current.clone() {
                    self.toggle_pin(&path);
                }
            }
            CommandId::CopyPath => {
                if let Some(path) = self.current.clone() {
                    self.copy_path(&path, tx);
                }
            }
            CommandId::Reveal => {
                if let Some(path) = self.current.clone() {
                    self.reveal_path(&path, tx);
                }
            }
            CommandId::Back => self.go_back(tx),
            CommandId::Forward => self.go_forward(tx),
        }
    }
}
