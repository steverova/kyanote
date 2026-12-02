//! Application state and the transitions the UI triggers.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rune::prefs::Prefs;
use rune::{Image, ImageCache, Key, KeyEvent, Live, Mark, MarkRange, TextEdit, TextLine, Tx};

use crate::format::{self, Format};
use crate::i18n::{self, Lang, LangSetting, Strings};
use crate::theme::ACCENT_COUNT;
use crate::vault::{Command, Event, HistoryEntry, NoteMeta, SearchHit, TrashEntry, VaultIo};
use crate::wikilink;

pub const APP_ID: &str = "com.kyanote.app";
#[cfg_attr(test, allow(dead_code))]
const LEGACY_APP_ID: &str = "dev.kyanote.app";

fn open_prefs() -> Prefs {
    #[cfg(test)]
    {
        Prefs::memory()
    }
    #[cfg(not(test))]
    {
        let mut prefs = Prefs::open(APP_ID);
        if prefs.path().is_none_or(|path| !path.exists())
            && let Some(legacy) = Prefs::open(LEGACY_APP_ID).path()
            && let Ok(bytes) = std::fs::read(legacy)
            && let Ok(values) =
                serde_json::from_slice::<BTreeMap<String, serde_json::Value>>(&bytes)
        {
            for (key, value) in values {
                let _ = prefs.set(&key, &value);
            }
        }
        prefs
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Source,
    Hybrid,
    Preview,
}

impl Mode {
    pub fn as_pref(self) -> &'static str {
        match self {
            Mode::Source => "source",
            Mode::Hybrid => "hybrid",
            Mode::Preview => "preview",
        }
    }

    pub fn from_pref(value: &str) -> Mode {
        match value {
            "source" => Mode::Source,
            "hybrid" => Mode::Hybrid,
            _ => Mode::Preview,
        }
    }

    pub fn toggle(self) -> Mode {
        match self {
            Mode::Source => Mode::Hybrid,
            Mode::Hybrid => Mode::Preview,
            Mode::Preview => Mode::Source,
        }
    }
}

/// Which text buffer a toolbar/modal action edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditTarget {
    Source,
    HybridBlock(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageTab {
    File,
    Url,
}

pub struct LinkDialog {
    pub target: EditTarget,
    pub label: TextEdit,
    pub url: TextEdit,
}

pub struct ImageDialog {
    pub target: EditTarget,
    pub tab: ImageTab,
    pub file: Option<PathBuf>,
    pub url: TextEdit,
    pub alt: TextEdit,
}

pub struct CodeDialog {
    pub target: EditTarget,
    pub language: TextEdit,
}

pub struct NoteLinkDialog {
    pub target: EditTarget,
    pub query: TextEdit,
    pub display: TextEdit,
    pub selected: usize,
}

pub struct FindState {
    pub query: TextEdit,
    pub replacement: TextEdit,
    pub matches: Vec<(usize, usize)>,
    pub current: usize,
    pub show_replace: bool,
    pub case_sensitive: bool,
    pub whole_word: bool,
}

struct PendingImage {
    target: EditTarget,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeSetting {
    System,
    Light,
    Dark,
}

impl ThemeSetting {
    pub fn resolve(self, system_dark: bool) -> bool {
        match self {
            ThemeSetting::System => system_dark,
            ThemeSetting::Light => false,
            ThemeSetting::Dark => true,
        }
    }

    pub fn as_pref(self) -> &'static str {
        match self {
            ThemeSetting::System => "system",
            ThemeSetting::Light => "light",
            ThemeSetting::Dark => "dark",
        }
    }

    pub fn from_pref(value: Option<&str>) -> ThemeSetting {
        match value {
            Some("light") => ThemeSetting::Light,
            Some("dark") => ThemeSetting::Dark,
            _ => ThemeSetting::System,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontChoice {
    Sans,
    Mono,
}

impl FontChoice {
    pub fn as_pref(self) -> &'static str {
        match self {
            FontChoice::Sans => "sans",
            FontChoice::Mono => "mono",
        }
    }

    pub fn from_pref(value: Option<&str>) -> FontChoice {
        match value {
            Some("sans") => FontChoice::Sans,
            _ => FontChoice::Mono,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Idle,
    OpeningVault,
    Reloading,
    Notes(usize),
    Saved,
    NoteDeleted,
    Copied,
    Exporting,
    Exported,
    Capturing,
    Captured,
    Replaced(usize),
    Replacing,
    BackingUp,
    BackedUp,
}

/// A row in the flattened file tree. Directories stay in `rows`; visibility depends on which
/// ancestors are expanded.
#[derive(Clone, Debug)]
pub struct Row {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub is_board: bool,
    pub depth: usize,
    pub parent: Option<usize>,
}

pub struct Switcher {
    pub query: TextEdit,
}

pub struct LinkPopup {
    pub start: usize,
    pub query: String,
    pub selected: usize,
}

pub struct PaletteState {
    pub query: TextEdit,
    pub selected: usize,
}

pub struct SearchState {
    pub query: TextEdit,
    pub replace: TextEdit,
    pub confirm_replace: bool,
    pub req: u64,
    pub hits: Vec<SearchHit>,
    pub selected: usize,
    pub loading: bool,
    pub scope: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarView {
    Files,
    Bookmarks,
    Recent,
    Tags,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragTarget {
    Sidebar,
    Panel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BoardKind {
    Card,
    Rect,
    Ellipse,
    Diamond,
    Text,
    Draw,
    Line,
    Arrow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardTool {
    Select,
    Hand,
    Card,
    Rect,
    Ellipse,
    Diamond,
    Text,
    Draw,
    Line,
    Arrow,
    Eraser,
}

fn default_text_size() -> f32 {
    18.0
}

fn default_round() -> bool {
    true
}

fn default_stroke() -> f32 {
    2.0
}

fn default_opacity() -> f32 {
    1.0
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct BoardCard {
    /// Stable identity for UI keys and future references; independent of list order.
    #[serde(default)]
    pub id: u64,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: BoardKind,
    pub color: usize,
    #[serde(default)]
    pub fill: Option<usize>,
    #[serde(default = "default_stroke")]
    pub stroke: f32,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    pub label: String,
    /// Normalized (0..1) points for lines, arrows and freehand strokes.
    #[serde(default)]
    pub points: Vec<[f32; 2]>,
    #[serde(default = "default_text_size")]
    pub text_size: f32,
    /// 0 sans, 1 mono, 2 serif.
    #[serde(default)]
    pub font: u8,
    /// 0 solid, 1 dashed, 2 dotted.
    #[serde(default)]
    pub stroke_style: u8,
    #[serde(default = "default_round")]
    pub round: bool,
    /// 0 left, 1 center, 2 right.
    #[serde(default)]
    pub align: u8,
    /// 0 none, 1 arrow, 2 bar, 3 dot. None picks the kind's default.
    #[serde(default)]
    pub start_head: Option<u8>,
    #[serde(default)]
    pub end_head: Option<u8>,
    #[serde(default)]
    pub locked: bool,
    /// Connected shape id and anchor side (0 top, 1 right, 2 bottom, 3 left).
    #[serde(default)]
    pub start_bind: Option<(u64, u8)>,
    #[serde(default)]
    pub end_bind: Option<(u64, u8)>,
}

/// On-disk board document. Older files are a bare `Vec<BoardCard>` and still load.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct BoardFile {
    #[serde(default = "board_file_version")]
    pub version: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub updated: u64,
    #[serde(default)]
    pub cards: Vec<BoardCard>,
}

fn board_file_version() -> u32 {
    1
}

pub struct SplitPreview {
    pub path: String,
    pub text: String,
    pub live: bool,
}

pub struct ParkedTab {
    pub editor: TextEdit,
    pub mode: Mode,
    pub dirty: bool,
    pub edit_rev: u64,
    pub scroll: f32,
}

#[derive(Clone)]
pub enum MenuTarget {
    Note(String),
    Folder(String),
    Vault,
    Sidebar,
    Actions,
    Selection(String),
    Tag(String),
    Board(String),
    Editor,
}

pub struct ContextMenu {
    pub x: f32,
    pub y: f32,
    pub target: MenuTarget,
}

pub struct RenameDialog {
    pub from: String,
    pub value: TextEdit,
}

pub struct TagRename {
    pub from: String,
    pub value: TextEdit,
}

pub struct NewFolder {
    pub parent: String,
    pub value: TextEdit,
}

pub struct Confirm {
    pub path: String,
}

pub struct NoteInfo {
    pub path: String,
    pub title: String,
    pub words: usize,
    pub size: u64,
    pub modified: String,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
}

pub struct TableEditor {
    pub range: (usize, usize),
    pub header: Vec<TextEdit>,
    pub rows: Vec<Vec<TextEdit>>,
    pub inline: bool,
    pub block: Option<usize>,
}

#[derive(Default)]
pub struct NoteImage {
    pub image: Option<Image>,
    pub error: Option<String>,
    pub ready: bool,
}

pub struct State {
    pub io: VaultIo,
    pub image_cache: Option<ImageCache>,
    pub images: HashMap<String, NoteImage>,
    pub embeds: HashMap<String, String>,
    pub prefs: Prefs,
    pub root: Option<PathBuf>,
    pub notes: Vec<NoteMeta>,
    /// Every folder in the vault (including empty ones), relative to the root.
    pub dirs: Vec<String>,
    pub rows: Vec<Row>,
    pub expanded: HashSet<String>,
    pub current: Option<String>,
    pub editor: TextEdit,
    pub mode: Mode,
    pub loading: bool,
    pub dirty: bool,
    pub external_change: Option<String>,
    pub external_req: u64,
    pub scroll_live: Live<f32>,
    live_line: Option<usize>,
    highlight_due: Option<Instant>,
    save_due: Option<Instant>,
    pub edit_rev: u64,
    pub open_req: u64,
    pub switcher: Option<Switcher>,
    pub link_popup: Option<LinkPopup>,
    pub search: Option<SearchState>,
    pub trash_open: bool,
    pub trash_entries: Vec<TrashEntry>,
    pub history_open: bool,
    pub history_path: String,
    pub history_entries: Vec<HistoryEntry>,
    pub quick_capture: Option<TextEdit>,
    pub quick_capture_shortcut: bool,
    pub pending_relaunch: bool,
    pub split: Option<SplitPreview>,
    pub palette: Option<PaletteState>,
    pub frontmatter_editor: Option<TextEdit>,
    pub link_dialog: Option<LinkDialog>,
    pub image_dialog: Option<ImageDialog>,
    pub code_dialog: Option<CodeDialog>,
    pub note_link_dialog: Option<NoteLinkDialog>,
    pub find: Option<FindState>,
    pending_image: Option<PendingImage>,
    pub hybrid_active: Option<usize>,
    pub hybrid_edit: TextEdit,
    pub hybrid_carets: HashMap<usize, usize>,
    pub hybrid_range: (usize, usize),
    pub table_editor: Option<TableEditor>,
    pub graph_open: bool,
    pub graph_global: bool,
    pub graph_focus: Option<String>,
    pub graph_query: TextEdit,
    pub vault_switcher: bool,
    pub vault_menu: bool,
    pub board_enabled: bool,
    pub board_open: bool,
    pub board_file: String,
    pub board_files: Vec<String>,
    pub board_cards: Vec<BoardCard>,
    pub board_next_id: u64,
    pub board_drag: Vec<(usize, f32, f32)>,
    pub board_selected: Option<usize>,
    pub board_extra_selected: Vec<usize>,
    pub board_marquee: Option<[f32; 4]>,
    pub board_tool: BoardTool,
    pub board_color: usize,
    pub board_fill: Option<usize>,
    pub board_width: f32,
    pub board_font: u8,
    pub board_style: u8,
    pub board_round: bool,
    pub board_start_head: u8,
    pub board_end_head: u8,
    pub board_props_open: bool,
    pub board_pan: [f32; 2],
    pub board_pan_start: Option<[f32; 2]>,
    pub board_zoom: f32,
    pub board_draft: Option<BoardCard>,
    pub board_resize: Option<(usize, u8, f32, f32, f32, f32)>,
    pub board_space: bool,
    pub board_stroke: Option<Vec<[f32; 2]>>,
    pub board_text_edit: Option<(usize, TextEdit)>,
    pub board_drag_moved: bool,
    pub board_resize_moved: bool,
    pub board_point_drag: Option<(usize, usize, [f32; 2])>,
    pub board_clipboard: Vec<BoardCard>,
    pub board_grid: bool,
    pub board_tool_lock: bool,
    pub board_history: Vec<Vec<BoardCard>>,
    pub board_future: Vec<Vec<BoardCard>>,
    pub frontmatter_range: Option<(usize, usize)>,
    pub history_back: Vec<String>,
    pub history_forward: Vec<String>,
    pub navigating: bool,
    pub settings_open: bool,
    pub settings_tab: u8,
    pub lang_setting: LangSetting,
    pub lang: Lang,
    pub theme_setting: ThemeSetting,
    pub accent: usize,
    pub editor_font: FontChoice,
    pub editor_font_name: Option<String>,
    pub font_applied: bool,
    pub system_fonts: Vec<(String, bool)>,
    pub font_picker: bool,
    pub font_query: TextEdit,
    pub editor_size: f32,
    pub ui_scale: f32,
    pub line_numbers: bool,
    pub live_source: bool,
    pub auto_backups: bool,
    pub last_backup: Option<(String, usize)>,
    /// The gutter when line numbers and wrapping are both on: one row per visual line, with
    /// blanks under wrapped continuations so the next number stays on its source line.
    pub gutter_text: String,
    gutter_ys: Vec<Option<f32>>,
    gutter_baseline: Option<f32>,
    gutter_pending: usize,
    gutter_queued: bool,
    gutter_gen: u64,
    gutter_dirty: bool,
    gutter_size: Option<(f32, f32)>,
    pub copied_code: Option<usize>,
    pub copied_at: Option<Instant>,
    pub window_controls_inside: bool,
    pub wrap_lines: bool,
    pub readable_width: bool,
    pub zoom_accum: f32,
    pub recent: Vec<String>,
    pub status: Status,
    pub error: Option<String>,
    pub confirm: Option<Confirm>,
    pub new_folder: Option<NewFolder>,
    pub note_info: Option<NoteInfo>,
    pub menu: Option<ContextMenu>,
    pub rename: Option<RenameDialog>,
    pub rename_folder: Option<RenameDialog>,
    pub rename_board: Option<RenameDialog>,
    pub tag_rename: Option<TagRename>,
    pub tabs: Vec<String>,
    pub active_tab: usize,
    pub parked: HashMap<String, ParkedTab>,
    pub pinned: HashSet<String>,
    pub icon_colors: HashMap<String, usize>,
    pub new_tab_pending: bool,
    pub sidebar_w: f32,
    pub panel_w: f32,
    pub sidebar_view: SidebarView,
    pub tree_focus: bool,
    pub tree_cursor: Option<String>,
    pub bases_open: bool,
    pub bases_query: TextEdit,
    pub recent_notes: Vec<String>,
    pub last_note: Option<String>,
    pub start_note: Option<String>,
    pub start_board: Option<String>,
    pub pending_anchor: Option<String>,
    pub pending_open: Option<PathBuf>,
    pub demo: bool,
    pub show_panel: bool,
    pub show_sidebar: bool,
    pub drop_hover: bool,
    pub drag: Option<(DragTarget, f32)>,
    pub system_dark: std::cell::Cell<bool>,
    pub viewport: std::cell::Cell<(f32, f32)>,
}

fn rich_editor(text: impl Into<String>) -> TextEdit {
    TextEdit::new(text).rich().allow_color(true)
}

pub fn quick_capture_shortcut_enabled() -> bool {
    let prefs = open_prefs();
    prefs.get::<bool>("quick_capture_shortcut").unwrap_or(false)
}

pub fn init() -> State {
    let prefs = open_prefs();

    let lang_setting = LangSetting::from_pref(prefs.get::<String>("language").as_deref());
    let theme_setting = ThemeSetting::from_pref(prefs.get::<String>("theme").as_deref());
    let accent = prefs
        .get::<usize>("accent")
        .unwrap_or(0)
        .min(ACCENT_COUNT - 1);
    let editor_font = FontChoice::from_pref(prefs.get::<String>("editor_font").as_deref());
    let editor_font_name = prefs
        .get::<String>("editor_font_name")
        .filter(|name| !name.trim().is_empty());
    let line_numbers = prefs.get::<bool>("line_numbers").unwrap_or(true);
    let live_source = prefs.get::<bool>("live_source").unwrap_or(true);
    let auto_backups = prefs.get::<bool>("auto_backups").unwrap_or(true);
    let wrap_lines = prefs.get::<bool>("wrap_lines").unwrap_or(!line_numbers);
    let readable_width = prefs.get::<bool>("readable_width").unwrap_or(true);
    let window_controls_inside = prefs.get::<bool>("window_controls_inside").unwrap_or(true);
    let mode = prefs
        .get::<String>("mode")
        .as_deref()
        .map(Mode::from_pref)
        .unwrap_or(if line_numbers {
            Mode::Source
        } else {
            Mode::Preview
        });
    let editor_size = prefs
        .get::<f32>("editor_size")
        .unwrap_or(15.0)
        .clamp(10.0, 28.0)
        .round();
    let ui_scale = prefs.get::<f32>("ui_scale").unwrap_or(1.0);
    crate::ui::type_::set_scale(ui_scale);
    let ui_scale = crate::ui::type_::scale();
    let recent = prefs.get::<Vec<String>>("recent").unwrap_or_default();
    let recent_notes = prefs.get::<Vec<String>>("recent_notes").unwrap_or_default();
    let board_enabled = prefs.get::<bool>("board_enabled").unwrap_or(false);
    let board_file = prefs
        .get::<String>("board_file")
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "Boards/board.excalidraw".into());
    let quick_capture_shortcut = prefs.get::<bool>("quick_capture_shortcut").unwrap_or(false);
    let last = prefs
        .get::<String>("last_vault")
        .filter(|p| Path::new(p).is_dir())
        .map(PathBuf::from);
    let (mut cli_vault, start_note) = match cli_target() {
        Some((root, note)) => (Some(root), Some(note)),
        None => (None, None),
    };
    let start_board = cli_board_target().map(|(vault, board)| {
        if cli_vault.is_none() {
            cli_vault = Some(vault);
        }
        board
    });
    let last_note = prefs.get::<String>("last_note");
    let sidebar_w = prefs
        .get::<f32>("sidebar_w")
        .unwrap_or(248.0)
        .clamp(180.0, 420.0);
    let show_panel = prefs.get::<bool>("show_panel").unwrap_or(true);
    let show_sidebar = prefs.get::<bool>("show_sidebar").unwrap_or(true);
    let panel_w = prefs
        .get::<f32>("panel_w")
        .unwrap_or(250.0)
        .clamp(190.0, 420.0);

    State {
        io: VaultIo::new(),
        image_cache: None,
        images: HashMap::new(),
        embeds: HashMap::new(),
        prefs,
        root: None,
        notes: Vec::new(),
        dirs: Vec::new(),
        rows: Vec::new(),
        expanded: HashSet::new(),
        current: None,
        editor: rich_editor(""),
        mode,
        loading: false,
        dirty: false,
        external_change: None,
        external_req: 0,
        scroll_live: Live::new(0.0),
        live_line: None,
        highlight_due: None,
        save_due: None,
        edit_rev: 0,
        open_req: 0,
        switcher: None,
        link_popup: None,
        search: None,
        trash_open: false,
        trash_entries: Vec::new(),
        history_open: false,
        history_path: String::new(),
        history_entries: Vec::new(),
        quick_capture: None,
        quick_capture_shortcut,
        pending_relaunch: false,
        split: None,
        palette: None,
        frontmatter_editor: None,
        frontmatter_range: None,
        link_dialog: None,
        image_dialog: None,
        code_dialog: None,
        note_link_dialog: None,
        find: None,
        pending_image: None,
        hybrid_active: None,
        hybrid_edit: rich_editor(""),
        hybrid_carets: HashMap::new(),
        hybrid_range: (0, 0),
        table_editor: None,
        graph_open: false,
        graph_global: false,
        graph_focus: None,
        graph_query: TextEdit::new(""),
        vault_switcher: false,
        vault_menu: false,
        board_enabled,
        board_open: false,
        board_file,
        board_files: Vec::new(),
        board_next_id: 3,
        board_cards: vec![
            BoardCard {
                id: 1,
                x: 56.0,
                y: 56.0,
                w: 190.0,
                h: 108.0,
                kind: BoardKind::Card,
                color: 0,
                fill: Some(0),
                stroke: 2.0,
                opacity: 1.0,
                label: "Idea".into(),
                points: Vec::new(),
                text_size: 18.0,
                font: 0,
                stroke_style: 0,
                round: true,
                align: 0,
                start_head: None,
                end_head: None,
                locked: false,
                start_bind: None,
                end_bind: None,
            },
            BoardCard {
                id: 2,
                x: 280.0,
                y: 56.0,
                w: 190.0,
                h: 108.0,
                kind: BoardKind::Card,
                color: 0,
                fill: Some(0),
                stroke: 2.0,
                opacity: 1.0,
                label: "Tarea".into(),
                points: Vec::new(),
                text_size: 18.0,
                font: 0,
                stroke_style: 0,
                round: true,
                align: 0,
                start_head: None,
                end_head: None,
                locked: false,
                start_bind: None,
                end_bind: None,
            },
        ],
        board_drag: Vec::new(),
        board_selected: None,
        board_extra_selected: Vec::new(),
        board_marquee: None,
        board_tool: BoardTool::Select,
        board_color: 0,
        board_fill: Some(0),
        board_width: 2.0,
        board_font: 0,
        board_style: 0,
        board_round: true,
        board_start_head: 0,
        board_end_head: 1,
        board_props_open: false,
        board_pan: [0.0, 0.0],
        board_pan_start: None,
        board_zoom: 1.0,
        board_draft: None,
        board_resize: None,
        board_space: false,
        board_stroke: None,
        board_text_edit: None,
        board_drag_moved: false,
        board_resize_moved: false,
        board_point_drag: None,
        board_clipboard: Vec::new(),
        board_grid: true,
        board_tool_lock: false,
        board_history: Vec::new(),
        board_future: Vec::new(),
        history_back: Vec::new(),
        history_forward: Vec::new(),
        navigating: false,
        settings_open: false,
        settings_tab: 0,
        lang_setting,
        lang: lang_setting.resolve(),
        theme_setting,
        accent,
        editor_font,
        editor_font_name,
        font_applied: false,
        system_fonts: Vec::new(),
        font_picker: false,
        font_query: TextEdit::new(""),
        editor_size,
        ui_scale,
        line_numbers,
        live_source,
        auto_backups,
        last_backup: None,
        gutter_text: String::new(),
        gutter_ys: Vec::new(),
        gutter_baseline: None,
        gutter_pending: 0,
        gutter_queued: false,
        gutter_gen: 0,
        gutter_dirty: line_numbers && wrap_lines,
        gutter_size: None,
        copied_code: None,
        copied_at: None,
        window_controls_inside,
        wrap_lines,
        readable_width,
        zoom_accum: 0.0,
        recent,
        status: Status::Idle,
        error: None,
        confirm: None,
        new_folder: None,
        note_info: None,
        menu: None,
        rename: None,
        rename_folder: None,
        rename_board: None,
        tag_rename: None,
        tabs: Vec::new(),
        active_tab: 0,
        parked: HashMap::new(),
        pinned: HashSet::new(),
        icon_colors: HashMap::new(),
        new_tab_pending: false,
        sidebar_w,
        panel_w,
        sidebar_view: SidebarView::Files,
        tree_focus: false,
        tree_cursor: None,
        bases_open: false,
        bases_query: TextEdit::new(""),
        recent_notes,
        last_note,
        start_note,
        start_board,
        pending_anchor: None,
        pending_open: cli_vault.or(last),
        demo: false,
        show_panel,
        show_sidebar,
        drop_hover: false,
        drag: None,
        system_dark: std::cell::Cell::new(false),
        viewport: std::cell::Cell::new((1180.0, 760.0)),
    }
}

pub fn setup(s: &mut State, wake: rune::Waker) {
    s.image_cache = Some(ImageCache::new(wake.clone()));
    s.io.spawn(wake);
    if !s.demo
        && let Some(root) = s.pending_open.take()
    {
        s.status = Status::OpeningVault;
        s.io.send(Command::OpenVault(root));
    }
}

pub fn poll(s: &mut State, _t: f64, tx: &mut Tx) -> bool {
    if !s.font_applied {
        s.apply_font(tx);
        s.font_applied = true;
    }
    let mut changed = false;
    let mut events = Vec::new();
    while let Some(event) = s.io.try_recv() {
        events.push(event);
    }
    for event in events {
        s.apply(event, tx);
        changed = true;
    }
    for entry in s.images.values_mut() {
        if let Some(image) = &entry.image {
            let ready = image.is_ready();
            if ready != entry.ready {
                entry.ready = ready;
                changed = true;
            }
        }
    }
    changed |= s.expire_copy_feedback(Instant::now());
    if let Some(due) = s.save_due
        && Instant::now() >= due
    {
        s.flush_save();
        changed = true;
    }
    if let Some(due) = s.highlight_due
        && Instant::now() >= due
    {
        s.highlight_due = None;
        s.highlight_editor();
        s.request_images();
        s.request_embeds();
        changed = true;
    }
    if s.gutter_dirty
        && s.line_numbers
        && s.wrap_lines
        && s.mode == Mode::Source
        && s.current.is_some()
    {
        s.refresh_gutter(tx);
        changed = true;
    }
    if s.pending_relaunch {
        s.pending_relaunch = false;
        tx.relaunch();
        changed = true;
    }
    changed
}

pub fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if s.link_dialog.is_some()
        || s.image_dialog.is_some()
        || s.code_dialog.is_some()
        || s.note_link_dialog.is_some()
    {
        if ev.key == Key::Escape {
            s.link_dialog = None;
            s.image_dialog = None;
            s.code_dialog = None;
            s.note_link_dialog = None;
            return true;
        }
        return false;
    }
    if s.find.is_some() && ev.key == Key::Escape {
        s.find = None;
        return true;
    }
    if s.trash_open && ev.key == Key::Escape {
        s.close_trash();
        return true;
    }
    if s.history_open && ev.key == Key::Escape {
        s.close_history();
        return true;
    }
    if s.bases_open && ev.key == Key::Escape {
        s.close_bases();
        return true;
    }
    if s.table_editor.is_some() && ev.key == Key::Escape {
        if s.table_editor.as_ref().is_some_and(|editor| editor.inline) {
            s.sync_inline_table();
        }
        s.table_editor = None;
        return true;
    }
    if s.tree_focus {
        match ev.key {
            Key::Up => {
                s.tree_move(-1, tx);
                return true;
            }
            Key::Down => {
                s.tree_move(1, tx);
                return true;
            }
            Key::Left => {
                s.tree_collapse(tx);
                return true;
            }
            Key::Right => {
                s.tree_expand(tx);
                return true;
            }
            Key::Enter => {
                s.tree_enter(tx);
                return true;
            }
            Key::Escape => {
                s.tree_focus = false;
                tx.focus("editor", false);
                return true;
            }
            _ => {}
        }
    }
    if s.rename.is_some()
        || s.rename_board.is_some()
        || s.confirm.is_some()
        || s.new_folder.is_some()
        || s.tag_rename.is_some()
    {
        if ev.key == Key::Escape {
            s.rename = None;
            s.rename_board = None;
            s.tag_rename = None;
            s.confirm = None;
            s.new_folder = None;
            s.font_picker = false;
            s.frontmatter_editor = None;
            s.table_editor = None;
            s.hybrid_active = None;
            return true;
        }
        return false;
    }
    if s.board_open {
        if s.board_text_edit.is_some() {
            if ev.key == Key::Escape {
                s.commit_board_text();
                return true;
            }
            return false;
        }
        if ev.key == Key::Escape {
            if s.board_tool != BoardTool::Select
                || s.board_selected.is_some()
                || !s.board_extra_selected.is_empty()
                || s.board_stroke.is_some()
            {
                s.board_tool = BoardTool::Select;
                s.board_clear_selection();
                s.board_stroke = None;
                s.board_marquee = None;
                s.board_point_drag = None;
                return true;
            }
            s.close_board();
            return true;
        }
        if ev.key == Key::Text(" ".into()) {
            s.board_space = true;
            return false;
        }
        if ev.key == Key::Enter
            && let Some(index) = s.board_selected
            && let Some(card) = s.board_cards.get(index)
            && matches!(card.kind, BoardKind::Card | BoardKind::Text)
            && !card.locked
        {
            s.board_snapshot();
            s.start_board_text(index);
            tx.focus_when_shown("board-text-input", false);
            return true;
        }
        if !ev.mods.cmd
            && !ev.mods.ctrl
            && !ev.mods.alt
            && let Key::Text(text) = &ev.key
        {
            let tool = match text.to_ascii_lowercase().as_str() {
                "v" | "1" => Some(BoardTool::Select),
                "h" => Some(BoardTool::Hand),
                "r" | "2" => Some(BoardTool::Rect),
                "d" | "3" => Some(BoardTool::Diamond),
                "o" | "4" => Some(BoardTool::Ellipse),
                "a" | "5" => Some(BoardTool::Arrow),
                "l" | "6" => Some(BoardTool::Line),
                "p" | "7" => Some(BoardTool::Draw),
                "t" | "8" => Some(BoardTool::Text),
                "n" | "9" => Some(BoardTool::Card),
                "e" | "0" => Some(BoardTool::Eraser),
                _ => None,
            };
            if let Some(tool) = tool {
                s.set_board_tool(tool);
                return true;
            }
            if text.eq_ignore_ascii_case("q") {
                s.toggle_board_tool_lock();
                return true;
            }
        }
        if ev.is_command('a') {
            s.board_select_all();
            return true;
        }
        if ev.is_command('d') {
            s.duplicate_board_selected();
            return true;
        }
        if ev.is_command('c') {
            s.copy_board_selected();
            return true;
        }
        if ev.is_command('v') {
            s.paste_board();
            return true;
        }
        if ev.is_command('l') && ev.mods.shift {
            s.toggle_board_lock();
            return true;
        }
        if ev.is_command('0') {
            s.board_zoom_reset();
            return true;
        }
        if (ev.is_command('+') || ev.is_command('='))
            || (ev.mods.cmd && matches!(&ev.key, Key::Text(t) if t == "+" || t == "="))
        {
            s.board_zoom_by(1.2);
            return true;
        }
        if ev.is_command('-') || (ev.mods.cmd && matches!(&ev.key, Key::Text(t) if t == "-")) {
            s.board_zoom_by(0.8);
            return true;
        }
        if (ev.is_command('\'') || (ev.mods.cmd && matches!(&ev.key, Key::Text(t) if t == "'")))
            && !ev.mods.shift
        {
            s.toggle_board_grid();
            return true;
        }
        if ev.mods.shift && matches!(&ev.key, Key::Text(t) if t == "!" || t == "1") {
            s.board_zoom_fit(false);
            return true;
        }
        if ev.mods.shift && matches!(&ev.key, Key::Text(t) if t == "@" || t == "2") {
            s.board_zoom_fit(true);
            return true;
        }
        if ev.key == Key::Tab {
            s.cycle_board_kind();
            return true;
        }
        if ev.key == Key::Delete || ev.key == Key::Backspace {
            s.delete_board_selected();
            return true;
        }
        if ev.is_command('z') {
            if ev.mods.shift {
                s.board_redo();
            } else {
                s.board_undo();
            }
            return true;
        }
        if ev.is_command('y') {
            s.board_redo();
            return true;
        }
    }
    if ev.is_command('t') {
        s.new_note();
        return true;
    }
    if ev.is_command('w') {
        s.close_active_tab(tx);
        return true;
    }
    if ev.is_command('p') {
        s.open_palette();
        return true;
    }
    if ev.is_command('d') && ev.mods.shift {
        s.open_daily_note(tx);
        return true;
    }
    if ev.is_command('[') || (ev.key == Key::Left && ev.mods.alt) {
        s.go_back(tx);
        return true;
    }
    if ev.is_command(']') || (ev.key == Key::Right && ev.mods.alt) {
        s.go_forward(tx);
        return true;
    }
    if ev.is_command('j') && ev.mods.shift {
        s.format_json(tx);
        return true;
    }
    if ev.is_command('f') && ev.mods.shift {
        s.open_search();
        return true;
    }
    if ev.is_command('f') {
        s.open_find(tx);
        return true;
    }
    if ev.is_command('o') {
        s.open_switcher();
        return true;
    }
    if ev.is_command('n') {
        s.new_note();
        return true;
    }
    if ev.is_command('s') {
        s.save_now();
        return true;
    }
    if ev.is_command('e') && ev.mods.shift {
        s.focus_tree(tx);
        return true;
    }
    if ev.is_command('e') {
        s.set_mode(s.mode.toggle());
        return true;
    }
    if ev.is_command('b') && ev.mods.shift {
        s.toggle_sidebar();
        return true;
    }
    if ev.is_command('b') {
        s.toggle_panel();
        return true;
    }
    if ev.is_command('r') {
        s.rescan();
        return true;
    }
    if ev.is_command(',') {
        s.open_settings();
        return true;
    }
    match ev.key {
        Key::Escape if s.switcher.is_some() || s.settings_open || s.search.is_some() => {
            s.switcher = None;
            s.settings_open = false;
            s.search = None;
            s.palette = None;
            s.vault_switcher = false;
            s.vault_menu = false;
            return true;
        }
        _ => {}
    }
    let _ = tx;
    false
}

impl State {
    pub fn t(&self) -> &'static Strings {
        i18n::strings(self.lang)
    }

    pub fn dark(&self, system_dark: bool) -> bool {
        self.theme_setting.resolve(system_dark)
    }

    pub fn status_text(&self) -> String {
        let t = self.t();
        match self.status {
            Status::Idle => String::new(),
            Status::OpeningVault => t.opening_vault.into(),
            Status::Reloading => t.rereading_vault.into(),
            Status::Notes(n) => format!("{n} {}", t.notes),
            Status::Saved => t.saved.into(),
            Status::NoteDeleted => t.note_deleted.into(),
            Status::Copied => t.copied.into(),
            Status::Exporting => t.exporting.into(),
            Status::Exported => t.exported.into(),
            Status::Capturing => t.capturing.into(),
            Status::Captured => t.captured.into(),
            Status::Replaced(n) => format!("{n} · {}", t.replaced),
            Status::Replacing => t.replacing.into(),
            Status::BackingUp => t.backing_up.into(),
            Status::BackedUp => t.backed_up.into(),
        }
    }

    pub fn set_language(&mut self, setting: LangSetting) {
        self.lang_setting = setting;
        self.lang = setting.resolve();
        let _ = self.prefs.set("language", setting.as_pref());
    }

    pub fn set_theme(&mut self, setting: ThemeSetting) {
        self.theme_setting = setting;
        let _ = self.prefs.set("theme", setting.as_pref());
        self.highlight_editor();
    }

    pub fn toggle_panel(&mut self) {
        self.show_panel = !self.show_panel;
        let _ = self.prefs.set("show_panel", &self.show_panel);
    }

    pub fn toggle_sidebar(&mut self) {
        self.show_sidebar = !self.show_sidebar;
        let _ = self.prefs.set("show_sidebar", &self.show_sidebar);
    }

    pub fn toggle_theme(&mut self) {
        let dark = self.dark(self.system_dark.get());
        self.set_theme(if dark {
            ThemeSetting::Light
        } else {
            ThemeSetting::Dark
        });
    }

    pub fn set_accent(&mut self, index: usize) {
        self.accent = index.min(ACCENT_COUNT - 1);
        let _ = self.prefs.set("accent", &self.accent);
    }

    pub fn set_editor_font(&mut self, font: FontChoice) {
        self.editor_font = font;
        self.editor_font_name = None;
        self.font_picker = false;
        self.font_applied = false;
        let _ = self.prefs.set("editor_font", font.as_pref());
        let _ = self.prefs.remove("editor_font_name");
    }

    pub fn apply_font(&self, tx: &mut Tx) {
        let name = self
            .editor_font_name
            .clone()
            .unwrap_or_else(|| "Inter".into());
        tx.set_font_families(name, "ui-monospace");
    }

    pub fn open_font_picker(&mut self) {
        if self.system_fonts.is_empty() {
            let mut fonts: Vec<(String, bool)> = rune::text::installed_families()
                .iter()
                .map(|family| (family.name().to_string(), family.monospace()))
                .collect();
            fonts.sort_by_key(|(name, _)| name.to_lowercase());
            self.system_fonts = fonts;
        }
        self.font_query = TextEdit::new("");
        self.font_picker = true;
    }

    pub fn choose_system_font(&mut self, name: String) {
        self.editor_font_name = Some(name.clone());
        self.font_picker = false;
        self.font_applied = false;
        let _ = self.prefs.set("editor_font_name", &name);
    }

    pub fn filtered_fonts(&self) -> Vec<&(String, bool)> {
        let query = self.font_query.text.trim().to_lowercase();
        self.system_fonts
            .iter()
            .filter(|(name, _)| query.is_empty() || name.to_lowercase().contains(&query))
            .take(200)
            .collect()
    }

    pub fn font_label(&self) -> String {
        self.editor_font_name
            .clone()
            .unwrap_or_else(|| match self.editor_font {
                FontChoice::Sans => self.t().font_sans.to_string(),
                FontChoice::Mono => self.t().font_mono.to_string(),
            })
    }

    pub fn bump_editor_size(&mut self, delta: f32) {
        self.editor_size = (self.editor_size + delta).clamp(10.0, 28.0);
        let _ = self.prefs.set("editor_size", &self.editor_size);
    }

    pub fn bump_ui_scale(&mut self, delta: f32) {
        self.ui_scale = (self.ui_scale + delta).clamp(crate::ui::type_::MIN, crate::ui::type_::MAX);
        crate::ui::type_::set_scale(self.ui_scale);
        self.ui_scale = crate::ui::type_::scale();
        let _ = self.prefs.set("ui_scale", &self.ui_scale);
    }

    pub fn mark_code_copied(&mut self, index: usize) {
        self.copied_code = Some(index);
        self.copied_at = Some(Instant::now());
    }

    pub(crate) fn expire_copy_feedback(&mut self, now: Instant) -> bool {
        if self
            .copied_at
            .is_some_and(|at| now.duration_since(at) >= Duration::from_millis(1400))
        {
            self.copied_code = None;
            self.copied_at = None;
            return true;
        }
        false
    }

    pub fn toggle_window_controls(&mut self) {
        self.window_controls_inside = !self.window_controls_inside;
        let _ = self
            .prefs
            .set("window_controls_inside", &self.window_controls_inside);
    }

    pub fn toggle_line_numbers(&mut self) {
        self.line_numbers = !self.line_numbers;
        if self.line_numbers {
            // Numbers are drawn in the source gutter; sitting in Preview would look like the
            // setting did nothing.
            self.set_mode(Mode::Source);
        }
        self.invalidate_gutter();
        let _ = self.prefs.set("line_numbers", &self.line_numbers);
    }

    pub fn toggle_wrap_lines(&mut self) {
        self.wrap_lines = !self.wrap_lines;
        self.invalidate_gutter();
        let _ = self.prefs.set("wrap_lines", &self.wrap_lines);
    }

    pub fn toggle_live_source(&mut self) {
        self.live_source = !self.live_source;
        self.live_line = None;
        self.highlight_editor();
        let _ = self.prefs.set("live_source", &self.live_source);
    }

    pub fn toggle_auto_backups(&mut self) {
        self.auto_backups = !self.auto_backups;
        let _ = self.prefs.set("auto_backups", &self.auto_backups);
        if self.auto_backups && self.root.is_some() {
            self.io.send(Command::BackupVault);
        }
    }

    /// Forget the wrapped gutter after the editor text or its layout changes. The next view
    /// draws plain numbers until the runtime reports the new visual lines.
    pub fn invalidate_gutter(&mut self) {
        self.gutter_text.clear();
        self.gutter_gen = self.gutter_gen.wrapping_add(1);
        self.gutter_queued = false;
        self.gutter_pending = 0;
        self.gutter_dirty = self.line_numbers && self.wrap_lines;
    }

    /// The editor field's size, from its `on_layout` handler. Wrapping depends on its width and
    /// the gutter on its height, so a new size re-reads every visual line.
    pub fn gutter_layout(&mut self, size: (f32, f32), tx: &mut Tx) -> bool {
        if self.gutter_size != Some(size) {
            self.gutter_size = Some(size);
            if self.line_numbers && self.wrap_lines {
                self.refresh_gutter(tx);
                return true;
            }
        } else if self.gutter_dirty && self.line_numbers && self.wrap_lines {
            self.refresh_gutter(tx);
            return true;
        }
        false
    }

    /// Ask the runtime for the `y` of every source line, so the gutter can leave a blank row
    /// under each soft wrap. Only meaningful with both line numbers and wrapping on.
    pub fn refresh_gutter(&mut self, tx: &mut Tx) {
        if !self.line_numbers || !self.wrap_lines || self.gutter_queued {
            return;
        }
        self.gutter_dirty = false;
        self.gutter_queued = true;
        self.gutter_baseline = None;
        self.gutter_gen = self.gutter_gen.wrapping_add(1);
        let generation = self.gutter_gen;
        let mut starts = Vec::new();
        starts.push(0usize);
        for (byte, ch) in self.editor.text.bytes().enumerate() {
            if ch == b'\n' {
                starts.push(byte + 1);
            }
        }
        self.gutter_pending = starts.len();
        self.gutter_ys = vec![None; starts.len()];
        for (index, byte) in starts.into_iter().enumerate() {
            tx.text_line("editor", byte, move |s: &mut State, line, _| {
                if s.gutter_gen == generation {
                    s.gutter_line(index, line);
                }
            });
        }
    }

    fn gutter_line(&mut self, index: usize, line: Option<TextLine>) {
        if !self.gutter_queued {
            return;
        }
        if let Some(line) = line {
            if index == 0 {
                self.gutter_baseline = Some(line.rect[1]);
            }
            if let Some(y) = self.gutter_ys.get_mut(index) {
                *y = Some(line.rect[1]);
            }
        }
        self.gutter_pending = self.gutter_pending.saturating_sub(1);
        if self.gutter_pending == 0 {
            self.gutter_queued = false;
            self.build_gutter();
        }
    }

    fn build_gutter(&mut self) {
        let Some(baseline) = self.gutter_baseline else {
            // No field yet: try again on the next frame.
            self.gutter_dirty = true;
            return;
        };
        let line_h = (self.editor_size * 1.58).round().max(1.0);
        let mut rows: Vec<Option<usize>> = Vec::new();
        for (index, y) in self.gutter_ys.iter().enumerate() {
            let Some(y) = *y else { continue };
            let row = (((y - baseline) / line_h).round().max(0.0)) as usize;
            if row >= rows.len() {
                rows.resize(row + 1, None);
            }
            rows[row] = Some(index + 1);
        }
        let digits = self.gutter_ys.len().to_string().len();
        let mut text = String::new();
        for (row, number) in rows.iter().enumerate() {
            if row > 0 {
                text.push('\n');
            }
            if let Some(number) = number {
                text.push_str(&format!("{number:>digits$}"));
            }
        }
        self.gutter_text = text;
    }

    pub fn toggle_readable_width(&mut self) {
        self.readable_width = !self.readable_width;
        let _ = self.prefs.set("readable_width", &self.readable_width);
    }

    /// Font size from a wheel gesture: accumulate small trackpad deltas so one step is one
    /// deliberate gesture, not every event.
    pub fn zoom_by_wheel(&mut self, dy: f32, precise: bool) {
        self.zoom_accum += dy;
        let step = if precise { 24.0 } else { 1.0 };
        if self.zoom_accum.abs() >= step {
            let delta = if self.zoom_accum > 0.0 { -1.0 } else { 1.0 };
            self.bump_editor_size(delta);
            self.zoom_accum = 0.0;
        }
    }

    pub fn open_settings(&mut self) {
        self.switcher = None;
        self.settings_open = true;
    }

    pub fn open_vault_switcher(&mut self) {
        self.vault_switcher = true;
        self.vault_menu = false;
        self.menu = None;
        self.switcher = None;
        self.search = None;
        self.palette = None;
    }

    pub fn toggle_board(&mut self) {
        self.board_enabled = !self.board_enabled;
        if !self.board_enabled {
            self.close_board();
        }
        let _ = self.prefs.set("board_enabled", &self.board_enabled);
    }

    fn board_path(&self) -> Option<PathBuf> {
        self.root.as_ref().map(|root| root.join(&self.board_file))
    }

    /// Create a new board file next to the current note and make it current.
    pub fn new_board_file(&mut self) {
        let folder = self.note_dir();
        self.new_board_in(&folder);
    }

    /// Create a new board file in `folder` (empty for the vault root).
    pub fn new_board_in(&mut self, folder: &str) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let parent = folder.trim_matches('/');
        let base = if parent.is_empty() {
            String::new()
        } else {
            format!("{parent}/")
        };
        let mut index = 1;
        let name = loop {
            let candidate = if index == 1 {
                format!("{base}Board.excalidraw")
            } else {
                format!("{base}Board {index}.excalidraw")
            };
            if !root.join(&candidate).exists() {
                break candidate;
            }
            index += 1;
        };
        self.board_file = name;
        if !self.board_files.contains(&self.board_file) {
            self.board_files.push(self.board_file.clone());
            self.board_files.sort_by_key(|name| name.to_lowercase());
            let file = self.board_file.clone();
            self.expand_parents(&file);
            self.rebuild_rows();
        }
        let _ = self.prefs.set("board_file", &self.board_file);
        self.new_board();
        self.board_save();
    }

    pub fn new_board(&mut self) {
        self.board_cards.clear();
        self.board_next_id = 1;
        self.board_selected = None;
        self.board_draft = None;
        self.board_drag.clear();
        self.board_resize = None;
        self.board_space = false;
        self.board_stroke = None;
        self.board_text_edit = None;
        self.board_extra_selected.clear();
        self.board_marquee = None;
        self.board_point_drag = None;
        self.board_drag_moved = false;
        self.board_resize_moved = false;
        self.board_history.clear();
        self.board_future.clear();
        self.board_pan = [0.0, 0.0];
        self.board_zoom = 1.0;
        self.board_tool = BoardTool::Select;
        self.board_open = true;
        self.board_save();
    }

    pub fn open_board(&mut self) {
        self.board_open = true;
        self.board_clear_selection();
        self.board_text_edit = None;
        self.board_stroke = None;
        if let Some(mut path) = self.board_path() {
            if !path.exists()
                && let Some(root) = &self.root
            {
                let legacy = root.join("Boards").join("board.json");
                if legacy.exists() {
                    path = legacy;
                }
            }
            self.io.send(Command::ReadBoard { path });
        }
    }

    pub fn open_board_file(&mut self, name: &str) {
        if name == self.board_file && self.board_open {
            return;
        }
        self.board_file = name.to_string();
        let _ = self.prefs.set("board_file", &self.board_file);
        self.open_board();
    }

    pub fn delete_board_file(&mut self, path: &str) {
        self.menu = None;
        self.io.send(Command::Delete {
            path: path.to_string(),
        });
    }

    pub fn close_board(&mut self) {
        if self.board_text_edit.is_some() {
            self.commit_board_text();
        }
        if self.board_open {
            self.board_save();
        }
        self.board_open = false;
        self.board_clear_selection();
    }

    pub fn toggle_board_open(&mut self) {
        if self.board_open {
            self.close_board();
        } else {
            self.open_board();
        }
    }

    pub fn board_save(&mut self) {
        if self.demo {
            return;
        }
        if !self.board_files.contains(&self.board_file) {
            self.board_files.push(self.board_file.clone());
            self.board_files.sort_by_key(|name| name.to_lowercase());
            self.rebuild_rows();
        }
        self.board_update_bindings();
        let Some(path) = self.board_path() else {
            return;
        };
        let dark = self.dark(self.system_dark.get());
        let background = crate::theme::palette(dark, self.accent).bg.hex();
        let file = crate::excalidraw::from_cards(&self.board_cards, dark, &background[..7]);
        if let Ok(text) = serde_json::to_string_pretty(&file) {
            self.io.send(Command::SaveBoard { path, text });
        }
    }

    fn next_board_id(&mut self) -> u64 {
        let id = self.board_next_id.max(1);
        self.board_next_id = id + 1;
        id
    }

    /// Give every card a unique, stable id. Boards saved before ids existed load with zeros.
    pub fn normalize_board_ids(&mut self) {
        let mut max = 0;
        for card in &self.board_cards {
            max = max.max(card.id);
        }
        let mut next = max.saturating_add(1).max(1);
        let mut seen = std::collections::HashSet::new();
        for card in &mut self.board_cards {
            if card.id == 0 || !seen.insert(card.id) {
                card.id = next;
                next += 1;
                seen.insert(card.id);
            }
        }
        self.board_next_id = next;
    }

    pub(crate) fn board_snapshot(&mut self) {
        self.board_history.push(self.board_cards.clone());
        if self.board_history.len() > 60 {
            self.board_history.remove(0);
        }
        self.board_future.clear();
    }

    pub fn set_board_tool(&mut self, tool: BoardTool) {
        if self.board_text_edit.is_some() && tool != BoardTool::Text {
            self.commit_board_text();
        }
        self.board_tool = tool;
        self.board_draft = None;
        if tool != BoardTool::Select {
            self.board_selected = None;
        }
    }

    pub fn board_commit_draft(&mut self) {
        let Some(mut draft) = self.board_draft.take() else {
            return;
        };
        if draft.w.abs() < 8.0 || draft.h.abs() < 8.0 {
            draft.w = 160.0;
            draft.h = 100.0;
            draft.x -= 80.0;
            draft.y -= 50.0;
        }
        if draft.w < 0.0 {
            draft.x += draft.w;
            draft.w = -draft.w;
        }
        if draft.h < 0.0 {
            draft.y += draft.h;
            draft.h = -draft.h;
        }
        draft.fill = self.board_fill;
        draft.stroke = self.board_width;
        draft.stroke_style = self.board_style;
        draft.round = self.board_round;
        draft.id = self.next_board_id();
        self.board_snapshot();
        self.board_cards.push(draft);
        self.board_select_only(self.board_cards.len() - 1);
        if !self.board_tool_lock {
            self.board_tool = BoardTool::Select;
        }
        self.board_save();
    }

    pub fn add_board_text(&mut self, x: f32, y: f32) {
        self.board_snapshot();
        let id = self.next_board_id();
        self.board_cards.push(BoardCard {
            id,
            x,
            y,
            w: 240.0,
            h: 64.0,
            kind: BoardKind::Text,
            color: self.board_color,
            fill: None,
            stroke: self.board_width,
            opacity: 1.0,
            label: String::new(),
            points: Vec::new(),
            text_size: 18.0,
            font: self.board_font,
            stroke_style: self.board_style,
            round: self.board_round,
            align: 0,
            start_head: None,
            end_head: None,
            locked: false,
            start_bind: None,
            end_bind: None,
        });
        let index = self.board_cards.len() - 1;
        self.board_select_only(index);
        self.start_board_text(index);
        self.board_save();
    }

    pub fn start_board_text(&mut self, index: usize) {
        if self
            .board_text_edit
            .as_ref()
            .is_some_and(|(edit_index, _)| *edit_index != index)
        {
            self.commit_board_text();
        }
        let Some(card) = self.board_cards.get(index) else {
            return;
        };
        self.board_selected = Some(index);
        self.board_text_edit = Some((index, TextEdit::new(card.label.clone())));
    }

    pub fn commit_board_text(&mut self) {
        let Some((index, edit)) = self.board_text_edit.take() else {
            return;
        };
        if let Some(card) = self.board_cards.get_mut(index) {
            let label = edit.text.trim_end().to_string();
            if card.kind == BoardKind::Text && label.trim().is_empty() {
                self.board_cards.remove(index);
                self.board_selected = None;
            } else {
                card.label = label;
                self.board_selected = Some(index);
            }
        }
        if self.board_tool == BoardTool::Text && !self.board_tool_lock {
            self.board_tool = BoardTool::Select;
        }
        self.board_save();
    }

    pub fn board_selection_indices(&self) -> Vec<usize> {
        let mut indices = Vec::new();
        if let Some(index) = self.board_selected
            && index < self.board_cards.len()
        {
            indices.push(index);
        }
        for &index in &self.board_extra_selected {
            if index < self.board_cards.len() && !indices.contains(&index) {
                indices.push(index);
            }
        }
        indices
    }

    pub fn board_properties_card(&self) -> BoardCard {
        if let Some(index) = self.board_selected
            && let Some(card) = self.board_cards.get(index)
        {
            return card.clone();
        }
        BoardCard {
            id: 0,
            x: 0.0,
            y: 0.0,
            w: 160.0,
            h: 100.0,
            kind: BoardKind::Rect,
            color: self.board_color,
            fill: self.board_fill,
            stroke: self.board_width,
            opacity: 1.0,
            label: String::new(),
            points: Vec::new(),
            text_size: 18.0,
            font: 0,
            stroke_style: self.board_style,
            round: self.board_round,
            align: 0,
            start_head: Some(self.board_start_head),
            end_head: Some(self.board_end_head),
            locked: false,
            start_bind: None,
            end_bind: None,
        }
    }

    pub fn toggle_board_properties(&mut self) {
        self.board_props_open = !self.board_props_open;
    }

    pub fn board_is_selected(&self, index: usize) -> bool {
        self.board_selected == Some(index) || self.board_extra_selected.contains(&index)
    }

    pub fn board_select_only(&mut self, index: usize) {
        self.board_selected = Some(index);
        self.board_extra_selected.clear();
    }

    pub fn board_clear_selection(&mut self) {
        self.board_selected = None;
        self.board_extra_selected.clear();
    }

    pub fn board_focus(&mut self, index: usize) {
        if !self.board_is_selected(index) {
            self.board_select_only(index);
        } else {
            self.board_selected = Some(index);
            self.board_extra_selected.retain(|&i| i != index);
        }
    }

    pub fn board_select_all(&mut self) {
        if self.board_cards.is_empty() {
            self.board_clear_selection();
            return;
        }
        self.board_selected = Some(0);
        self.board_extra_selected = (1..self.board_cards.len()).collect();
    }

    /// Replace the selection with the cards whose bounds intersect a rect
    /// [x, y, width, height] in board coordinates.
    pub fn board_select_rect(&mut self, rect: [f32; 4]) {
        let [x, y, w, h] = rect;
        let (x2, y2) = (x + w, y + h);
        let hits: Vec<usize> = self
            .board_cards
            .iter()
            .enumerate()
            .filter(|(_, card)| {
                card.x < x2 && card.x + card.w > x && card.y < y2 && card.y + card.h > y
            })
            .map(|(index, _)| index)
            .collect();
        if let Some((&first, rest)) = hits.split_first() {
            self.board_selected = Some(first);
            self.board_extra_selected = rest.to_vec();
        } else {
            self.board_clear_selection();
        }
    }

    pub fn set_board_text_size(&mut self, size: f32) {
        if self.board_text_edit.is_some() {
            self.commit_board_text();
        }
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for index in indices {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.text_size = size;
            }
        }
        self.board_save();
    }

    pub fn set_board_font(&mut self, font: u8) {
        if self.board_text_edit.is_some() {
            self.commit_board_text();
        }
        self.board_font = font.min(2);
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for index in indices {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.font = font.min(2);
            }
        }
        self.board_save();
    }

    pub fn set_board_text_align(&mut self, align: u8) {
        if self.board_text_edit.is_some() {
            self.commit_board_text();
        }
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for index in indices {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.align = align;
            }
        }
        self.board_save();
    }

    pub fn set_board_stroke_style(&mut self, style: u8) {
        self.board_style = style;
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for index in indices {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.stroke_style = style;
            }
        }
        self.board_save();
    }

    pub fn set_board_round(&mut self, round: bool) {
        self.board_round = round;
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for index in indices {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.round = round;
            }
        }
        self.board_save();
    }

    pub fn set_board_start_head(&mut self, head: u8) {
        self.board_start_head = head;
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for index in indices {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.start_head = Some(head);
            }
        }
        self.board_save();
    }

    pub fn set_board_end_head(&mut self, head: u8) {
        self.board_end_head = head;
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for index in indices {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.end_head = Some(head);
            }
        }
        self.board_save();
    }

    pub fn toggle_board_lock(&mut self) {
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        let lock = indices
            .iter()
            .any(|&index| self.board_cards.get(index).is_some_and(|card| !card.locked));
        self.board_snapshot();
        for index in indices {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.locked = lock;
            }
        }
        self.board_save();
    }

    pub fn cycle_board_kind(&mut self) {
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for index in indices {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.kind = match card.kind {
                    BoardKind::Rect => BoardKind::Diamond,
                    BoardKind::Diamond => BoardKind::Ellipse,
                    BoardKind::Ellipse => BoardKind::Rect,
                    kind => kind,
                };
            }
        }
        self.board_save();
    }

    pub fn copy_board_selected(&mut self) {
        let indices = self.board_selection_indices();
        self.board_clipboard = indices
            .into_iter()
            .filter_map(|index| self.board_cards.get(index).cloned())
            .collect();
    }

    pub fn paste_board(&mut self) {
        if self.board_clipboard.is_empty() {
            return;
        }
        self.board_snapshot();
        let start = self.board_cards.len();
        let mut pasted = self.board_clipboard.clone();
        for card in &mut pasted {
            card.id = self.next_board_id();
            card.x += 24.0;
            card.y += 24.0;
            self.board_cards.push(card.clone());
        }
        self.board_clipboard = pasted;
        self.board_selected = Some(start);
        self.board_extra_selected = (start + 1..self.board_cards.len()).collect();
        self.board_save();
    }

    /// Move one end of a line or arrow. Coordinates are in board space.
    pub fn board_move_point(&mut self, index: usize, which: usize, world_x: f32, world_y: f32) {
        let Some(card) = self.board_cards.get_mut(index) else {
            return;
        };
        if which >= card.points.len() {
            return;
        }
        if which == 0 {
            card.start_bind = None;
        } else if which == 1 {
            card.end_bind = None;
        }
        let w = card.w.max(1.0);
        let h = card.h.max(1.0);
        let mut points: Vec<[f32; 2]> = card
            .points
            .iter()
            .map(|p| [card.x + p[0] * w, card.y + p[1] * h])
            .collect();
        points[which] = [world_x, world_y];
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for point in &points {
            min_x = min_x.min(point[0]);
            min_y = min_y.min(point[1]);
            max_x = max_x.max(point[0]);
            max_y = max_y.max(point[1]);
        }
        let pad = 8.0;
        let x = min_x - pad;
        let y = min_y - pad;
        let new_w = (max_x - min_x + pad * 2.0).max(1.0);
        let new_h = (max_y - min_y + pad * 2.0).max(1.0);
        card.points = points
            .iter()
            .map(|point| [((point[0] - x) / new_w), ((point[1] - y) / new_h)])
            .collect();
        card.x = x;
        card.y = y;
        card.w = new_w;
        card.h = new_h;
    }

    pub fn board_zoom_at(&mut self, factor: f32, x: f32, y: f32) {
        let old = self.board_zoom;
        let new = (old * factor).clamp(0.25, 3.0);
        let world_x = (x - self.board_pan[0]) / old;
        let world_y = (y - self.board_pan[1]) / old;
        self.board_zoom = new;
        self.board_pan = [x - world_x * new, y - world_y * new];
    }

    pub fn board_zoom_reset(&mut self) {
        self.board_zoom = 1.0;
        self.board_pan = [0.0, 0.0];
    }

    pub fn board_zoom_fit(&mut self, selection_only: bool) {
        let indices: Vec<usize> = if selection_only {
            self.board_selection_indices()
        } else {
            (0..self.board_cards.len()).collect()
        };
        if indices.is_empty() {
            return;
        }
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for index in indices {
            if let Some(card) = self.board_cards.get(index) {
                min_x = min_x.min(card.x);
                min_y = min_y.min(card.y);
                max_x = max_x.max(card.x + card.w);
                max_y = max_y.max(card.y + card.h);
            }
        }
        if !min_x.is_finite() {
            return;
        }
        let side = if self.show_sidebar {
            self.sidebar_w + 7.0
        } else {
            0.0
        };
        let panel = if self.show_panel {
            self.panel_w + 7.0
        } else {
            0.0
        };
        let width = (self.viewport.get().0 - side - panel).max(320.0);
        let height = (self.viewport.get().1 - 44.0 - 44.0 - 40.0 - 26.0).max(240.0);
        let span_x = (max_x - min_x).max(1.0);
        let span_y = (max_y - min_y).max(1.0);
        let zoom = ((width - 96.0) / span_x)
            .min((height - 96.0) / span_y)
            .clamp(0.25, 3.0);
        self.board_zoom = zoom;
        self.board_pan = [
            width / 2.0 - (min_x + max_x) / 2.0 * zoom,
            height / 2.0 - (min_y + max_y) / 2.0 * zoom,
        ];
    }

    pub fn toggle_board_grid(&mut self) {
        self.board_grid = !self.board_grid;
    }

    pub fn toggle_board_tool_lock(&mut self) {
        self.board_tool_lock = !self.board_tool_lock;
    }

    /// Turn an absolute path (line, arrow or freehand stroke) into a card whose points are
    /// normalized so moving and resizing the card transforms the path with it.
    pub fn board_commit_path(&mut self, points: Vec<[f32; 2]>, kind: BoardKind) {
        if points.len() < 2 {
            return;
        }
        let start_bind = if matches!(kind, BoardKind::Line | BoardKind::Arrow) {
            self.board_bind_endpoint(points[0][0], points[0][1], None)
        } else {
            None
        };
        let end_bind = if matches!(kind, BoardKind::Line | BoardKind::Arrow) {
            self.board_bind_endpoint(points[1][0], points[1][1], None)
        } else {
            None
        };
        let (start_bind, end_bind) = match (start_bind, end_bind) {
            (Some(start), Some(end)) if start.0 != end.0 => (Some(start), Some(end)),
            _ => (None, None),
        };
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for point in &points {
            min_x = min_x.min(point[0]);
            min_y = min_y.min(point[1]);
            max_x = max_x.max(point[0]);
            max_y = max_y.max(point[1]);
        }
        let pad = 8.0;
        let x = min_x - pad;
        let y = min_y - pad;
        let w = (max_x - min_x + pad * 2.0).max(1.0);
        let h = (max_y - min_y + pad * 2.0).max(1.0);
        let normalized = points
            .iter()
            .map(|point| {
                [
                    ((point[0] - x) / w).clamp(0.0, 1.0),
                    ((point[1] - y) / h).clamp(0.0, 1.0),
                ]
            })
            .collect();
        self.board_snapshot();
        let id = self.next_board_id();
        self.board_cards.push(BoardCard {
            id,
            x,
            y,
            w,
            h,
            kind,
            color: self.board_color,
            fill: None,
            stroke: self.board_width,
            opacity: 1.0,
            label: String::new(),
            points: normalized,
            text_size: 18.0,
            font: 0,
            stroke_style: self.board_style,
            round: self.board_round,
            align: 0,
            start_head: matches!(kind, BoardKind::Line | BoardKind::Arrow)
                .then_some(self.board_start_head),
            end_head: matches!(kind, BoardKind::Line | BoardKind::Arrow)
                .then_some(self.board_end_head),
            locked: false,
            start_bind,
            end_bind,
        });
        // Paths stay unselected and keep their tool active so a freehand stroke or a chain of
        // connectors never turns into a movable box mid-drawing. Click with Select to move one.
        self.board_clear_selection();
        self.board_save();
    }

    pub fn board_anchor(card: &BoardCard, side: u8) -> [f32; 2] {
        let cx = card.x + card.w / 2.0;
        let cy = card.y + card.h / 2.0;
        match side {
            0 => [cx, card.y],
            1 => [card.x + card.w, cy],
            2 => [cx, card.y + card.h],
            _ => [card.x, cy],
        }
    }

    fn board_bind_endpoint(&self, x: f32, y: f32, exclude: Option<u64>) -> Option<(u64, u8)> {
        let mut best: Option<(f32, u64, u8)> = None;
        for card in &self.board_cards {
            if !matches!(
                card.kind,
                BoardKind::Card | BoardKind::Rect | BoardKind::Ellipse | BoardKind::Diamond
            ) || exclude == Some(card.id)
            {
                continue;
            }
            for side in 0..4 {
                let [ax, ay] = Self::board_anchor(card, side);
                let distance = ((ax - x).powi(2) + (ay - y).powi(2)).sqrt();
                let inside =
                    x >= card.x && x <= card.x + card.w && y >= card.y && y <= card.y + card.h;
                let score = if inside { distance - 1_000.0 } else { distance };
                if score <= 28.0 && best.is_none_or(|(current, _, _)| score < current) {
                    best = Some((score, card.id, side));
                }
            }
        }
        best.map(|(_, id, side)| (id, side))
    }

    /// Recompute every bound line from its shape anchors.
    pub fn board_update_bindings(&mut self) {
        let mut updates = Vec::new();
        let mut unbind = Vec::new();
        for (index, card) in self.board_cards.iter().enumerate() {
            if !matches!(card.kind, BoardKind::Line | BoardKind::Arrow) {
                continue;
            }
            let (Some((start_id, start_side)), Some((end_id, end_side))) =
                (card.start_bind, card.end_bind)
            else {
                continue;
            };
            let Some(start) = self.board_cards.iter().find(|other| other.id == start_id) else {
                unbind.push(index);
                continue;
            };
            let Some(end) = self.board_cards.iter().find(|other| other.id == end_id) else {
                unbind.push(index);
                continue;
            };
            let from = Self::board_anchor(start, start_side);
            let to = Self::board_anchor(end, end_side);
            let pad = 8.0;
            let x = from[0].min(to[0]) - pad;
            let y = from[1].min(to[1]) - pad;
            let w = (from[0] - to[0]).abs() + pad * 2.0;
            let h = (from[1] - to[1]).abs() + pad * 2.0;
            updates.push((index, x, y, w.max(1.0), h.max(1.0)));
        }
        for (index, x, y, w, h) in updates {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.x = x;
                card.y = y;
                card.w = w;
                card.h = h;
                card.points = vec![[0.0, 0.0], [1.0, 1.0]];
            }
        }
        for index in unbind {
            if let Some(card) = self.board_cards.get_mut(index) {
                card.start_bind = None;
                card.end_bind = None;
            }
        }
    }

    pub fn delete_board_selected(&mut self) {
        if self.board_text_edit.is_some() {
            self.commit_board_text();
        }
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for index in indices.into_iter().rev() {
            if index < self.board_cards.len() {
                self.board_cards.remove(index);
            }
        }
        self.board_clear_selection();
        self.board_save();
    }

    pub fn erase_board_at(&mut self, x: f32, y: f32) -> bool {
        let Some(index) = self.board_cards.iter().rposition(|card| {
            !card.locked
                && x >= card.x
                && x <= card.x + card.w
                && y >= card.y
                && y <= card.y + card.h
        }) else {
            return false;
        };
        self.board_snapshot();
        self.board_cards.remove(index);
        self.board_clear_selection();
        self.board_save();
        true
    }

    pub fn set_board_stroke(&mut self, index: usize) {
        self.board_color = index;
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for selected in indices {
            if let Some(card) = self.board_cards.get_mut(selected) {
                card.color = index;
            }
        }
        self.board_save();
    }

    pub fn set_board_fill(&mut self, fill: Option<usize>) {
        self.board_fill = fill;
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for selected in indices {
            if let Some(card) = self.board_cards.get_mut(selected) {
                card.fill = fill;
            }
        }
        self.board_save();
    }

    pub fn set_board_stroke_width(&mut self, width: f32) {
        self.board_width = width;
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for selected in indices {
            if let Some(card) = self.board_cards.get_mut(selected) {
                card.stroke = width;
            }
        }
        self.board_save();
    }

    pub fn set_board_opacity(&mut self, opacity: f32) {
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        for selected in indices {
            if let Some(card) = self.board_cards.get_mut(selected) {
                card.opacity = opacity;
            }
        }
        self.board_save();
    }

    pub fn duplicate_board_selected(&mut self) {
        if self.board_text_edit.is_some() {
            self.commit_board_text();
        }
        let indices = self.board_selection_indices();
        if indices.is_empty() {
            return;
        }
        self.board_snapshot();
        let start = self.board_cards.len();
        let mut remap = HashMap::new();
        for index in &indices {
            if let Some(card) = self.board_cards.get(*index).cloned() {
                let mut copy = card;
                let old_id = copy.id;
                copy.id = self.next_board_id();
                copy.x += 24.0;
                copy.y += 24.0;
                remap.insert(old_id, copy.id);
                self.board_cards.push(copy);
            }
        }
        for index in start..self.board_cards.len() {
            let mut start_bind = self.board_cards[index].start_bind;
            let mut end_bind = self.board_cards[index].end_bind;
            if let Some((id, side)) = start_bind {
                start_bind = Some((remap.get(&id).copied().unwrap_or(id), side));
            }
            if let Some((id, side)) = end_bind {
                end_bind = Some((remap.get(&id).copied().unwrap_or(id), side));
            }
            self.board_cards[index].start_bind = start_bind;
            self.board_cards[index].end_bind = end_bind;
        }
        self.board_selected = Some(start);
        self.board_extra_selected = (start + 1..self.board_cards.len()).collect();
        self.board_save();
    }

    pub fn board_layer(&mut self, up: bool) {
        if self.board_text_edit.is_some() {
            self.commit_board_text();
        }
        let Some(selected) = self.board_selected else {
            return;
        };
        let target = if up {
            if selected + 1 >= self.board_cards.len() {
                return;
            }
            selected + 1
        } else {
            if selected == 0 {
                return;
            }
            selected - 1
        };
        self.board_snapshot();
        self.board_cards.swap(selected, target);
        self.board_selected = Some(target);
        self.board_save();
    }

    pub fn board_zoom_by(&mut self, factor: f32) {
        self.board_zoom = (self.board_zoom * factor).clamp(0.25, 3.0);
    }

    pub fn board_undo(&mut self) {
        if self.board_text_edit.is_some() {
            self.commit_board_text();
        }
        if let Some(previous) = self.board_history.pop() {
            self.board_future
                .push(std::mem::replace(&mut self.board_cards, previous));
            self.board_clear_selection();
            self.board_save();
        }
    }

    pub fn board_redo(&mut self) {
        if let Some(next) = self.board_future.pop() {
            self.board_history
                .push(std::mem::replace(&mut self.board_cards, next));
            self.board_clear_selection();
            self.board_save();
        }
    }

    pub fn set_sidebar_view(&mut self, view: SidebarView) {
        self.sidebar_view = view;
    }

    pub fn push_recent_note(&mut self, path: &str) {
        self.recent_notes.retain(|entry| entry != path);
        self.recent_notes.insert(0, path.to_string());
        self.recent_notes.truncate(40);
        let _ = self.prefs.set("recent_notes", &self.recent_notes);
    }

    pub fn open_vault_menu(&mut self) {
        self.vault_menu = true;
        self.vault_switcher = false;
        self.menu = None;
    }

    pub fn remove_vault(&mut self, path: &str) {
        self.flush_save();
        self.recent.retain(|entry| entry != path);
        let _ = self.prefs.set("recent", &self.recent);
        let current = self
            .root
            .as_ref()
            .is_some_and(|root| root.display().to_string() == path);
        if current {
            self.io.send(Command::CloseVault);
            self.root = None;
            self.notes.clear();
            self.rows.clear();
            self.tabs.clear();
            self.parked.clear();
            self.current = None;
            self.editor = rich_editor("");
            self.invalidate_gutter();
            self.history_back.clear();
            self.history_forward.clear();
            self.status = Status::Idle;
            if self.prefs.get::<String>("last_vault").as_deref() == Some(path) {
                let _ = self.prefs.remove("last_vault");
            }
        }
        self.vault_switcher = false;
    }

    pub fn remove_current_vault(&mut self) {
        if let Some(root) = &self.root {
            let path = root.display().to_string();
            self.remove_vault(&path);
        }
    }

    pub fn open_vault(&mut self, path: PathBuf) {
        self.flush_save();
        self.status = Status::OpeningVault;
        self.error = None;
        self.io.send(Command::OpenVault(path));
        if self.auto_backups {
            self.io.send(Command::BackupVault);
        }
    }

    pub fn save_layout(&mut self) {
        let _ = self.prefs.set("sidebar_w", &self.sidebar_w);
        let _ = self.prefs.set("panel_w", &self.panel_w);
    }

    pub fn rescan(&mut self) {
        self.status = Status::Reloading;
        self.io.send(Command::Rescan);
    }

    pub fn open_note(&mut self, path: &str, tx: &mut Tx) {
        if self.board_open {
            self.close_board();
        }
        self.record_history(path);
        self.push_recent_note(path);
        if let Some(index) = self.tabs.iter().position(|tab| tab == path) {
            self.activate_tab(index, tx);
            return;
        }
        if self.tabs.is_empty() {
            self.tabs.push(path.to_string());
            self.active_tab = 0;
            self.restore_path(path, tx);
            return;
        }
        let previous = self.park_active();
        self.tabs[self.active_tab] = path.to_string();
        if let Some(previous) = previous {
            self.parked.remove(&previous);
        }
        self.restore_path(path, tx);
    }

    pub fn open_note_in_new_tab(&mut self, path: &str, tx: &mut Tx) {
        if self.board_open {
            self.close_board();
        }
        self.record_history(path);
        self.push_recent_note(path);
        if let Some(index) = self.tabs.iter().position(|tab| tab == path) {
            self.activate_tab(index, tx);
            return;
        }
        self.park_active();
        self.tabs.push(path.to_string());
        self.active_tab = self.tabs.len() - 1;
        self.restore_path(path, tx);
    }

    pub fn activate_tab(&mut self, index: usize, tx: &mut Tx) {
        if index >= self.tabs.len() {
            return;
        }
        let target = self.tabs[index].clone();
        if self.current.as_deref() == Some(target.as_str()) && !self.loading {
            self.active_tab = index;
            tx.focus("editor", false);
            return;
        }
        self.park_active();
        self.active_tab = index;
        self.restore_path(&target, tx);
    }

    fn park_active(&mut self) -> Option<String> {
        self.flush_save();
        let path = self.current.clone()?;
        if self.loading {
            return Some(path);
        }
        self.parked.insert(
            path.clone(),
            ParkedTab {
                editor: self.editor.clone(),
                mode: self.mode,
                dirty: self.dirty,
                edit_rev: self.edit_rev,
                scroll: self.scroll_live.get(),
            },
        );
        Some(path)
    }

    fn restore_path(&mut self, path: &str, tx: &mut Tx) {
        self.current = Some(path.to_string());
        self.menu = None;
        self.confirm = None;
        self.rename = None;
        self.link_popup = None;
        if let Some(tab) = self.parked.remove(path) {
            self.editor = tab.editor;
            self.invalidate_gutter();
            self.mode = tab.mode;
            self.dirty = tab.dirty;
            self.edit_rev = tab.edit_rev;
            self.loading = false;
            self.scroll_live.set(tab.scroll);
            let key = match tab.mode {
                Mode::Source => "source",
                Mode::Hybrid => "hybrid",
                Mode::Preview => "preview",
            };
            tx.scroll_to_instant(key, 0.0, tab.scroll);
            self.status = if tab.dirty {
                Status::Idle
            } else {
                Status::Saved
            };
        } else {
            self.scroll_live.set(0.0);
            self.open_req += 1;
            self.loading = true;
            self.io.send(Command::Read {
                path: path.to_string(),
                req: self.open_req,
            });
        }
        tx.focus("editor", false);
    }

    pub fn close_tab(&mut self, index: usize, tx: &mut Tx) {
        if index >= self.tabs.len() {
            return;
        }
        if self.tabs.get(index) == self.current.as_ref() {
            self.flush_save();
        }
        let path = self.tabs.remove(index);
        self.parked.remove(&path);
        if self.tabs.is_empty() {
            self.active_tab = 0;
            self.current = None;
            self.editor = rich_editor("");
            self.invalidate_gutter();
            self.loading = false;
            self.dirty = false;
            self.confirm = None;
            if self.prefs.get::<String>("last_note").as_deref() == Some(path.as_str()) {
                let _ = self.prefs.remove("last_note");
            }
            return;
        }
        if index < self.active_tab {
            self.active_tab -= 1;
        }
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        if self.current.as_deref() == Some(path.as_str()) {
            self.current = None;
            let target = self.tabs[self.active_tab].clone();
            self.restore_path(&target, tx);
        }
    }

    pub fn move_tab(&mut self, from: usize, to: usize) {
        if from >= self.tabs.len() || to >= self.tabs.len() || from == to {
            return;
        }
        let path = self.tabs.remove(from);
        self.tabs.insert(to, path);
        if self.active_tab == from {
            self.active_tab = to;
        } else if from < self.active_tab && to >= self.active_tab {
            self.active_tab -= 1;
        } else if from > self.active_tab && to <= self.active_tab {
            self.active_tab += 1;
        }
    }

    pub fn close_active_tab(&mut self, tx: &mut Tx) {
        self.close_tab(self.active_tab, tx);
    }

    fn record_history(&mut self, target: &str) {
        if self.navigating {
            return;
        }
        let Some(current) = self.current.clone() else {
            return;
        };
        if current == target {
            return;
        }
        if self.history_back.last() != Some(&current) {
            self.history_back.push(current);
        }
        self.history_forward.clear();
    }

    pub fn go_back(&mut self, tx: &mut Tx) {
        let Some(target) = self.history_back.pop() else {
            return;
        };
        if let Some(current) = self.current.clone() {
            self.history_forward.push(current);
        }
        self.navigating = true;
        self.open_note(&target, tx);
        self.navigating = false;
    }

    pub fn go_forward(&mut self, tx: &mut Tx) {
        let Some(target) = self.history_forward.pop() else {
            return;
        };
        if let Some(current) = self.current.clone() {
            self.history_back.push(current);
        }
        self.navigating = true;
        self.open_note(&target, tx);
        self.navigating = false;
    }

    pub fn open_daily_note(&mut self, _tx: &mut Tx) {
        if self.root.is_none() {
            return;
        }
        let name = format!("{}/{}", self.t().daily_folder, today_string());
        self.new_tab_pending = true;
        self.open_req += 1;
        self.loading = true;
        self.current = None;
        self.io.send(Command::Ensure {
            name,
            template: "Plantillas/Diaria.md".into(),
            req: self.open_req,
        });
    }

    pub fn open_split_preview(&mut self, path: &str) {
        self.split = Some(SplitPreview {
            path: path.to_string(),
            text: String::new(),
            live: false,
        });
        self.io.send(Command::ReadSplit {
            path: path.to_string(),
        });
    }

    /// Toggle a live Markdown preview of the current note beside the editor.
    pub fn toggle_live_split(&mut self) {
        let live = self.split.as_ref().is_some_and(|split| split.live);
        if live {
            self.split = None;
            return;
        }
        let Some(path) = self.current.clone() else {
            return;
        };
        self.split = Some(SplitPreview {
            path,
            text: self.editor.text.clone(),
            live: true,
        });
    }

    pub fn toggle_quick_capture_shortcut(&mut self) {
        self.quick_capture_shortcut = !self.quick_capture_shortcut;
        let _ = self
            .prefs
            .set("quick_capture_shortcut", &self.quick_capture_shortcut);
        self.pending_relaunch = true;
    }

    pub fn open_quick_capture(&mut self) {
        self.settings_open = false;
        self.switcher = None;
        self.search = None;
        self.palette = None;
        self.menu = None;
        self.link_popup = None;
        self.quick_capture = Some(TextEdit::new(""));
    }

    pub fn submit_quick_capture(&mut self, _tx: &mut Tx) {
        let Some(edit) = self.quick_capture.take() else {
            return;
        };
        let text = edit.text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let first = text.lines().next().unwrap_or("Captura").trim();
        let slug: String = first
            .chars()
            .take(42)
            .map(|c| {
                if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                    c
                } else {
                    ' '
                }
            })
            .collect();
        let slug = slug.split_whitespace().collect::<Vec<_>>().join(" ");
        let slug = if slug.is_empty() {
            "Captura".to_string()
        } else {
            slug
        };
        let name = format!("Capturas/{} {} {}.md", today_string(), time_string(), slug);
        self.status = Status::Capturing;
        self.io.send(Command::Capture { name, text });
    }

    pub fn open_palette(&mut self) {
        self.settings_open = false;
        self.switcher = None;
        self.search = None;
        self.menu = None;
        self.palette = Some(PaletteState {
            query: TextEdit::new(""),
            selected: 0,
        });
    }

    pub fn palette_items(&self) -> Vec<crate::commands::Command> {
        let Some(palette) = &self.palette else {
            return Vec::new();
        };
        let query = palette.query.text.trim().to_lowercase();
        if query.is_empty() {
            return self.commands().into_iter().take(40).collect();
        }
        let mut scored: Vec<(i32, crate::commands::Command)> = self
            .commands()
            .into_iter()
            .filter_map(|command| {
                fuzzy_score(&query, &command.label.to_lowercase()).map(|score| (score, command))
            })
            .collect();
        scored.sort_by_key(|(score, command)| (-*score, command.label.to_lowercase()));
        scored
            .into_iter()
            .take(40)
            .map(|(_, command)| command)
            .collect()
    }

    pub fn palette_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let Some(palette) = &self.palette else {
            return false;
        };
        let count = self.palette_items().len();
        match ev.key {
            Key::Escape => {
                self.palette = None;
                true
            }
            Key::Up | Key::Down if count > 0 => {
                if let Some(palette) = &mut self.palette {
                    palette.selected = if ev.key == Key::Up {
                        (palette.selected + count - 1) % count
                    } else {
                        (palette.selected + 1) % count
                    };
                }
                true
            }
            Key::Enter if count > 0 => {
                let index = palette.selected.min(count - 1);
                let id = self.palette_items().get(index).map(|command| command.id);
                if let Some(id) = id {
                    self.palette = None;
                    self.run_command(id, tx);
                }
                true
            }
            _ => false,
        }
    }

    pub fn import_files(&mut self, paths: &[PathBuf], _tx: &mut Tx) {
        if self.root.is_none() || paths.is_empty() {
            return;
        }
        self.io.send(Command::ImportFiles {
            paths: paths.to_vec(),
            dir: self.note_dir(),
        });
        self.drop_hover = false;
    }

    /// Save a clipboard image next to the note and insert its embed at the active caret.
    pub fn paste_image(&mut self, png: Vec<u8>) -> bool {
        if self.root.is_none() || png.is_empty() {
            return false;
        }
        self.pending_image = Some(PendingImage {
            target: self.insert_target(),
        });
        self.io.send(Command::ImportClipboardImage {
            png,
            dir: self.note_dir(),
            alt: String::new(),
        });
        true
    }

    pub fn open_graph(&mut self, global: bool) {
        self.graph_open = true;
        self.graph_global = global;
        self.graph_focus = None;
    }

    /// Open the local graph focused on a note, even if that note is not the active one.
    pub fn open_note_graph(&mut self, path: &str) {
        self.open_graph(false);
        self.graph_focus = Some(path.to_string());
        self.menu = None;
    }

    pub fn graph_nodes(&self) -> Vec<&NoteMeta> {
        let query = self.graph_query.text.trim().to_lowercase();
        let matches = |note: &&NoteMeta| {
            query.is_empty()
                || note.title.to_lowercase().contains(&query)
                || note.path.to_lowercase().contains(&query)
                || note
                    .tags
                    .iter()
                    .any(|tag| tag.to_lowercase().contains(&query))
        };
        if self.graph_global {
            return self.notes.iter().filter(matches).take(48).collect();
        }
        let focus = self
            .graph_focus
            .as_deref()
            .or(self.current.as_deref())
            .and_then(|path| self.notes.iter().find(|note| note.path == path));
        let Some(current) = focus else {
            return Vec::new();
        };
        let mut nodes: Vec<&NoteMeta> = vec![current];
        for note in self.backlinks_for(&current.path) {
            if !nodes.iter().any(|node| node.path == note.path) {
                nodes.push(note);
            }
        }
        for note in self.outgoing_for(&current.path) {
            if !nodes.iter().any(|node| node.path == note.path) {
                nodes.push(note);
            }
        }
        if query.is_empty() {
            nodes
        } else {
            nodes.into_iter().filter(matches).collect()
        }
    }

    fn note_title(&self) -> String {
        self.current
            .as_deref()
            .map(note_name_of)
            .unwrap_or_else(|| "Kyanote".into())
    }

    fn note_text_for(&self, path: &str) -> String {
        if self.current.as_deref() == Some(path) {
            return self.editor.text.clone();
        }
        self.path_full(path)
            .and_then(|full| fs::read_to_string(full).ok())
            .unwrap_or_default()
    }

    fn html_document(&self) -> (String, String) {
        self.html_document_for(self.current.as_deref().unwrap_or(""), &self.editor.text)
    }

    fn html_document_for(&self, path: &str, text: &str) -> (String, String) {
        let source = crate::frontmatter::parse(text)
            .map(|front| &text[front.range.end..])
            .unwrap_or(text);
        let markdown = wikilink::to_markdown(source);
        let root = self.root.clone();
        let note = path.to_string();
        let parser = pulldown_cmark::Parser::new_ext(&markdown, pulldown_cmark::Options::all())
            .map(|event| match event {
                pulldown_cmark::Event::Start(pulldown_cmark::Tag::Image {
                    link_type,
                    dest_url,
                    title,
                    id,
                }) => {
                    let dest = resolve_export_image(root.as_deref(), &note, &dest_url);
                    pulldown_cmark::Event::Start(pulldown_cmark::Tag::Image {
                        link_type,
                        dest_url: dest.into(),
                        title,
                        id,
                    })
                }
                other => other,
            });
        let mut body = String::new();
        pulldown_cmark::html::push_html(&mut body, parser);
        let title = note_name_of(path);
        let document = format!(
            "<!doctype html>\n<html lang=\"es\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{title}</title>\n<style>\
:root{{color-scheme:dark light}}\
body{{margin:0;background:#1b1c1f;color:#ececef;font:16px/1.65 system-ui,-apple-system,sans-serif}}\
article{{max-width:760px;margin:0 auto;padding:48px 24px}}\
h1,h2,h3,h4,h5,h6{{line-height:1.25;margin:1.4em 0 .55em}}\
p{{margin:0 0 1em}}\
a{{color:#6fd3e8}}\
pre{{background:#26282c;padding:14px;border-radius:8px;overflow:auto}}\
code{{font-family:ui-monospace,SFMono-Regular,monospace}}\
img{{max-width:100%;border-radius:8px}}\
blockquote{{border-left:3px solid #4a4d55;margin-left:0;padding-left:16px;color:#b7b8c0}}\
table{{border-collapse:collapse;margin:1em 0}}\
th,td{{border:1px solid #3a3d44;padding:5px 10px;text-align:left}}\
th{{background:#26282c}}\
hr{{border:0;border-top:1px solid #3a3d44;margin:2em 0}}\
@media print{{\
@page{{size:A4;margin:18mm}}\
body{{background:#fff;color:#111;font-size:11.5pt}}\
article{{max-width:none;margin:0;padding:0}}\
h1,h2,h3,h4,h5,h6{{color:#111}}\
a{{color:#1a56b0}}\
pre{{background:#f5f5f6;border:1px solid #d9d9dd;color:#111}}\
code{{color:#111}}\
blockquote{{border-color:#bbb;color:#444}}\
th,td{{border-color:#bbb}}\
th{{background:#f0f0f2}}\
hr{{border-color:#ccc}}\
}}\
</style>\n</head>\n<body>\n<article>\n{body}</article>\n</body>\n</html>\n",
            title = title,
            body = body
        );
        (title, document)
    }

    /// Export the raw Markdown exactly as it is on disk.
    pub fn export_markdown(&mut self, tx: &mut Tx) {
        self.export_markdown_document(self.note_title(), self.editor.text.clone(), tx);
    }

    pub fn export_markdown_note(&mut self, path: &str, tx: &mut Tx) {
        self.export_markdown_document(note_name_of(path), self.note_text_for(path), tx);
    }

    fn export_markdown_document(&mut self, title: String, document: String, tx: &mut Tx) {
        let options = rune::FileDialogOptions {
            title: self.t().export_md.into(),
            file_name: Some(format!("{title}.md")),
            filters: vec![("Markdown".into(), vec!["md".into()])],
            ..Default::default()
        };
        tx.save_file(options, move |s: &mut State, result, _| {
            if let Ok(Some(path)) = result {
                s.status = Status::Exporting;
                s.io.send(Command::WriteExternal {
                    path,
                    text: document.clone(),
                });
            }
        });
    }

    pub fn export_html(&mut self, tx: &mut Tx) {
        let (title, document) = self.html_document();
        self.export_html_document(title, document, tx);
    }

    pub fn export_html_note(&mut self, path: &str, tx: &mut Tx) {
        let text = self.note_text_for(path);
        let (title, document) = self.html_document_for(path, &text);
        self.export_html_document(title, document, tx);
    }

    fn export_html_document(&mut self, title: String, document: String, tx: &mut Tx) {
        let options = rune::FileDialogOptions {
            title: self.t().export_html.into(),
            file_name: Some(format!("{title}.html")),
            filters: vec![("HTML".into(), vec!["html".into()])],
            ..Default::default()
        };
        tx.save_file(options, move |s: &mut State, result, _| {
            if let Ok(Some(path)) = result {
                s.status = Status::Exporting;
                s.io.send(Command::WriteExternal {
                    path,
                    text: document.clone(),
                });
            }
        });
    }

    /// A standalone SVG of the whole board, sized in points. Cards, shapes, paths and text are
    /// included; the palette matches the current theme.
    #[allow(dead_code)]
    pub fn board_svg(&self) -> (String, f32, f32) {
        self.board_svg_for(&self.board_cards)
    }

    pub fn board_svg_for(&self, cards: &[BoardCard]) -> (String, f32, f32) {
        let dark = self.dark(self.system_dark.get());
        let palette = crate::theme::palette(dark, self.accent);
        let (mut min_x, mut min_y) = (f32::INFINITY, f32::INFINITY);
        let (mut max_x, mut max_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for card in cards {
            min_x = min_x.min(card.x);
            min_y = min_y.min(card.y);
            max_x = max_x.max(card.x + card.w);
            max_y = max_y.max(card.y + card.h);
        }
        if !min_x.is_finite() || !min_y.is_finite() {
            (min_x, min_y) = (0.0, 0.0);
            (max_x, max_y) = (800.0, 600.0);
        }
        let pad = 40.0;
        let min_x = min_x - pad;
        let min_y = min_y - pad;
        let width = (max_x - min_x + pad * 2.0).max(320.0);
        let height = (max_y - min_y + pad * 2.0).max(240.0);
        let hex = |color: rune::Color| {
            let value = color.hex();
            value[..7].to_string()
        };
        let family = |font: u8| match font {
            1 => "ui-monospace, monospace",
            2 => "serif",
            _ => "sans-serif",
        };
        let mut svg = String::new();
        svg.push_str(&format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{:.0}" height="{:.0}" viewBox="{:.2} {:.2} {:.2} {:.2}">"#,
            width * 2.0,
            height * 2.0,
            min_x,
            min_y,
            width,
            height
        ));
        svg.push_str(&format!(
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="{}"/>"#,
            min_x,
            min_y,
            width,
            height,
            hex(palette.bg)
        ));
        svg.push_str("<defs>");
        for card in cards {
            let end = card.end_head.unwrap_or(match card.kind {
                BoardKind::Arrow => 1,
                _ => 0,
            });
            let start = card.start_head.unwrap_or(0);
            if matches!(card.kind, BoardKind::Line | BoardKind::Arrow) && (start == 1 || end == 1) {
                let color = hex(crate::theme::accent(card.color.min(ACCENT_COUNT - 1), dark));
                svg.push_str(&format!(
                    r#"<marker id="arrow-{}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M 0 0 L 10 5 L 0 10 z" fill="{color}"/></marker>"#,
                    card.id
                ));
            }
        }
        svg.push_str("</defs>");
        for card in cards {
            let stroke = hex(crate::theme::accent(card.color.min(ACCENT_COUNT - 1), dark));
            let fill = card
                .fill
                .map(|index| hex(crate::theme::accent(index.min(ACCENT_COUNT - 1), dark)));
            let dash = match card.stroke_style {
                1 => r#" stroke-dasharray="8 5""#,
                2 => r#" stroke-dasharray="1.5 4""#,
                _ => "",
            };
            let opacity = card.opacity.clamp(0.0, 1.0);
            match card.kind {
                BoardKind::Card | BoardKind::Rect => {
                    let radius = if card.round {
                        if card.kind == BoardKind::Card { 10.0 } else { 7.0 }
                    } else {
                        0.0
                    };
                    let fill_opacity = if card.kind == BoardKind::Card { 0.16 } else { 0.2 };
                    svg.push_str(&format!(
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{radius}" fill="{}" fill-opacity="{}" stroke="{stroke}" stroke-width="{:.2}"{dash} opacity="{opacity}"/>"#,
                        card.x,
                        card.y,
                        card.w,
                        card.h,
                        fill.as_deref().unwrap_or("none"),
                        if fill.is_some() { fill_opacity } else { 0.0 },
                        card.stroke
                    ));
                    let anchor = match card.align {
                        1 => "middle",
                        2 => "end",
                        _ => "start",
                    };
                    let tx = match card.align {
                        1 => card.x + card.w / 2.0,
                        2 => card.x + card.w - 12.0,
                        _ => card.x + 12.0,
                    };
                    for (line, value) in card.label.lines().enumerate() {
                        svg.push_str(&format!(
                            r#"<text x="{tx:.2}" y="{:.2}" font-family="{}" font-size="13" fill="{}" text-anchor="{anchor}">{}</text>"#,
                            card.y + 22.0 + line as f32 * 18.0,
                            family(0),
                            hex(palette.text),
                            xml_escape(value)
                        ));
                    }
                }
                BoardKind::Ellipse => svg.push_str(&format!(
                    r#"<ellipse cx="{:.2}" cy="{:.2}" rx="{:.2}" ry="{:.2}" fill="{}" fill-opacity="{}" stroke="{stroke}" stroke-width="{:.2}"{dash} opacity="{opacity}"/>"#,
                    card.x + card.w / 2.0,
                    card.y + card.h / 2.0,
                    card.w / 2.0,
                    card.h / 2.0,
                    fill.as_deref().unwrap_or("none"),
                    if fill.is_some() { 0.2 } else { 0.0 },
                    card.stroke
                )),
                BoardKind::Diamond => svg.push_str(&format!(
                    r#"<polygon points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="{}" fill-opacity="{}" stroke="{stroke}" stroke-width="{:.2}"{dash} opacity="{opacity}"/>"#,
                    card.x + card.w / 2.0,
                    card.y,
                    card.x + card.w,
                    card.y + card.h / 2.0,
                    card.x + card.w / 2.0,
                    card.y + card.h,
                    card.x,
                    card.y + card.h / 2.0,
                    fill.as_deref().unwrap_or("none"),
                    if fill.is_some() { 0.2 } else { 0.0 },
                    card.stroke
                )),
                BoardKind::Text => {
                    let anchor = match card.align {
                        1 => "middle",
                        2 => "end",
                        _ => "start",
                    };
                    let tx = match card.align {
                        1 => card.x + card.w / 2.0,
                        2 => card.x + card.w - 4.0,
                        _ => card.x + 4.0,
                    };
                    for (line, value) in card.label.lines().enumerate() {
                        svg.push_str(&format!(
                            r#"<text x="{tx:.2}" y="{:.2}" font-family="{}" font-size="{:.2}" fill="{}" text-anchor="{anchor}" opacity="{opacity}">{}</text>"#,
                            card.y + 4.0 + card.text_size + line as f32 * card.text_size * 1.35,
                            family(card.font),
                            card.text_size,
                            hex(palette.text),
                            xml_escape(value)
                        ));
                    }
                }
                BoardKind::Line | BoardKind::Arrow | BoardKind::Draw => {
                    let points = card
                        .points
                        .iter()
                        .map(|point| {
                            format!(
                                "{:.2},{:.2}",
                                card.x + point[0] * card.w,
                                card.y + point[1] * card.h
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    let end = card.end_head.unwrap_or(match card.kind {
                        BoardKind::Arrow => 1,
                        _ => 0,
                    });
                    let start = card.start_head.unwrap_or(0);
                    let marker_end = if end == 1 {
                        format!(r#" marker-end="url(#arrow-{})""#, card.id)
                    } else {
                        String::new()
                    };
                    let marker_start = if start == 1 {
                        format!(r#" marker-start="url(#arrow-{})""#, card.id)
                    } else {
                        String::new()
                    };
                    svg.push_str(&format!(
                        r#"<polyline points="{points}" fill="none" stroke="{stroke}" stroke-width="{:.2}" stroke-linecap="round" stroke-linejoin="round"{dash}{marker_end}{marker_start} opacity="{opacity}"/>"#,
                        card.stroke
                    ));
                }
            }
        }
        svg.push_str("</svg>");
        (svg, width, height)
    }

    pub fn export_board_png(&mut self, tx: &mut Tx) {
        self.export_board_png_cards(
            self.t()
                .board_experimental
                .split(' ')
                .next()
                .unwrap_or("board")
                .to_string(),
            self.board_cards.clone(),
            tx,
        );
    }

    pub fn export_board_png_file(&mut self, path: &str, tx: &mut Tx) {
        let cards = self.board_cards_for(path);
        let title = path
            .rsplit('/')
            .next()
            .unwrap_or(path)
            .trim_end_matches(".excalidraw")
            .trim_end_matches(".json")
            .to_string();
        let title = if title.is_empty() {
            "board".to_string()
        } else {
            title
        };
        self.export_board_png_cards(title, cards, tx);
    }

    fn board_cards_for(&self, path: &str) -> Vec<BoardCard> {
        let Some(full) = self.path_full(path) else {
            return Vec::new();
        };
        let Ok(text) = fs::read_to_string(full) else {
            return Vec::new();
        };
        if text.trim_start().starts_with('[') {
            serde_json::from_str::<Vec<BoardCard>>(&text).unwrap_or_default()
        } else if text.contains("\"elements\"") {
            serde_json::from_str::<crate::excalidraw::File>(&text)
                .map(|file| crate::excalidraw::to_cards(&file))
                .unwrap_or_default()
        } else {
            serde_json::from_str::<BoardFile>(&text)
                .map(|file| file.cards)
                .unwrap_or_default()
        }
    }

    fn export_board_png_cards(&mut self, title: String, cards: Vec<BoardCard>, tx: &mut Tx) {
        let (svg, width, height) = self.board_svg_for(&cards);
        let options = rune::FileDialogOptions {
            title: self.t().export_png.into(),
            file_name: Some(format!("{title}.png")),
            filters: vec![("PNG".into(), vec!["png".into()])],
            ..Default::default()
        };
        tx.save_file(options, move |s: &mut State, result, _| {
            if let Ok(Some(path)) = result {
                s.status = Status::Exporting;
                s.io.send(Command::ExportBoardPng {
                    svg: svg.clone(),
                    width: (width * 2.0).round() as u32,
                    height: (height * 2.0).round() as u32,
                    path,
                });
            }
        });
    }

    pub fn export_pdf(&mut self, tx: &mut Tx) {
        let (title, document) = self.html_document();
        self.export_pdf_document(title, document, tx);
    }

    pub fn export_pdf_note(&mut self, path: &str, tx: &mut Tx) {
        let text = self.note_text_for(path);
        let (title, document) = self.html_document_for(path, &text);
        self.export_pdf_document(title, document, tx);
    }

    fn export_pdf_document(&mut self, title: String, document: String, tx: &mut Tx) {
        let options = rune::FileDialogOptions {
            title: self.t().export_pdf.into(),
            file_name: Some(format!("{title}.pdf")),
            filters: vec![("PDF".into(), vec!["pdf".into()])],
            ..Default::default()
        };
        tx.save_file(options, move |s: &mut State, result, _| {
            if let Ok(Some(path)) = result {
                s.status = Status::Exporting;
                s.io.send(Command::ExportPdf {
                    html: document.clone(),
                    path,
                });
            }
        });
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        let _ = self.prefs.set("mode", mode.as_pref());
        self.link_popup = None;
        if mode != Mode::Hybrid {
            self.hybrid_active = None;
            if self
                .table_editor
                .as_ref()
                .is_some_and(|editor| editor.inline)
            {
                self.table_editor = None;
            }
        }
        if mode == Mode::Source {
            self.live_line = None;
            self.highlight_editor();
        }
    }

    pub fn activate_hybrid(&mut self, index: usize, range: std::ops::Range<usize>, tx: &mut Tx) {
        if self
            .table_editor
            .as_ref()
            .is_some_and(|editor| editor.inline && editor.block != Some(index))
        {
            self.sync_inline_table();
            self.table_editor = None;
        }
        if crate::table::is_table(&self.editor.text[range.clone()]) {
            if let Some(active) = self.hybrid_active {
                self.hybrid_carets
                    .insert(active, self.hybrid_edit.range().0);
            }
            self.hybrid_active = None;
            self.open_inline_table(index, range, tx);
            return;
        }
        if let Some(active) = self.hybrid_active {
            self.hybrid_carets
                .insert(active, self.hybrid_edit.range().0);
        }
        let source = self.editor.text[range.clone()].to_string();
        let mut edit = rich_editor(source);
        let caret = self
            .hybrid_carets
            .get(&index)
            .copied()
            .unwrap_or(edit.text.len())
            .min(edit.text.len());
        edit.set_caret(caret);
        self.hybrid_edit = edit;
        self.style_hybrid();
        self.hybrid_range = (range.start, range.end);
        self.hybrid_active = Some(index);
        tx.focus("hybrid-editor", false);
    }

    pub fn hybrid_changed(&mut self) {
        let (start, end) = self.hybrid_range;
        if end > self.editor.text.len() {
            return;
        }
        let text = self.hybrid_edit.text.clone();
        self.editor.undo_group(|editor| {
            editor.set_selection(start, end);
            editor.insert(&text);
        });
        self.hybrid_range = (start, start + text.len());
        self.style_hybrid();
        self.on_text_changed();
    }

    pub fn close_hybrid(&mut self) {
        if let Some(active) = self.hybrid_active {
            self.hybrid_carets
                .insert(active, self.hybrid_edit.range().0);
        }
        self.hybrid_active = None;
    }

    /// Style inline Markdown inside the active block so it reads closer to Live Preview.
    fn style_hybrid(&mut self) {
        let p = crate::theme::palette(self.dark(self.system_dark.get()), self.accent);
        let background = p.editor.hex();
        let accent = p.accent.hex();
        let marks = inline_marks(
            &self.hybrid_edit.text,
            self.hybrid_edit.range().0,
            &background[..7],
            &accent[..7],
        );
        self.hybrid_edit.set_marks(marks);
    }

    pub fn open_inline_table(&mut self, block: usize, range: std::ops::Range<usize>, tx: &mut Tx) {
        self.table_editor_at(range, true, Some(block));
        tx.focus_when_shown("table-head-0", false);
    }

    fn table_editor_at(
        &mut self,
        range: std::ops::Range<usize>,
        inline: bool,
        block: Option<usize>,
    ) {
        let Some(table) = crate::table::parse(&self.editor.text[range.clone()]) else {
            return;
        };
        let columns = table.header.len().max(1);
        let header = table
            .header
            .iter()
            .map(|cell| TextEdit::new(cell.clone()))
            .collect::<Vec<_>>();
        let mut rows = Vec::new();
        for row in &table.rows {
            let mut cells = Vec::new();
            for index in 0..columns {
                cells.push(TextEdit::new(row.get(index).cloned().unwrap_or_default()));
            }
            rows.push(cells);
        }
        self.table_editor = Some(TableEditor {
            range: (range.start, range.end),
            header,
            rows,
            inline,
            block,
        });
    }

    pub fn edit_table_at_cursor(&mut self, tx: &mut Tx) {
        let (anchor, _) = self.editor.range();
        let source = crate::frontmatter::parse(&self.editor.text)
            .map(|front| &self.editor.text[front.range.end..])
            .unwrap_or(&self.editor.text);
        let base = self.editor.text.len() - source.len();
        let found = crate::blocks::ranges(source)
            .into_iter()
            .enumerate()
            .find(|(_, range)| {
                let absolute = base + range.start..base + range.end;
                absolute.start <= anchor
                    && anchor <= absolute.end
                    && crate::table::is_table(&self.editor.text[absolute])
            })
            .map(|(index, range)| (index, base + range.start..base + range.end));
        if let Some((index, absolute)) = found {
            self.set_mode(Mode::Hybrid);
            self.hybrid_active = None;
            self.open_inline_table(index, absolute, tx);
        }
    }

    /// Push the grid's cells into the Markdown while the user types, so an inline table never
    /// needs a Save step.
    pub fn sync_inline_table(&mut self) {
        let Some(editor) = self.table_editor.as_ref() else {
            return;
        };
        if !editor.inline {
            return;
        }
        let (start, end) = editor.range;
        if end > self.editor.text.len() {
            return;
        }
        let header: Vec<String> = editor.header.iter().map(|cell| cell.text.clone()).collect();
        let rows: Vec<Vec<String>> = editor
            .rows
            .iter()
            .map(|row| row.iter().map(|cell| cell.text.clone()).collect())
            .collect();
        let text = crate::table::render(&header, &rows);
        if self.editor.text.get(start..end) == Some(text.as_str()) {
            return;
        }
        self.editor.undo_group(|editor| {
            editor.set_selection(start, end);
            editor.insert(&text);
            editor.set_caret(start + text.len());
        });
        if let Some(editor) = &mut self.table_editor {
            editor.range = (start, start + text.len());
        }
        self.on_text_changed();
    }

    /// Move focus through table cells with Tab / Shift+Tab, adding a row from the last cell.
    pub fn table_tab(&mut self, row: Option<usize>, column: usize, shift: bool, tx: &mut Tx) {
        let Some(editor) = &mut self.table_editor else {
            return;
        };
        let columns = editor.header.len();
        if columns == 0 {
            return;
        }
        let rows = editor.rows.len();
        let next = if shift {
            match row {
                None if column > 0 => Some((None, column - 1)),
                None => None,
                Some(0) if column > 0 => Some((Some(0), column - 1)),
                Some(0) => Some((None, columns - 1)),
                Some(index) if column > 0 => Some((Some(index), column - 1)),
                Some(index) => Some((Some(index - 1), columns - 1)),
            }
        } else {
            match row {
                None if column + 1 < columns => Some((None, column + 1)),
                None if rows > 0 => Some((Some(0), 0)),
                None => {
                    editor
                        .rows
                        .push((0..columns).map(|_| TextEdit::new("")).collect());
                    Some((Some(0), 0))
                }
                Some(index) if column + 1 < columns => Some((Some(index), column + 1)),
                Some(index) if index + 1 < rows => Some((Some(index + 1), 0)),
                Some(_) => {
                    editor
                        .rows
                        .push((0..columns).map(|_| TextEdit::new("")).collect());
                    Some((Some(rows), 0))
                }
            }
        };
        self.sync_inline_table();
        if let Some((next_row, next_column)) = next {
            let key = match next_row {
                Some(index) => format!("table-{index}-{next_column}"),
                None => format!("table-head-{next_column}"),
            };
            tx.focus_when_shown(key, false);
        }
    }

    pub fn open_frontmatter_editor(&mut self) {
        let front = crate::frontmatter::parse(&self.editor.text);
        self.frontmatter_range = front
            .as_ref()
            .map(|front| (front.range.start, front.range.end));
        let yaml = front.map(|front| front.yaml).unwrap_or_default();
        let mut edit = TextEdit::new(yaml);
        edit.set_caret(edit.text.len());
        self.frontmatter_editor = Some(edit);
    }

    pub fn save_frontmatter(&mut self, tx: &mut Tx) {
        let Some(edit) = self.frontmatter_editor.take() else {
            return;
        };
        let block = crate::frontmatter::block(&edit.text);
        let (start, end) = self.frontmatter_range.take().unwrap_or((0, 0));
        self.editor.undo_group(|editor| {
            editor.set_selection(start, end);
            editor.insert(&block);
            editor.set_caret(start + block.len());
        });
        self.on_text_changed();
        tx.focus("editor", false);
    }

    pub fn current_frontmatter(&self) -> crate::frontmatter::Frontmatter {
        crate::frontmatter::parse(&self.editor.text).unwrap_or(crate::frontmatter::Frontmatter {
            range: 0..0,
            yaml: String::new(),
            fields: Vec::new(),
        })
    }

    pub fn open_menu(&mut self, x: f32, y: f32, target: MenuTarget) {
        self.menu = Some(ContextMenu { x, y, target });
    }

    pub fn path_full(&self, path: &str) -> Option<PathBuf> {
        let root = self.root.as_ref()?;
        Some(root.join(path.replace('/', std::path::MAIN_SEPARATOR_STR)))
    }

    pub fn copy_path(&mut self, path: &str, tx: &mut Tx) {
        if let Some(full) = self.path_full(path) {
            tx.copy(full.display().to_string());
            self.status = Status::Copied;
        }
    }

    pub fn reveal_path(&mut self, path: &str, tx: &mut Tx) {
        if let Some(full) = self.path_full(path)
            && let Err(err) = tx.reveal_path(&full)
        {
            self.error = Some(err.to_string());
        }
        self.menu = None;
    }

    pub fn copy_relative_path(&mut self, path: &str, tx: &mut Tx) {
        tx.copy(path.to_string());
        self.status = Status::Copied;
        self.menu = None;
    }

    /// Copy a `[[target]]` wikilink for a note (without the `.md` extension).
    pub fn copy_wikilink(&mut self, path: &str, tx: &mut Tx) {
        let target = path.trim_end_matches(".md");
        tx.copy(format!("[[{target}]]"));
        self.status = Status::Copied;
        self.menu = None;
    }

    /// Open a file or folder in the system's default application.
    pub fn open_path_external(&mut self, path: &str, tx: &mut Tx) {
        if let Some(full) = self.path_full(path)
            && let Err(err) = tx.open_path(&full)
        {
            self.error = Some(err.to_string());
        }
        self.menu = None;
    }

    pub fn open_new_window(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Ok(executable) = std::env::current_exe() else {
            self.error = Some("No se pudo ubicar el ejecutable de Kyanote".into());
            return;
        };
        if let Err(err) = std::process::Command::new(executable)
            .arg("--vault")
            .arg(&root)
            .arg("--new-instance")
            .spawn()
        {
            self.error = Some(format!("No se pudo abrir otra ventana: {err}"));
        }
        self.menu = None;
    }

    pub fn open_board_in_new_window(&mut self, path: &str) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Ok(executable) = std::env::current_exe() else {
            self.error = Some("No se pudo ubicar el ejecutable de Kyanote".into());
            return;
        };
        if let Err(err) = std::process::Command::new(executable)
            .arg("--vault")
            .arg(&root)
            .arg("--board")
            .arg(path)
            .arg("--new-instance")
            .spawn()
        {
            self.error = Some(format!("No se pudo abrir otra ventana: {err}"));
        }
        self.menu = None;
    }

    pub fn backup_now(&mut self) {
        self.status = Status::BackingUp;
        self.io.send(Command::BackupNow);
        self.menu = None;
    }

    pub fn open_note_info(&mut self, path: &str) {
        let Some(full) = self.path_full(path) else {
            return;
        };
        let text = fs::read_to_string(&full).unwrap_or_default();
        let size = fs::metadata(&full).map(|meta| meta.len()).unwrap_or(0);
        let modified = fs::metadata(&full)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| format_date(duration.as_secs()))
            .unwrap_or_default();
        let note = self.notes.iter().find(|note| note.path == path);
        self.note_info = Some(NoteInfo {
            path: path.to_string(),
            title: note
                .map(|note| note.title.clone())
                .unwrap_or_else(|| note_name_of(path)),
            words: text.split_whitespace().count(),
            size,
            modified,
            tags: note.map(|note| note.tags.clone()).unwrap_or_default(),
            aliases: note.map(|note| note.aliases.clone()).unwrap_or_default(),
        });
        self.menu = None;
    }

    pub fn duplicate_note(&mut self, path: &str) {
        self.io.send(Command::DuplicateNote {
            path: path.to_string(),
        });
        self.menu = None;
    }

    pub fn duplicate_board(&mut self, path: &str) {
        self.io.send(Command::DuplicateBoard {
            path: path.to_string(),
        });
        self.menu = None;
    }

    pub fn copy_tag(&mut self, tag: &str, tx: &mut Tx) {
        tx.copy(format!("#{tag}"));
        self.status = Status::Copied;
        self.menu = None;
    }

    pub fn expand_all(&mut self) {
        self.expanded = self
            .rows
            .iter()
            .filter(|row| row.is_dir)
            .map(|row| row.path.clone())
            .collect();
    }

    pub fn collapse_all(&mut self) {
        self.expanded.clear();
    }

    pub fn search_in_folder(&mut self, folder: &str) {
        self.open_search();
        if let Some(search) = &mut self.search {
            search.scope = Some(folder.to_string());
        }
        self.search_changed();
    }

    pub fn search_for(&mut self, text: &str) {
        let query = text
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or(text)
            .chars()
            .take(120)
            .collect::<String>();
        if query.trim().is_empty() {
            return;
        }
        self.open_search();
        if let Some(search) = &mut self.search {
            search.query = TextEdit::new(query);
        }
        self.search_changed();
    }

    pub fn create_note_from_selection(&mut self, text: &str) {
        if self.root.is_none() {
            return;
        }
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let first = text.lines().next().unwrap_or("Nota").trim();
        let slug: String = first
            .chars()
            .take(48)
            .map(|c| {
                if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                    c
                } else {
                    ' '
                }
            })
            .collect();
        let slug = slug.split_whitespace().collect::<Vec<_>>().join(" ");
        let slug = if slug.is_empty() {
            self.t().untitled.to_string()
        } else {
            slug
        };
        self.status = Status::Capturing;
        self.io.send(Command::Capture {
            name: format!("{slug}.md"),
            text: text.to_string(),
        });
    }

    pub fn import_files_dialog(&mut self, tx: &mut Tx) {
        let options = rune::FileDialogOptions {
            title: self.t().import_files.into(),
            ..Default::default()
        };
        tx.open_files(options, |s: &mut State, result, tx| match result {
            Ok(Some(paths)) => s.import_files(&paths, tx),
            Ok(None) => {}
            Err(err) => s.error = Some(err.to_string()),
        });
    }

    pub fn open_in_new_window(&mut self, path: &str) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Ok(executable) = std::env::current_exe() else {
            self.error = Some("No se pudo ubicar el ejecutable de Kyanote".into());
            return;
        };
        if let Err(err) = std::process::Command::new(executable)
            .arg("--vault")
            .arg(&root)
            .arg("--note")
            .arg(path)
            .arg("--new-instance")
            .spawn()
        {
            self.error = Some(format!("No se pudo abrir otra ventana: {err}"));
        }
        self.menu = None;
    }

    pub fn request_delete(&mut self, path: &str) {
        self.menu = None;
        self.confirm = Some(Confirm {
            path: path.to_string(),
        });
    }

    pub fn confirm_delete(&mut self) {
        if let Some(confirm) = self.confirm.take() {
            self.io.send(Command::Delete { path: confirm.path });
        }
    }

    pub fn start_new_folder(&mut self, parent: &str) {
        let mut value = TextEdit::new(self.t().new_folder_default);
        value.set_selection(0, value.text.len());
        self.new_folder = Some(NewFolder {
            parent: parent.to_string(),
            value,
        });
        // Reveal the folder that will receive the new child once the vault is rescanned.
        let mut base = String::new();
        for part in parent.split('/').filter(|part| !part.is_empty()) {
            if !base.is_empty() {
                base.push('/');
            }
            base.push_str(part);
            self.expanded.insert(base.clone());
        }
        self.menu = None;
    }

    pub fn submit_new_folder(&mut self) {
        let Some(folder) = self.new_folder.take() else {
            return;
        };
        let name = folder.value.text.trim().trim_matches('/').to_string();
        if name.is_empty()
            || name.contains('/')
            || name.contains('\\')
            || name == ".."
            || name == "."
        {
            return;
        }
        self.io.send(Command::CreateFolder {
            parent: folder.parent,
            name,
        });
    }

    pub fn start_tag_rename(&mut self, tag: &str) {
        self.menu = None;
        let name = tag.trim_start_matches('#').to_string();
        let mut input = TextEdit::new(&name);
        input.set_caret(name.len());
        self.tag_rename = Some(TagRename {
            from: name,
            value: input,
        });
    }

    pub fn submit_tag_rename(&mut self) {
        let Some(dialog) = self.tag_rename.take() else {
            return;
        };
        let to = dialog.value.text.trim().trim_start_matches('#').to_string();
        if to.is_empty() || to == dialog.from || to.contains(char::is_whitespace) {
            return;
        }
        self.status = Status::Replacing;
        self.io.send(Command::RenameTag {
            from: dialog.from,
            to,
        });
    }

    pub fn start_rename(&mut self, path: &str) {
        self.menu = None;
        let value = path.trim_end_matches(".md").to_string();
        let mut input = TextEdit::new(&value);
        input.set_caret(value.len());
        self.rename = Some(RenameDialog {
            from: path.to_string(),
            value: input,
        });
    }

    pub fn submit_rename(&mut self) {
        let Some(dialog) = self.rename.take() else {
            return;
        };
        let to = dialog.value.text.trim().trim_end_matches(".md").to_string();
        if to.is_empty() || to == dialog.from.trim_end_matches(".md") {
            return;
        }
        self.io.send(Command::Rename {
            from: dialog.from,
            to,
        });
    }

    pub fn start_folder_rename(&mut self, path: &str) {
        self.menu = None;
        let value = path.rsplit('/').next().unwrap_or(path).to_string();
        let mut input = TextEdit::new(&value);
        input.set_selection(0, value.len());
        self.rename_folder = Some(RenameDialog {
            from: path.to_string(),
            value: input,
        });
    }

    pub fn submit_folder_rename(&mut self) {
        let Some(dialog) = self.rename_folder.take() else {
            return;
        };
        let to = dialog.value.text.trim().trim_matches('/').to_string();
        let from_name = dialog.from.rsplit('/').next().unwrap_or(&dialog.from);
        if to.is_empty() || to == from_name {
            return;
        }
        self.io.send(Command::RenameFolder {
            from: dialog.from,
            to,
        });
    }

    pub fn start_board_rename(&mut self, path: &str) {
        self.menu = None;
        let name = path.rsplit('/').next().unwrap_or(path);
        let stem = name
            .strip_suffix(".excalidraw")
            .or_else(|| name.strip_suffix(".json"))
            .unwrap_or(name)
            .to_string();
        let mut input = TextEdit::new(&stem);
        input.set_caret(stem.len());
        self.rename_board = Some(RenameDialog {
            from: path.to_string(),
            value: input,
        });
    }

    pub fn submit_board_rename(&mut self) {
        let Some(dialog) = self.rename_board.take() else {
            return;
        };
        let name = dialog.value.text.trim().to_string();
        if name.is_empty() {
            return;
        }
        let extension = dialog
            .from
            .rsplit_once('.')
            .map(|(_, ext)| ext)
            .unwrap_or("excalidraw");
        let name = name
            .strip_suffix(&format!(".{extension}"))
            .unwrap_or(&name)
            .to_string();
        let parent = dialog
            .from
            .rsplit_once('/')
            .map(|(dir, _)| format!("{dir}/"))
            .unwrap_or_default();
        let to = format!("{parent}{name}.{extension}");
        if to == dialog.from {
            return;
        }
        self.io.send(Command::RenameBoard {
            from: dialog.from,
            to,
        });
    }

    pub fn follow_link(&mut self, url: &str, tx: &mut Tx) {
        if url == "kyanote://underline" {
            return;
        }
        if let Some(target) = url.strip_prefix("kyanote://") {
            let target = wikilink::decode(target);
            let (name, anchor) = match target.split_once('#') {
                Some((name, anchor)) => (name.trim().to_string(), Some(anchor.trim().to_string())),
                None => (target, None),
            };
            let path = if name.is_empty() {
                self.current.clone()
            } else {
                self.resolve(&name)
            };
            if let Some(path) = path {
                self.pending_anchor = anchor;
                self.open_note(&path, tx);
            } else {
                self.new_tab_pending = false;
                self.create_named(&name);
            }
            return;
        }
        if (url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:"))
            && let Err(err) = tx.open_url(url)
        {
            self.error = Some(err.to_string());
        }
    }

    fn jump_to_anchor(&mut self, anchor: &str, tx: &mut Tx) {
        let text = self.editor.text.clone();
        let position = if let Some(id) = anchor.strip_prefix('^') {
            let needle = format!("^{id}");
            text.find(&needle)
                .map(|at| text[..at].rfind('\n').map(|line| line + 1).unwrap_or(0))
        } else {
            let wanted = anchor.trim().to_lowercase();
            text.lines().enumerate().find_map(|(line, value)| {
                let trimmed = value.trim_start();
                let hashes = trimmed.chars().take_while(|c| *c == '#').count();
                (hashes > 0 && trimmed[hashes..].trim_start().to_lowercase() == wanted)
                    .then(|| text.split_inclusive('\n').take(line).map(str::len).sum())
            })
        };
        if let Some(position) = position {
            self.set_mode(Mode::Source);
            self.editor.set_caret(position);
            tx.focus_when_shown("editor", false);
        }
    }

    pub fn create_named(&mut self, name: &str) {
        if self.root.is_none() || name.trim().is_empty() {
            return;
        }
        self.open_req += 1;
        self.loading = true;
        self.current = None;
        self.io.send(Command::Create {
            name: name.trim().to_string(),
            req: self.open_req,
        });
    }

    pub fn resolve(&self, target: &str) -> Option<String> {
        let target = wikilink::normalize(target)?;
        let target = target.trim_end_matches(".md").to_string();
        self.notes
            .iter()
            .find(|n| {
                n.path.trim_end_matches(".md").to_lowercase() == target
                    || n.title.to_lowercase() == target
                    || n.aliases.iter().any(|alias| alias.to_lowercase() == target)
            })
            .map(|n| n.path.clone())
    }

    pub fn toggle_task(&mut self, rendered_offset: usize, checked: bool, tx: &mut Tx) {
        let source = crate::frontmatter::parse(&self.editor.text)
            .map(|front| &self.editor.text[front.range.end..])
            .unwrap_or(&self.editor.text);
        let rendered = wikilink::to_markdown(source);
        let index = wikilink::task_markers(&rendered)
            .iter()
            .filter(|offset| **offset < rendered_offset)
            .count();
        let Some(marker) = wikilink::task_markers(&self.editor.text)
            .get(index)
            .copied()
        else {
            return;
        };
        let mark = if checked { "x" } else { " " };
        self.editor.undo_group(|editor| {
            editor.set_selection(marker + 1, marker + 2);
            editor.insert(mark);
        });
        self.on_text_changed();
        tx.focus("editor", false);
    }

    pub fn format_json(&mut self, tx: &mut Tx) {
        let (anchor, focus) = self.editor.range();
        let (start, end) = if anchor == focus {
            (0, self.editor.text.len())
        } else {
            (anchor, focus)
        };
        let source = self.editor.text[start..end].trim().to_string();
        if source.is_empty() {
            return;
        }
        match serde_json::from_str::<serde_json::Value>(&source) {
            Ok(value) => {
                let pretty = serde_json::to_string_pretty(&value).unwrap_or(source);
                self.editor.undo_group(|editor| {
                    editor.set_selection(start, end);
                    editor.insert(&pretty);
                    editor.set_caret(start + pretty.len());
                });
                self.on_text_changed();
                tx.focus("editor", false);
            }
            Err(err) => self.error = Some(format!("JSON inválido: {err}")),
        }
    }

    /// Where toolbar and dialog edits go: the source buffer, or the active Hybrid block.
    /// `None` in Hybrid with no block selected, so toolbar actions do not edit hidden text.
    pub fn edit_target(&self) -> Option<EditTarget> {
        match self.mode {
            Mode::Hybrid => self.hybrid_active.map(EditTarget::HybridBlock),
            _ => Some(EditTarget::Source),
        }
    }

    /// Where paste/drop/imports go even when Hybrid has no block active.
    pub fn insert_target(&self) -> EditTarget {
        self.edit_target().unwrap_or(EditTarget::Source)
    }

    pub fn active_edit(&self) -> Option<&TextEdit> {
        match self.edit_target()? {
            EditTarget::Source => Some(&self.editor),
            EditTarget::HybridBlock(_) => Some(&self.hybrid_edit),
        }
    }

    fn active_edit_mut(&mut self) -> Option<&mut TextEdit> {
        match self.edit_target()? {
            EditTarget::Source => Some(&mut self.editor),
            EditTarget::HybridBlock(_) => Some(&mut self.hybrid_edit),
        }
    }

    fn active_focus_key(&self) -> &'static str {
        match self.edit_target() {
            Some(EditTarget::HybridBlock(_)) => "hybrid-editor",
            _ => "editor",
        }
    }

    fn target_focus_key(target: EditTarget) -> &'static str {
        match target {
            EditTarget::HybridBlock(_) => "hybrid-editor",
            EditTarget::Source => "editor",
        }
    }

    fn target_changed(&mut self, target: EditTarget) {
        match target {
            EditTarget::Source => self.on_text_changed(),
            EditTarget::HybridBlock(_) => self.hybrid_changed(),
        }
    }

    /// Insert text at the active caret/selection. Used by drops, imports, and image dialogs.
    pub fn insert_into_target(&mut self, target: EditTarget, text: &str, tx: &mut Tx) {
        match target {
            EditTarget::Source => {
                self.editor.insert(text);
                self.on_text_changed();
            }
            EditTarget::HybridBlock(_) => {
                self.hybrid_edit.insert(text);
                self.hybrid_changed();
            }
        }
        tx.focus(Self::target_focus_key(target), false);
    }

    pub fn apply_format(&mut self, format: Format, tx: &mut Tx) {
        if self.current.is_none() {
            return;
        }
        if matches!(format, Format::Undo | Format::Redo) {
            if matches!(format, Format::Undo) {
                self.undo(tx);
            } else {
                self.redo(tx);
            }
            return;
        }
        let Some(target) = self.edit_target() else {
            return;
        };
        if let Some(edit) = self.active_edit_mut() {
            format::apply(edit, format);
        }
        self.target_changed(target);
        tx.focus(self.active_focus_key(), false);
    }

    /// Undo on the document buffer, then refresh the active Hybrid block from it.
    pub fn undo(&mut self, tx: &mut Tx) {
        self.editor.undo();
        self.after_history_step(tx);
    }

    /// Redo on the document buffer, then refresh the active Hybrid block from it.
    pub fn redo(&mut self, tx: &mut Tx) {
        self.editor.redo();
        self.after_history_step(tx);
    }

    fn after_history_step(&mut self, tx: &mut Tx) {
        let key = if self.mode == Mode::Hybrid && self.hybrid_active.is_some() {
            self.sync_hybrid_from_editor();
            "hybrid-editor"
        } else {
            "editor"
        };
        self.on_text_changed();
        tx.focus_when_shown(key, false);
    }

    /// Re-read the active block after the document buffer changed outside the block editor.
    fn sync_hybrid_from_editor(&mut self) {
        let Some(active) = self.hybrid_active else {
            return;
        };
        let front = crate::frontmatter::parse(&self.editor.text);
        let base = front.as_ref().map(|front| front.range.end).unwrap_or(0);
        let source = &self.editor.text[base..];
        let ranges = crate::blocks::ranges(source);
        let Some(range) = ranges.get(active) else {
            self.hybrid_active = None;
            return;
        };
        let text = source[range.clone()].to_string();
        let caret = self.hybrid_edit.range().0.min(text.len());
        let mut edit = rich_editor(text);
        edit.set_caret(caret);
        self.hybrid_edit = edit;
        self.style_hybrid();
        self.hybrid_range = (base + range.start, base + range.end);
    }

    /// Enter in Source/Hybrid, with Markdown list continuation like Obsidian.
    pub fn newline(&mut self, tx: &mut Tx) {
        let Some(target) = self.edit_target() else {
            return;
        };
        let editor = match target {
            EditTarget::Source => &mut self.editor,
            EditTarget::HybridBlock(_) => &mut self.hybrid_edit,
        };
        let caret = editor.range().0;
        let text = editor.text.clone();
        let line_start = text[..caret].rfind('\n').map(|at| at + 1).unwrap_or(0);
        let before = &text[line_start..caret];
        let indent_len = before.len() - before.trim_start().len();
        let indent = &before[..indent_len];
        let rest = before.trim_start();
        let line_end = text[caret..]
            .find('\n')
            .map(|at| caret + at)
            .unwrap_or(text.len());
        let after = &text[caret..line_end];
        if let Some((marker, empty)) = continuation(rest) {
            if empty && after.trim().is_empty() {
                editor.set_selection(line_start, caret);
                editor.insert("");
            } else {
                editor.insert(&format!("\n{indent}{marker}"));
            }
        } else {
            editor.insert("\n");
        }
        self.target_changed(target);
        tx.focus(Self::target_focus_key(target), false);
    }

    pub fn open_note_link_dialog(&mut self) {
        let Some(target) = self.edit_target() else {
            return;
        };
        self.note_link_dialog = Some(NoteLinkDialog {
            target,
            query: TextEdit::new(""),
            display: TextEdit::new(""),
            selected: 0,
        });
    }

    pub fn note_link_results(&self) -> Vec<&NoteMeta> {
        let Some(dialog) = &self.note_link_dialog else {
            return Vec::new();
        };
        let query = dialog.query.text.to_lowercase();
        let mut scored: Vec<(i32, &NoteMeta)> = self
            .notes
            .iter()
            .filter_map(|note| note_score(&query, note).map(|score| (score, note)))
            .collect();
        scored.sort_by_key(|(score, note)| (-*score, note.title.to_lowercase()));
        scored.into_iter().take(12).map(|(_, note)| note).collect()
    }

    pub fn submit_note_link(&mut self, tx: &mut Tx) {
        let Some(dialog) = &self.note_link_dialog else {
            return;
        };
        let results = self.note_link_results();
        let target = results
            .get(dialog.selected)
            .map(|note| self.link_target(note))
            .or_else(|| {
                let query = dialog.query.text.trim();
                (!query.is_empty()).then(|| query.to_string())
            });
        let display = dialog.display.text.trim().to_string();
        let target = target.unwrap_or_default();
        if target.is_empty() {
            return;
        }
        let dialog = self.note_link_dialog.take().expect("note link dialog open");
        if let Some(edit) = self.active_edit_for(dialog.target) {
            crate::format::insert_wikilink(edit, &target, &display);
            self.target_changed(dialog.target);
        }
        tx.focus(Self::target_focus_key(dialog.target), false);
    }

    pub fn open_link_dialog(&mut self) {
        let Some(target) = self.edit_target() else {
            return;
        };
        let label = self
            .active_edit()
            .map(|edit| {
                let (a, b) = edit.range();
                edit.text[a..b].to_string()
            })
            .unwrap_or_default();
        self.link_dialog = Some(LinkDialog {
            target,
            label: TextEdit::new(label),
            url: TextEdit::new(""),
        });
    }

    pub fn open_image_dialog(&mut self) {
        let Some(target) = self.edit_target() else {
            return;
        };
        self.image_dialog = Some(ImageDialog {
            target,
            tab: ImageTab::File,
            file: None,
            url: TextEdit::new(""),
            alt: TextEdit::new(""),
        });
    }

    pub fn open_code_dialog(&mut self) {
        let Some(target) = self.edit_target() else {
            return;
        };
        self.code_dialog = Some(CodeDialog {
            target,
            language: TextEdit::new(""),
        });
    }

    pub fn submit_code(&mut self, tx: &mut Tx) {
        let Some(dialog) = self.code_dialog.take() else {
            return;
        };
        let language = dialog.language.text.trim().to_string();
        if let Some(edit) = self.active_edit_for(dialog.target) {
            crate::format::insert_code_block(edit, &language);
        }
        self.target_changed(dialog.target);
        tx.focus(Self::target_focus_key(dialog.target), false);
    }

    pub fn open_find(&mut self, tx: &mut Tx) {
        if self.current.is_none() {
            return;
        }
        if self.mode != Mode::Source {
            self.set_mode(Mode::Source);
        }
        if self.find.is_none() {
            self.find = Some(FindState {
                query: TextEdit::new(""),
                replacement: TextEdit::new(""),
                matches: Vec::new(),
                current: 0,
                show_replace: false,
                case_sensitive: false,
                whole_word: false,
            });
        }
        tx.focus_when_shown("find-query", false);
    }

    pub fn close_find(&mut self) {
        self.find = None;
    }

    pub fn find_changed(&mut self) {
        let (query, case_sensitive, whole_word) = self
            .find
            .as_ref()
            .map(|find| {
                (
                    find.query.text.clone(),
                    find.case_sensitive,
                    find.whole_word,
                )
            })
            .unwrap_or_default();
        let matches = find_matches(&self.editor.text, &query, case_sensitive, whole_word);
        if let Some(find) = &mut self.find {
            find.matches = matches;
            find.current = 0;
        }
        self.select_find_match();
    }

    pub fn find_step(&mut self, delta: isize) {
        let Some(find) = &mut self.find else {
            return;
        };
        if find.matches.is_empty() {
            return;
        }
        let len = find.matches.len() as isize;
        find.current = (find.current as isize + delta).rem_euclid(len) as usize;
        self.select_find_match();
    }

    fn select_find_match(&mut self) {
        let Some(find) = &self.find else {
            return;
        };
        let Some(&(start, end)) = find.matches.get(find.current) else {
            return;
        };
        self.editor.set_selection(start, end);
    }

    pub fn replace_find(&mut self, tx: &mut Tx) {
        let Some(find) = &self.find else {
            return;
        };
        let Some(&(start, end)) = find.matches.get(find.current) else {
            return;
        };
        let replacement = find.replacement.text.clone();
        self.editor.undo_group(|editor| {
            editor.set_selection(start, end);
            editor.insert(&replacement);
        });
        self.on_text_changed();
        self.find_changed();
        tx.focus_when_shown("find-replace", false);
    }

    pub fn replace_all_find(&mut self, tx: &mut Tx) {
        let Some(find) = &self.find else {
            return;
        };
        let matches = find.matches.clone();
        if matches.is_empty() {
            return;
        }
        let replacement = find.replacement.text.clone();
        self.editor.undo_group(|editor| {
            for (start, end) in matches.iter().rev() {
                editor.set_selection(*start, *end);
                editor.insert(&replacement);
            }
        });
        self.on_text_changed();
        self.find_changed();
        tx.focus_when_shown("find-query", false);
    }

    pub fn submit_link(&mut self, tx: &mut Tx) {
        let Some(dialog) = self.link_dialog.take() else {
            return;
        };
        let url = dialog.url.text.trim().to_string();
        if url.is_empty() {
            self.link_dialog = Some(dialog);
            return;
        }
        let label = dialog.label.text.trim().to_string();
        let Some(edit) = self.active_edit_for(dialog.target) else {
            return;
        };
        crate::format::insert_link(edit, &label, &url);
        self.target_changed(dialog.target);
        tx.focus(Self::target_focus_key(dialog.target), false);
    }

    pub fn submit_image(&mut self, tx: &mut Tx) {
        let Some(dialog) = self.image_dialog.take() else {
            return;
        };
        let alt = dialog.alt.text.trim().to_string();
        match dialog.tab {
            ImageTab::Url => {
                let url = dialog.url.text.trim().to_string();
                if url.is_empty() {
                    self.image_dialog = Some(dialog);
                    return;
                }
                if let Some(edit) = self.active_edit_for(dialog.target) {
                    crate::format::insert_image(edit, &alt, &url);
                }
                self.target_changed(dialog.target);
                tx.focus(Self::target_focus_key(dialog.target), false);
            }
            ImageTab::File => {
                let Some(path) = dialog.file else {
                    self.image_dialog = Some(dialog);
                    return;
                };
                let dir = self.note_dir();
                self.pending_image = Some(PendingImage {
                    target: dialog.target,
                });
                self.io.send(Command::ImportImage { path, dir, alt });
            }
        }
    }

    fn active_edit_for(&mut self, target: EditTarget) -> Option<&mut TextEdit> {
        match target {
            EditTarget::Source => Some(&mut self.editor),
            EditTarget::HybridBlock(_) => Some(&mut self.hybrid_edit),
        }
    }

    pub fn copy_text_selection(&mut self, tx: &mut Tx) {
        let Some(edit) = self.active_edit() else {
            return;
        };
        let (a, b) = edit.range();
        if a < b {
            tx.copy(edit.text[a..b].to_string());
        }
    }

    pub fn cut_text_selection(&mut self, tx: &mut Tx) {
        let Some(target) = self.edit_target() else {
            return;
        };
        let Some(edit) = self.active_edit() else {
            return;
        };
        let (a, b) = edit.range();
        if a >= b {
            return;
        }
        let text = edit.text[a..b].to_string();
        tx.copy(text);
        if let Some(edit) = self.active_edit_for(target) {
            edit.set_selection(a, b);
            edit.insert("");
        }
        self.target_changed(target);
        tx.focus(Self::target_focus_key(target), false);
    }

    pub fn paste_text_selection(&mut self, tx: &mut Tx) {
        let Some(target) = self.edit_target() else {
            return;
        };
        tx.read_clipboard(move |s: &mut State, content, tx| {
            let text = content.text().to_string();
            if text.is_empty() {
                return;
            }
            if let Some(edit) = s.active_edit_for(target) {
                edit.insert(&text);
            }
            s.target_changed(target);
            tx.focus(Self::target_focus_key(target), false);
        });
    }

    pub fn select_all_text(&mut self, tx: &mut Tx) {
        let Some(target) = self.edit_target() else {
            return;
        };
        if let Some(edit) = self.active_edit_for(target) {
            let len = edit.text.len();
            edit.set_selection(0, len);
        }
        tx.focus(Self::target_focus_key(target), false);
    }

    /// Parent folder of the current note, relative to the vault root (`""` at the root).
    pub fn note_dir(&self) -> String {
        self.current
            .as_deref()
            .and_then(|path| path.rsplit_once('/'))
            .map(|(dir, _)| dir.to_string())
            .unwrap_or_default()
    }

    pub fn highlight_editor(&mut self) {
        let text = self.editor.text.clone();
        if text.is_empty() {
            self.editor.set_marks(Vec::new());
            return;
        }
        let dark = self.dark(self.system_dark.get());
        let theme = rune_kit::syntax::SyntaxTheme::neutral(dark);
        let highlights = rune_kit::syntax::highlight(Some("markdown"), &text);
        let mut marks: Vec<MarkRange> = highlights
            .iter()
            .filter(|(range, _)| range.start < range.end && range.end <= text.len())
            .map(|(range, paint)| {
                let hex = theme.paint(*paint).hex();
                MarkRange::new(range.clone(), Mark::Color(hex[..7].to_string()))
            })
            .collect();
        if self.mode == Mode::Source && self.live_source {
            let p = crate::theme::palette(dark, self.accent);
            let background = p.editor.hex();
            let accent = p.accent.hex();
            marks.extend(inline_marks(
                &text,
                self.editor.range().0,
                &background[..7],
                &accent[..7],
            ));
        }
        self.editor.set_marks(marks);
        if self.mode == Mode::Source {
            let caret = self.editor.range().0.min(self.editor.text.len());
            self.live_line = Some(self.editor.text[..caret].matches('\n').count());
        } else {
            self.live_line = None;
        }
    }

    pub fn on_text_changed(&mut self) {
        let Some(_path) = self.current.clone() else {
            return;
        };
        self.tree_focus = false;
        self.edit_rev += 1;
        self.dirty = true;
        self.gutter_dirty = self.line_numbers && self.wrap_lines;
        self.save_due = Some(Instant::now() + Duration::from_millis(420));
        self.highlight_due = Some(Instant::now() + Duration::from_millis(60));
        self.refresh_link_popup();
    }

    /// Send the pending autosave now.
    pub fn flush_save(&mut self) {
        if self.save_due.is_none() {
            return;
        }
        self.save_due = None;
        let Some(path) = self.current.clone() else {
            return;
        };
        self.io.send(Command::Write {
            path,
            text: self.editor.text.clone(),
            rev: self.edit_rev,
        });
    }

    /// Re-run live-preview marks when the caret moves to another source line.
    pub fn caret_moved(&mut self) {
        if self.mode == Mode::Source {
            let caret = self.editor.range().0.min(self.editor.text.len());
            let line = self.editor.text[..caret].matches('\n').count();
            if self.live_line != Some(line) {
                self.highlight_editor();
            }
        }
        self.refresh_link_popup();
    }

    pub fn refresh_link_popup(&mut self) {
        let (anchor, focus) = self.editor.range();
        if anchor != focus {
            self.link_popup = None;
            return;
        }
        let before = &self.editor.text[..anchor];
        let Some(start) = before.rfind("[[") else {
            self.link_popup = None;
            return;
        };
        let query = &before[start + 2..];
        if query.contains(']') || query.contains('|') || query.contains('\n') || query.len() > 80 {
            self.link_popup = None;
            return;
        }
        let selected = self
            .link_popup
            .as_ref()
            .filter(|popup| popup.start == start)
            .map(|popup| popup.selected)
            .unwrap_or(0);
        self.link_popup = Some(LinkPopup {
            start,
            query: query.trim().to_string(),
            selected,
        });
    }

    pub fn link_results(&self) -> Vec<&NoteMeta> {
        let Some(popup) = &self.link_popup else {
            return Vec::new();
        };
        let query = popup.query.to_lowercase();
        let mut scored: Vec<(i32, &NoteMeta)> = self
            .notes
            .iter()
            .filter_map(|note| note_score(&query, note).map(|score| (score, note)))
            .collect();
        scored.sort_by_key(|(score, note)| (-*score, note.title.to_lowercase()));
        scored.into_iter().take(8).map(|(_, note)| note).collect()
    }

    pub fn link_option_count(&self) -> usize {
        let results = self.link_results().len();
        if results == 0
            && self
                .link_popup
                .as_ref()
                .is_some_and(|popup| !popup.query.is_empty())
        {
            1
        } else {
            results
        }
    }

    pub fn link_target(&self, note: &NoteMeta) -> String {
        let same = self
            .notes
            .iter()
            .filter(|other| other.title.eq_ignore_ascii_case(&note.title))
            .count();
        if same <= 1 {
            note.title.clone()
        } else {
            note.path.trim_end_matches(".md").to_string()
        }
    }

    pub fn link_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if self.link_popup.is_none() {
            return false;
        }
        let count = self.link_option_count();
        match ev.key {
            Key::Escape => {
                self.link_popup = None;
                true
            }
            Key::Up | Key::Down if count > 0 => {
                if let Some(popup) = &mut self.link_popup {
                    popup.selected = if ev.key == Key::Up {
                        (popup.selected + count - 1) % count
                    } else {
                        (popup.selected + 1) % count
                    };
                }
                true
            }
            Key::Enter | Key::Tab if count > 0 => {
                let chosen = self
                    .link_popup
                    .as_ref()
                    .map(|popup| popup.selected)
                    .unwrap_or(0)
                    .min(count.saturating_sub(1));
                let results = self.link_results();
                let target = results.get(chosen).map(|note| self.link_target(note));
                self.accept_link(target, tx);
                true
            }
            _ => false,
        }
    }

    pub fn accept_link(&mut self, target: Option<String>, tx: &mut Tx) {
        let Some(popup) = self.link_popup.take() else {
            return;
        };
        let target = target.or_else(|| {
            if popup.query.is_empty() {
                None
            } else {
                Some(popup.query.clone())
            }
        });
        let Some(target) = target else { return };
        let (anchor, _) = self.editor.range();
        let replacement = format!("[[{target}]]");
        self.editor.undo_group(|editor| {
            editor.set_selection(popup.start, anchor);
            editor.insert(&replacement);
            editor.set_caret(popup.start + replacement.len());
        });
        self.on_text_changed();
        tx.focus("editor", false);
    }

    pub fn request_embeds(&mut self) {
        for (target, _) in wikilink::embeds(&self.editor.text) {
            let Some(path) = self.resolve(&target) else {
                continue;
            };
            if !self.embeds.contains_key(&path) {
                self.embeds.insert(path.clone(), String::new());
                self.io.send(Command::ReadEmbed { path });
            }
        }
    }

    pub fn request_images(&mut self) {
        let Some(note) = self.current.clone() else {
            return;
        };
        if self.images.len() > 256 {
            let prefix = format!("{note}\u{1f}");
            self.images.retain(|key, _| key.starts_with(&prefix));
        }
        let note_dir = note
            .rsplit_once('/')
            .map(|(dir, _)| dir)
            .unwrap_or("")
            .to_string();
        for src in wikilink::image_sources(&self.editor.text) {
            let key = image_key(&note, &src);
            if self.images.contains_key(&key) {
                continue;
            }
            self.images.insert(key.clone(), NoteImage::default());
            self.io.send(Command::LoadImage {
                key,
                src,
                note: note_dir.clone(),
            });
        }
    }

    pub fn save_now(&mut self) {
        self.save_due = None;
        let Some(path) = self.current.clone() else {
            return;
        };
        self.io.send(Command::Write {
            path,
            text: self.editor.text.clone(),
            rev: self.edit_rev,
        });
    }

    pub fn dismiss_external_change(&mut self) {
        self.external_change = None;
    }

    pub fn reload_external_change(&mut self, tx: &mut Tx) {
        let Some(path) = self.current.clone() else {
            return;
        };
        self.external_change = None;
        self.save_due = None;
        self.loading = true;
        self.open_req += 1;
        let req = self.open_req;
        self.io.send(Command::Read { path, req });
        tx.focus_when_shown("editor", false);
    }

    pub fn new_note(&mut self) {
        if self.root.is_none() {
            return;
        }
        self.new_tab_pending = true;
        let name = self.t().untitled.to_string();
        self.create_named(&name);
    }

    pub fn new_note_in(&mut self, folder: &str) {
        if self.root.is_none() {
            return;
        }
        self.new_tab_pending = true;
        let name = self.t().untitled;
        let name = if folder.is_empty() {
            name.to_string()
        } else {
            format!("{folder}/{name}")
        };
        self.create_named(&name);
    }

    pub fn open_switcher(&mut self) {
        self.settings_open = false;
        self.menu = None;
        self.rename = None;
        self.confirm = None;
        self.switcher = Some(Switcher {
            query: TextEdit::new(""),
        });
    }

    pub fn open_trash(&mut self) {
        self.settings_open = false;
        self.switcher = None;
        self.menu = None;
        self.search = None;
        self.palette = None;
        self.trash_open = true;
        self.io.send(Command::ListTrash);
    }

    pub fn close_trash(&mut self) {
        self.trash_open = false;
        self.trash_entries.clear();
    }

    pub fn restore_trash(&mut self, id: &str) {
        self.io.send(Command::RestoreTrash { id: id.to_string() });
    }

    pub fn empty_trash(&mut self) {
        self.io.send(Command::EmptyTrash);
    }

    pub fn open_history(&mut self) {
        let Some(path) = self.current.clone() else {
            return;
        };
        self.history_path = path.clone();
        self.history_open = true;
        self.io.send(Command::ListHistory { path });
    }

    pub fn close_history(&mut self) {
        self.history_open = false;
        self.history_entries.clear();
    }

    pub fn restore_history(&mut self, id: u64) {
        if self.history_path.is_empty() {
            return;
        }
        self.io.send(Command::RestoreHistory {
            path: self.history_path.clone(),
            id,
        });
    }

    pub fn search_tag(&mut self, tag: &str) {
        self.open_search();
        if let Some(search) = &mut self.search {
            search.query = TextEdit::new(format!("#{tag}"));
        }
        self.search_changed();
    }

    pub fn open_bases(&mut self) {
        self.settings_open = false;
        self.switcher = None;
        self.menu = None;
        self.bases_open = true;
    }

    pub fn close_bases(&mut self) {
        self.bases_open = false;
    }

    pub fn bases_notes(&self) -> Vec<&NoteMeta> {
        let query = self.bases_query.text.trim().to_lowercase();
        let mut notes: Vec<&NoteMeta> = self
            .notes
            .iter()
            .filter(|note| {
                query.is_empty()
                    || note.title.to_lowercase().contains(&query)
                    || note.path.to_lowercase().contains(&query)
                    || note
                        .tags
                        .iter()
                        .any(|tag| tag.to_lowercase().contains(&query))
                    || note
                        .aliases
                        .iter()
                        .any(|alias| alias.to_lowercase().contains(&query))
            })
            .collect();
        notes.sort_by_key(|note| std::cmp::Reverse(note.modified));
        notes
    }

    pub fn tag_counts(&self) -> Vec<(String, usize)> {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for note in &self.notes {
            for tag in &note.tags {
                *counts.entry(tag.clone()).or_default() += 1;
            }
        }
        let mut out: Vec<(String, usize)> = counts.into_iter().collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out
    }

    pub fn open_search(&mut self) {
        self.settings_open = false;
        self.switcher = None;
        self.menu = None;
        self.link_popup = None;
        self.search = Some(SearchState {
            query: TextEdit::new(""),
            replace: TextEdit::new(""),
            confirm_replace: false,
            req: 0,
            hits: Vec::new(),
            selected: 0,
            loading: false,
            scope: None,
        });
        self.search_changed();
    }

    pub fn open_tag_search(&mut self, tag: &str) {
        self.open_search();
        if let Some(search) = &mut self.search {
            search.query = TextEdit::new(format!("#{tag}"));
        }
        self.search_changed();
    }

    pub fn search_changed(&mut self) {
        let Some(search) = &mut self.search else {
            return;
        };
        search.req += 1;
        search.loading = true;
        search.selected = 0;
        search.confirm_replace = false;
        let req = search.req;
        let query = search.query.text.clone();
        let scope = search.scope.clone();
        self.io.send(Command::Search { query, req, scope });
    }

    pub fn replace_all(&mut self, _tx: &mut Tx) {
        let Some(search) = &mut self.search else {
            return;
        };
        let query = search.query.text.trim().to_string();
        if query.is_empty() {
            return;
        }
        if !search.confirm_replace {
            search.confirm_replace = true;
            return;
        }
        search.confirm_replace = false;
        let replacement = search.replace.text.clone();
        let scope = search.scope.clone();
        self.save_now();
        self.status = Status::Replacing;
        self.io.send(Command::ReplaceAll {
            query,
            replacement,
            scope,
        });
    }

    pub fn search_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let Some(search) = &self.search else {
            return false;
        };
        let count = search.hits.len();
        match ev.key {
            Key::Escape => {
                self.search = None;
                true
            }
            Key::Up | Key::Down if count > 0 => {
                if let Some(search) = &mut self.search {
                    search.selected = if ev.key == Key::Up {
                        (search.selected + count - 1) % count
                    } else {
                        (search.selected + 1) % count
                    };
                }
                true
            }
            Key::Enter if count > 0 => {
                let path = self
                    .search
                    .as_ref()
                    .and_then(|search| search.hits.get(search.selected))
                    .map(|hit| hit.path.clone());
                if let Some(path) = path {
                    self.search = None;
                    self.open_note(&path, tx);
                }
                true
            }
            _ => false,
        }
    }

    pub fn current_tags(&self) -> Vec<String> {
        self.current_meta()
            .map(|note| note.tags.clone())
            .unwrap_or_default()
    }

    pub fn all_tags(&self) -> Vec<(String, usize)> {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for note in &self.notes {
            for tag in &note.tags {
                *counts.entry(tag.clone()).or_default() += 1;
            }
        }
        let mut tags: Vec<(String, usize)> = counts.into_iter().collect();
        tags.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        tags
    }

    pub fn switcher_results(&self) -> Vec<&NoteMeta> {
        let Some(switcher) = &self.switcher else {
            return Vec::new();
        };
        let query = switcher.query.text.trim().to_lowercase();
        let mut scored: Vec<(i32, &NoteMeta)> = self
            .notes
            .iter()
            .filter_map(|note| note_score(&query, note).map(|score| (score, note)))
            .collect();
        scored.sort_by_key(|(score, note)| (-*score, note.title.to_lowercase()));
        scored.into_iter().take(8).map(|(_, note)| note).collect()
    }

    pub fn backlinks(&self) -> Vec<&NoteMeta> {
        let Some(current) = self.current_meta() else {
            return Vec::new();
        };
        self.backlinks_for(&current.path)
    }

    pub fn backlinks_for(&self, path: &str) -> Vec<&NoteMeta> {
        let Some(current) = self.notes.iter().find(|note| note.path == path) else {
            return Vec::new();
        };
        let stem = current.title.to_lowercase();
        let path = current.path.trim_end_matches(".md").to_lowercase();
        self.notes
            .iter()
            .filter(|note| note.path != current.path)
            .filter(|note| {
                note.links.iter().any(|link| {
                    let link = link.trim_end_matches(".md");
                    link == stem
                        || link == path
                        || current
                            .aliases
                            .iter()
                            .any(|alias| alias.to_lowercase() == link)
                })
            })
            .collect()
    }

    pub fn outgoing(&self) -> Vec<&NoteMeta> {
        let Some(current) = self.current_meta() else {
            return Vec::new();
        };
        self.outgoing_for(&current.path)
    }

    pub fn outgoing_for(&self, path: &str) -> Vec<&NoteMeta> {
        let Some(current) = self.notes.iter().find(|note| note.path == path) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for link in &current.links {
            if let Some(note) = self.notes.iter().find(|n| {
                let path = n.path.trim_end_matches(".md").to_lowercase();
                path == *link
                    || n.title.to_lowercase() == *link
                    || n.aliases.iter().any(|alias| alias.to_lowercase() == *link)
            }) && !out.iter().any(|n: &&NoteMeta| n.path == note.path)
            {
                out.push(note);
            }
        }
        out
    }

    pub fn current_meta(&self) -> Option<&NoteMeta> {
        let current = self.current.as_ref()?;
        self.notes.iter().find(|n| &n.path == current)
    }

    pub fn word_count(&self) -> usize {
        self.editor.text.split_whitespace().count()
    }

    pub fn row_visible(&self, i: usize) -> bool {
        let mut parent = self.rows.get(i).and_then(|r| r.parent);
        while let Some(ix) = parent {
            let row = &self.rows[ix];
            if row.is_dir && !self.expanded.contains(&row.path) {
                return false;
            }
            parent = row.parent;
        }
        true
    }

    fn visible_rows(&self) -> Vec<usize> {
        (0..self.rows.len())
            .filter(|index| self.row_visible(*index))
            .collect()
    }

    pub fn focus_tree(&mut self, tx: &mut Tx) {
        let visible = self.visible_rows();
        let Some(&first) = visible.first() else {
            return;
        };
        let cursor = self
            .tree_cursor
            .clone()
            .filter(|path| self.rows.iter().any(|row| &row.path == path))
            .or_else(|| self.current.clone())
            .filter(|path| self.rows.iter().any(|row| &row.path == path))
            .unwrap_or_else(|| self.rows[first].path.clone());
        self.tree_focus = true;
        self.tree_cursor = Some(cursor.clone());
        tx.focus_when_shown(format!("row-{cursor}"), false);
    }

    pub fn tree_move(&mut self, delta: isize, tx: &mut Tx) {
        let visible = self.visible_rows();
        if visible.is_empty() {
            return;
        }
        let current = self
            .tree_cursor
            .as_deref()
            .and_then(|path| {
                visible
                    .iter()
                    .position(|index| self.rows[*index].path == path)
            })
            .unwrap_or(0);
        let next = (current as isize + delta).clamp(0, visible.len() as isize - 1) as usize;
        let index = visible[next];
        let path = self.rows[index].path.clone();
        self.tree_cursor = Some(path.clone());
        tx.focus_when_shown(format!("row-{path}"), false);
    }

    pub fn tree_expand(&mut self, tx: &mut Tx) {
        let Some(index) = self
            .tree_cursor
            .as_deref()
            .and_then(|path| self.rows.iter().position(|row| row.path == path))
        else {
            return;
        };
        let row = &self.rows[index];
        if row.is_dir {
            let path = row.path.clone();
            if self.expanded.insert(path) {
                return;
            }
            self.tree_move(1, tx);
        }
    }

    pub fn tree_collapse(&mut self, tx: &mut Tx) {
        let Some(index) = self
            .tree_cursor
            .as_deref()
            .and_then(|path| self.rows.iter().position(|row| row.path == path))
        else {
            return;
        };
        let row = &self.rows[index];
        if row.is_dir && self.expanded.remove(&row.path) {
            return;
        }
        if let Some(parent) = row.parent {
            let path = self.rows[parent].path.clone();
            self.tree_cursor = Some(path.clone());
            tx.focus_when_shown(format!("row-{path}"), false);
        }
    }

    pub fn tree_enter(&mut self, tx: &mut Tx) {
        let Some(path) = self.tree_cursor.clone() else {
            return;
        };
        let Some(row) = self.rows.iter().find(|row| row.path == path) else {
            return;
        };
        if row.is_dir {
            self.toggle_dir(&path);
        } else if row.is_board {
            self.open_board_file(&path);
        } else {
            self.open_note(&path, tx);
        }
    }

    pub fn toggle_dir(&mut self, path: &str) {
        if !self.expanded.remove(path) {
            self.expanded.insert(path.to_string());
        }
    }

    pub fn rebuild_rows(&mut self) {
        self.rows = build_rows(&self.notes, &self.board_files, &self.dirs, &self.pinned);
    }

    pub fn is_pinned(&self, path: &str) -> bool {
        self.pinned.contains(path)
    }

    pub fn toggle_pin(&mut self, path: &str) {
        if !self.pinned.remove(path) {
            self.pinned.insert(path.to_string());
        }
        self.rebuild_rows();
        self.save_pins();
    }

    pub fn icon_color(&self, path: &str) -> Option<usize> {
        self.icon_colors.get(path).copied()
    }

    pub fn set_icon_color(&mut self, path: &str, color: Option<usize>) {
        match color {
            Some(index) => {
                self.icon_colors.insert(path.to_string(), index);
            }
            None => {
                self.icon_colors.remove(path);
            }
        }
        self.menu = None;
        self.save_icon_colors();
    }

    fn save_pins(&mut self) {
        let Some(root) = &self.root else { return };
        let mut pins: Vec<String> = self.pinned.iter().cloned().collect();
        pins.sort();
        let _ = self.prefs.set(&format!("pinned:{}", root.display()), &pins);
    }

    fn save_icon_colors(&mut self) {
        let Some(root) = &self.root else { return };
        let _ = self
            .prefs
            .set(&format!("colors:{}", root.display()), &self.icon_colors);
    }

    fn load_vault_view(&mut self) {
        let Some(root) = &self.root else { return };
        let pins: Vec<String> = self
            .prefs
            .get::<Vec<String>>(&format!("pinned:{}", root.display()))
            .unwrap_or_default();
        self.pinned = pins.into_iter().collect();
        self.icon_colors = self
            .prefs
            .get::<HashMap<String, usize>>(&format!("colors:{}", root.display()))
            .unwrap_or_default();
    }

    pub fn vault_name(&self) -> String {
        self.root
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Vault".into())
    }

    fn expand_parents(&mut self, path: &str) {
        let mut base = String::new();
        let parts: Vec<&str> = path.split('/').collect();
        for part in &parts[..parts.len().saturating_sub(1)] {
            if !base.is_empty() {
                base.push('/');
            }
            base.push_str(part);
            self.expanded.insert(base.clone());
        }
    }

    fn apply(&mut self, event: Event, tx: &mut Tx) {
        match event {
            Event::Vault {
                root,
                notes,
                boards,
                dirs,
            } => {
                let switched = self.root.as_deref() != Some(root.as_path());
                if switched {
                    self.tabs.clear();
                    self.parked.clear();
                    self.active_tab = 0;
                    self.current = None;
                    self.editor = rich_editor("");
                    self.invalidate_gutter();
                    self.loading = false;
                    self.new_tab_pending = false;
                    self.history_back.clear();
                    self.history_forward.clear();
                }
                self.root = Some(root.clone());
                self.load_vault_view();
                self.notes = notes;
                self.dirs = dirs;
                let mut boards = boards;
                if self.board_open && !boards.contains(&self.board_file) {
                    boards.push(self.board_file.clone());
                    boards.sort_by_key(|name| name.to_lowercase());
                }
                self.board_files = boards;
                for board in self.board_files.clone() {
                    self.expand_parents(&board);
                }
                let paths: HashSet<String> = self.notes.iter().map(|n| n.path.clone()).collect();
                let active_path = self.tabs.get(self.active_tab).cloned();
                self.tabs.retain(|path| paths.contains(path));
                self.parked.retain(|path, _| paths.contains(path));
                if self.tabs.is_empty() {
                    self.active_tab = 0;
                    self.current = None;
                } else if let Some(active) = active_path
                    && let Some(index) = self.tabs.iter().position(|path| path == &active)
                {
                    self.active_tab = index;
                } else if self.active_tab >= self.tabs.len() {
                    self.active_tab = self.tabs.len() - 1;
                }
                self.rebuild_rows();
                self.loading = false;
                self.status = Status::Notes(self.notes.len());
                if let Some(current) = &self.current
                    && !self.notes.iter().any(|n| &n.path == current)
                {
                    self.current = None;
                }
                let display = root.display().to_string();
                let _ = self.prefs.set("last_vault", &display);
                self.recent.retain(|p| p != &display);
                self.recent.insert(0, display);
                self.recent.truncate(8);
                let _ = self.prefs.set("recent", &self.recent);
                if self.current.is_none() {
                    let target = self
                        .start_note
                        .take()
                        .filter(|path| paths.contains(path))
                        .or_else(|| self.last_note.clone().filter(|path| paths.contains(path)));
                    if let Some(target) = target {
                        self.open_note(&target, tx);
                    }
                }
                if !self.board_open
                    && let Some(board) = self.start_board.take()
                    && self.board_files.contains(&board)
                {
                    self.open_board_file(&board);
                }
                tx.set_title(format!("{} — Kyanote", self.vault_name()));
            }
            Event::Opened {
                path,
                text,
                created,
                req,
            } => {
                if req != self.open_req {
                    return;
                }
                if created && !self.notes.iter().any(|n| n.path == path) {
                    self.notes.push(NoteMeta::from_text(path.clone(), "", 0));
                    self.notes.sort_by_key(|n| n.path.to_lowercase());
                    self.expand_parents(&path);
                    self.rebuild_rows();
                }
                if self.new_tab_pending {
                    self.new_tab_pending = false;
                    if !self.tabs.contains(&path) {
                        self.tabs.push(path.clone());
                    }
                    self.active_tab = self
                        .tabs
                        .iter()
                        .position(|tab| tab == &path)
                        .unwrap_or(self.tabs.len().saturating_sub(1));
                } else if self.tabs.is_empty() {
                    self.tabs.push(path.clone());
                    self.active_tab = 0;
                } else {
                    self.tabs[self.active_tab] = path.clone();
                }
                self.current = Some(path.clone());
                self.editor = rich_editor(text);
                self.invalidate_gutter();
                self.highlight_editor();
                self.loading = false;
                self.dirty = false;
                self.external_change = None;
                self.save_due = None;
                self.edit_rev = 0;
                if let Some(anchor) = self.pending_anchor.take() {
                    self.jump_to_anchor(&anchor, tx);
                }
                self.status = Status::Saved;
                let _ = self.prefs.set("last_note", &path);
                if let Some(root) = &self.root {
                    let _ = self
                        .prefs
                        .set(&format!("last_note:{}", root.display()), &path);
                }
                self.request_images();
                self.request_embeds();
                tx.set_title(format!(
                    "{} — Kyanote",
                    path.rsplit('/').next().unwrap_or(&path)
                ));
                tx.focus("editor", false);
            }
            Event::Saved { path, links, rev } => {
                if let Some(note) = self.notes.iter_mut().find(|n| n.path == path) {
                    note.links = links;
                }
                if self.current.as_deref() == Some(path.as_str()) && rev >= self.edit_rev {
                    self.dirty = false;
                    self.status = Status::Saved;
                } else if let Some(tab) = self.parked.get_mut(&path)
                    && rev >= tab.edit_rev
                {
                    tab.dirty = false;
                }
            }
            Event::Renamed { from, to, notes } => {
                self.notes = notes;
                for tab in &mut self.tabs {
                    if tab == &from {
                        *tab = to.clone();
                    }
                }
                if let Some(parked) = self.parked.remove(&from) {
                    self.parked.insert(to.clone(), parked);
                }
                if self.pinned.remove(&from) {
                    self.pinned.insert(to.clone());
                }
                for path in self.pinned.iter().cloned().collect::<Vec<_>>() {
                    if let Some(rest) = path.strip_prefix(&format!("{from}/")) {
                        self.pinned.remove(&path);
                        self.pinned.insert(format!("{to}/{rest}"));
                    }
                }
                if let Some(color) = self.icon_colors.remove(&from) {
                    self.icon_colors.insert(to.clone(), color);
                }
                for (path, color) in self.icon_colors.clone() {
                    if let Some(rest) = path.strip_prefix(&format!("{from}/")) {
                        self.icon_colors.remove(&path);
                        self.icon_colors.insert(format!("{to}/{rest}"), color);
                    }
                }
                self.save_pins();
                self.save_icon_colors();
                if self.current.as_deref() == Some(from.as_str()) {
                    self.current = Some(to.clone());
                    let _ = self.prefs.set("last_note", &to);
                    tx.set_title(format!(
                        "{} — Kyanote",
                        to.rsplit('/').next().unwrap_or(&to)
                    ));
                }
                self.expand_parents(&to);
                self.rebuild_rows();
                self.status = Status::Saved;
                self.menu = None;
            }
            Event::FolderRenamed {
                from,
                to,
                notes,
                boards,
                dirs,
            } => {
                let prefix = format!("{from}/");
                let remap = |path: &str| -> Option<String> {
                    if path == from {
                        Some(to.clone())
                    } else {
                        path.strip_prefix(&prefix)
                            .map(|rest| format!("{to}/{rest}"))
                    }
                };
                for tab in &mut self.tabs {
                    if let Some(next) = remap(tab) {
                        *tab = next;
                    }
                }
                let parked: HashMap<String, ParkedTab> = std::mem::take(&mut self.parked)
                    .into_iter()
                    .map(|(path, tab)| (remap(&path).unwrap_or(path), tab))
                    .collect();
                self.parked = parked;
                self.pinned = std::mem::take(&mut self.pinned)
                    .into_iter()
                    .map(|path| remap(&path).unwrap_or(path))
                    .collect();
                self.icon_colors = std::mem::take(&mut self.icon_colors)
                    .into_iter()
                    .map(|(path, color)| (remap(&path).unwrap_or(path), color))
                    .collect();
                self.expanded = std::mem::take(&mut self.expanded)
                    .into_iter()
                    .map(|path| remap(&path).unwrap_or(path))
                    .collect();
                if let Some(current) = self.current.clone()
                    && let Some(next) = remap(&current)
                {
                    self.current = Some(next.clone());
                    let _ = self.prefs.set("last_note", &next);
                }
                if let Some(next) = remap(&self.history_path) {
                    self.history_path = next;
                }
                if let Some(split) = &mut self.split
                    && let Some(next) = remap(&split.path)
                {
                    split.path = next;
                }
                if let Some(next) = self.last_note.as_deref().and_then(remap) {
                    self.last_note = Some(next);
                }
                if let Some(next) = remap(&self.board_file) {
                    self.board_file = next;
                    let _ = self.prefs.set("board_file", &self.board_file);
                }
                self.notes = notes;
                self.board_files = boards;
                self.dirs = dirs;
                self.save_pins();
                self.save_icon_colors();
                self.rebuild_rows();
                self.status = Status::Saved;
                self.menu = None;
            }
            Event::BoardRenamed { from, to } => {
                for name in &mut self.board_files {
                    if *name == from {
                        *name = to.clone();
                    }
                }
                self.board_files.sort_by_key(|name| name.to_lowercase());
                if self.board_file == from {
                    self.board_file = to.clone();
                    let _ = self.prefs.set("board_file", &self.board_file);
                }
                self.expand_parents(&to);
                self.rebuild_rows();
            }
            Event::Deleted { path } => {
                let inside = |candidate: &str| {
                    candidate == path || candidate.starts_with(&format!("{path}/"))
                };
                self.board_files.retain(|name| !inside(name));
                self.dirs.retain(|dir| !inside(dir));
                if inside(&self.board_file) {
                    self.board_file = "board.excalidraw".into();
                    self.board_cards.clear();
                    self.board_selected = None;
                    self.board_open = false;
                    let _ = self.prefs.set("board_file", &self.board_file);
                }
                self.notes.retain(|n| !inside(&n.path));
                let was_active = self.current.as_deref().is_some_and(inside);
                let active_path = self.tabs.get(self.active_tab).cloned();
                self.pinned.retain(|pin| !inside(pin));
                self.icon_colors.retain(|key, _| !inside(key));
                self.save_pins();
                self.save_icon_colors();
                self.tabs.retain(|tab| !inside(tab));
                self.parked.retain(|key, _| !inside(key));
                if self.split.as_ref().is_some_and(|split| inside(&split.path)) {
                    self.split = None;
                }
                self.confirm = None;
                if self.tabs.is_empty() {
                    self.active_tab = 0;
                    self.current = None;
                    self.editor = rich_editor("");
                    self.invalidate_gutter();
                    self.loading = false;
                    self.dirty = false;
                } else if was_active {
                    self.current = None;
                    let target = self
                        .tabs
                        .get(self.active_tab)
                        .cloned()
                        .unwrap_or_else(|| self.tabs[self.tabs.len() - 1].clone());
                    self.active_tab = self.tabs.iter().position(|tab| tab == &target).unwrap_or(0);
                    self.restore_path(&target, tx);
                } else if let Some(active_path) = active_path
                    && let Some(index) = self.tabs.iter().position(|tab| tab == &active_path)
                {
                    self.active_tab = index;
                }
                self.rebuild_rows();
                self.status = Status::NoteDeleted;
            }
            Event::ImageLoaded { key, bytes } => {
                let image = self.image_cache.as_ref().map(|cache| cache.load(bytes));
                if let Some(entry) = self.images.get_mut(&key) {
                    entry.ready = image.as_ref().is_some_and(|image| image.is_ready());
                    entry.image = image;
                    entry.error = None;
                }
            }
            Event::Exported { path } => {
                self.status = Status::Exported;
                self.error = None;
                let _ = path;
            }
            Event::BoardSaved => {}
            Event::BoardLoaded { text } => {
                let existed = text.is_some();
                if let Some(text) = text {
                    let cards = if text.trim_start().starts_with('[') {
                        serde_json::from_str::<Vec<BoardCard>>(&text).ok()
                    } else if text.contains("\"elements\"") {
                        serde_json::from_str::<crate::excalidraw::File>(&text)
                            .ok()
                            .map(|file| crate::excalidraw::to_cards(&file))
                    } else {
                        serde_json::from_str::<BoardFile>(&text)
                            .ok()
                            .map(|file| file.cards)
                    };
                    if let Some(cards) = cards {
                        self.board_cards = cards;
                        self.normalize_board_ids();
                        self.board_update_bindings();
                        self.board_selected = None;
                        self.board_history.clear();
                        self.board_future.clear();
                    }
                }
                // A missing board file is created now; an existing one is not rewritten, so a
                // folder deleted while its board is open cannot be recreated by this load.
                if !existed {
                    self.board_save();
                }
            }
            Event::SplitLoaded { path, text } => {
                if let Some(split) = &mut self.split
                    && split.path == path
                {
                    split.text = text;
                }
            }
            Event::EmbedLoaded { path, text } => {
                self.embeds.insert(path, text);
            }
            Event::BackedUp { path, count } => {
                if count > 0 {
                    self.last_backup = Some((path.display().to_string(), count));
                    self.status = Status::BackedUp;
                } else {
                    self.status = Status::Notes(self.notes.len());
                }
            }
            Event::Captured { path } => {
                self.status = Status::Captured;
                self.error = None;
                let _note = path;
                self.io.send(Command::Rescan);
            }
            Event::Replaced { count, paths } => {
                self.status = Status::Replaced(count);
                self.error = None;
                if let Some(current) = self.current.clone()
                    && paths.iter().any(|path| path == &current)
                {
                    self.open_req += 1;
                    self.loading = true;
                    let req = self.open_req;
                    self.io.send(Command::Read { path: current, req });
                }
                self.search_changed();
            }
            Event::Trash { entries } => {
                self.trash_entries = entries;
            }
            Event::TrashRestored { path } => {
                self.error = None;
                self.trash_open = true;
                self.rescan();
                self.status = Status::Notes(self.notes.len());
                let _ = path;
            }
            Event::History { path, entries } => {
                if self.history_path == path {
                    self.history_entries = entries;
                }
            }
            Event::HistoryRestored { path } => {
                self.close_history();
                if self.current.as_deref() == Some(path.as_str()) {
                    self.open_req += 1;
                    self.loading = true;
                    let req = self.open_req;
                    self.io.send(Command::Read { path, req });
                }
            }
            Event::ExternalChange { paths } => {
                if let Some(current) = self.current.clone()
                    && paths.iter().any(|path| path == &current)
                    && !self.loading
                {
                    // Dropbox and other sync tools rewrite files all the time. Read the copy and
                    // only bother the user when the content actually differs from unsaved edits.
                    self.external_req += 1;
                    let req = self.external_req;
                    self.io.send(Command::ReadExternal { path: current, req });
                }
            }
            Event::Imported { links } => {
                if self.current.is_some() && !links.is_empty() {
                    let text = format!("\n{}\n", links.join("\n"));
                    let target = self.insert_target();
                    self.insert_into_target(target, &text, tx);
                }
            }
            Event::ImageImported { markdown } => {
                if let Some(pending) = self.pending_image.take() {
                    self.insert_into_target(pending.target, &markdown, tx);
                }
            }
            Event::SearchResults { req, hits } => {
                if let Some(search) = &mut self.search
                    && search.req == req
                {
                    search.hits = hits;
                    search.loading = false;
                    search.selected = 0;
                }
            }
            Event::ImageFailed { key, message } => {
                if let Some(entry) = self.images.get_mut(&key) {
                    entry.error = Some(message);
                }
            }
            Event::ExternalRead { path, text, req } => {
                if req != self.external_req || self.current.as_deref() != Some(path.as_str()) {
                    return;
                }
                if text == self.editor.text {
                    return;
                }
                if self.dirty || self.save_due.is_some() {
                    self.external_change = Some(path);
                } else {
                    let caret = self.editor.range().0.min(text.len());
                    self.editor = rich_editor(text);
                    self.editor.set_caret(caret);
                    self.invalidate_gutter();
                    self.highlight_editor();
                    self.dirty = false;
                    self.external_change = None;
                    self.save_due = None;
                    self.edit_rev = 0;
                    self.status = Status::Saved;
                    self.request_images();
                    self.request_embeds();
                }
            }
            Event::Error(message) => {
                self.loading = false;
                self.new_tab_pending = false;
                self.error = Some(message);
                self.status = Status::Idle;
            }
        }
    }
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn time_string() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
        % 86_400;
    format!(
        "{:02}-{:02}-{:02}",
        seconds / 3600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

fn today_string() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    let z = seconds.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    format!("{year:04}-{month:02}-{day:02}")
}

fn note_name_of(path: &str) -> String {
    path.rsplit('/')
        .next()
        .unwrap_or(path)
        .trim_end_matches(".md")
        .to_string()
}

fn format_date(seconds: u64) -> String {
    let (year, month, day) = civil_from_days((seconds / 86_400) as i64);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Howard Hinnant's `civil_from_days`: days since 1970-01-01 to a Gregorian date.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

pub fn image_key(note: &str, src: &str) -> String {
    format!("{note}\u{1f}{src}")
}

pub fn cli_target() -> Option<(PathBuf, String)> {
    let mut args = std::env::args().skip(1);
    let mut vault = None;
    let mut note = None;
    let mut file = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--vault" => vault = args.next().map(PathBuf::from),
            "--note" => note = args.next(),
            _ if arg.starts_with("kyanote://") => {
                if let Some((uri_vault, uri_note)) = parse_kyanote_uri(&arg) {
                    vault = Some(uri_vault);
                    note = Some(uri_note);
                }
            }
            _ if arg.to_lowercase().ends_with(".md") => file = Some(PathBuf::from(arg)),
            _ => {}
        }
    }
    if let Some(note) = note {
        if note.trim().is_empty() {
            return None;
        }
        if let Some(vault) = vault {
            return Some((vault, note));
        }
    }
    let file = file?;
    if !file.is_file() {
        return None;
    }
    let prefs = open_prefs();
    if let Some(vault) = prefs
        .get::<String>("last_vault")
        .map(PathBuf::from)
        .filter(|vault| file.starts_with(vault))
        && let Ok(relative) = file.strip_prefix(&vault)
    {
        return Some((vault, relative.to_string_lossy().replace('\\', "/")));
    }
    let parent = file.parent()?.to_path_buf();
    let name = file.file_name()?.to_string_lossy().into_owned();
    Some((parent, name))
}

fn cli_board_target() -> Option<(PathBuf, String)> {
    let mut args = std::env::args().skip(1);
    let mut vault = None;
    let mut board = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--vault" => vault = args.next().map(PathBuf::from),
            "--board" => board = args.next(),
            _ => {}
        }
    }
    match (vault, board) {
        (Some(vault), Some(board)) if !board.trim().is_empty() => Some((vault, board)),
        _ => None,
    }
}

fn parse_kyanote_uri(uri: &str) -> Option<(PathBuf, String)> {
    let rest = uri.strip_prefix("kyanote://")?;
    let (_, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut vault = None;
    let mut note = None;
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=')?;
        let value = percent_decode(value);
        match key {
            "vault" => vault = Some(PathBuf::from(value)),
            "note" => note = Some(value),
            _ => {}
        }
    }
    Some((vault?, note?))
}

fn note_score(query: &str, note: &NoteMeta) -> Option<i32> {
    let mut best = fuzzy_score(query, &note.title.to_lowercase());
    for alias in &note.aliases {
        if let Some(score) = fuzzy_score(query, &alias.to_lowercase()) {
            best = Some(best.map_or(score, |current| current.max(score)));
        }
    }
    best
}

fn fuzzy_score(query: &str, text: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let mut score = 0;
    let mut from = 0;
    let mut run = 0;
    for ch in query.chars() {
        let at = text[from..].find(ch)?;
        let at = from + at;
        if at == from {
            run += 1;
            score += 6 + run * 2;
        } else {
            run = 0;
            score -= at as i32 - from as i32;
        }
        from = at + ch.len_utf8();
    }
    score -= text.len() as i32 / 4;
    Some(score)
}

#[derive(Default)]
struct Trie {
    dirs: BTreeMap<String, Trie>,
    notes: Vec<String>,
    boards: Vec<String>,
}

fn build_rows(
    notes: &[NoteMeta],
    boards: &[String],
    dirs: &[String],
    pinned: &HashSet<String>,
) -> Vec<Row> {
    let mut trie = Trie::default();
    for dir in dirs {
        let mut node = &mut trie;
        for part in dir.split('/').filter(|part| !part.is_empty()) {
            node = node.dirs.entry(part.to_string()).or_default();
        }
    }
    for board in boards {
        let parts: Vec<&str> = board.split('/').collect();
        let mut node = &mut trie;
        for part in &parts[..parts.len().saturating_sub(1)] {
            node = node.dirs.entry((*part).to_string()).or_default();
        }
        if let Some(last) = parts.last() {
            node.boards.push((*last).to_string());
        }
    }
    for note in notes {
        let parts: Vec<&str> = note.path.split('/').collect();
        let mut node = &mut trie;
        for part in &parts[..parts.len().saturating_sub(1)] {
            node = node.dirs.entry((*part).to_string()).or_default();
        }
        if let Some(last) = parts.last() {
            node.notes.push((*last).to_string());
        }
    }
    let mut rows = Vec::new();
    flatten(&trie, "", 0, None, &mut rows, pinned);
    rows
}

fn flatten(
    trie: &Trie,
    base: &str,
    depth: usize,
    parent: Option<usize>,
    rows: &mut Vec<Row>,
    pinned: &HashSet<String>,
) {
    enum Item<'a> {
        Dir(&'a String, &'a Trie),
        Note(&'a String),
        Board(&'a String),
    }
    let mut items: Vec<Item> = Vec::new();
    for (name, child) in &trie.dirs {
        items.push(Item::Dir(name, child));
    }
    for name in &trie.notes {
        items.push(Item::Note(name));
    }
    for name in &trie.boards {
        items.push(Item::Board(name));
    }
    items.sort_by_key(|item| {
        let (name, is_dir) = match item {
            Item::Dir(name, _) => (*name, true),
            Item::Note(name) | Item::Board(name) => (*name, false),
        };
        let path = if base.is_empty() {
            name.clone()
        } else {
            format!("{base}/{name}")
        };
        (!pinned.contains(&path), !is_dir, name.to_lowercase())
    });

    for item in items {
        match item {
            Item::Dir(name, child) => {
                let path = if base.is_empty() {
                    name.clone()
                } else {
                    format!("{base}/{name}")
                };
                let ix = rows.len();
                rows.push(Row {
                    path: path.clone(),
                    name: name.clone(),
                    is_dir: true,
                    is_board: false,
                    depth,
                    parent,
                });
                flatten(child, &path, depth + 1, Some(ix), rows, pinned);
            }
            Item::Note(name) => {
                let path = if base.is_empty() {
                    name.clone()
                } else {
                    format!("{base}/{name}")
                };
                rows.push(Row {
                    path,
                    name: name.clone(),
                    is_dir: false,
                    is_board: false,
                    depth,
                    parent,
                });
            }
            Item::Board(name) => {
                let path = if base.is_empty() {
                    name.clone()
                } else {
                    format!("{base}/{name}")
                };
                rows.push(Row {
                    path,
                    name: name.clone(),
                    is_dir: false,
                    is_board: true,
                    depth,
                    parent,
                });
            }
        }
    }
}

#[cfg(test)]
pub fn demo_state() -> State {
    let mut state = init();
    demo(&mut state);
    state
}

pub type Scene = (&'static str, fn(&mut State));

pub fn scenes() -> &'static [Scene] {
    &[
        ("demo", demo),
        ("demo-en", demo_en),
        ("demo-es", demo_es),
        ("welcome", welcome_scene),
        ("welcome-en", welcome_en_scene),
        ("welcome-es", welcome_es_scene),
        ("settings-open", settings_scene),
        ("settings-en", settings_en_scene),
        ("settings-editor-en", settings_editor_en_scene),
        ("settings-general-en", settings_general_en_scene),
        ("source", source_scene),
        ("source-en", source_en_scene),
        ("switcher", switcher_scene),
        ("switcher-en", switcher_en_scene),
        ("menu", menu_scene),
        ("sidebar-menu", sidebar_menu_scene),
        ("rename", rename_scene),
        ("confirm", confirm_scene),
        ("fonts", fonts_scene),
        ("fonts-en", fonts_en_scene),
        ("search", search_scene),
        ("search-en", search_en_scene),
        ("links", links_scene),
        ("links-en", links_en_scene),
        ("palette", palette_scene),
        ("palette-en", palette_en_scene),
        ("graph", graph_scene),
        ("graph-en", graph_en_scene),
        ("properties", properties_scene),
        ("properties-en", properties_en_scene),
        ("vaults", vaults_scene),
        ("vaults-en", vaults_en_scene),
        ("vault-menu", vault_menu_scene),
        ("board", board_scene),
        ("board-en", board_en_scene),
        ("font", font_scene),
        ("no-panel", no_panel_scene),
        ("no-panel-en", no_panel_en_scene),
        ("hybrid", hybrid_scene),
        ("hybrid-en", hybrid_en_scene),
        ("hybrid-active-en", hybrid_active_en_scene),
        ("table", table_scene),
        ("table-en", table_en_scene),
        ("html-en", html_en_scene),
        ("link-dialog-en", link_dialog_en_scene),
        ("image-dialog-en", image_dialog_en_scene),
        ("find-en", find_en_scene),
        ("trash-en", trash_en_scene),
    ]
}

fn welcome_scene(s: &mut State) {
    s.root = None;
    s.recent.clear();
    s.notes.clear();
    s.rows.clear();
    s.current = None;
    s.demo = true;
}

fn settings_scene(s: &mut State) {
    demo(s);
    s.settings_open = true;
}

fn settings_en_scene(s: &mut State) {
    demo_en(s);
    s.settings_open = true;
}

fn settings_editor_en_scene(s: &mut State) {
    settings_en_scene(s);
    s.settings_tab = 1;
}

fn settings_general_en_scene(s: &mut State) {
    settings_en_scene(s);
    s.settings_tab = 2;
}

fn welcome_es_scene(s: &mut State) {
    welcome_scene(s);
    s.lang = Lang::Es;
    s.lang_setting = LangSetting::Es;
}

fn welcome_en_scene(s: &mut State) {
    welcome_scene(s);
    s.lang = Lang::En;
    s.lang_setting = LangSetting::En;
}

fn source_scene(s: &mut State) {
    demo(s);
    s.mode = Mode::Source;
    s.highlight_editor();
}

fn source_en_scene(s: &mut State) {
    demo_en(s);
    s.mode = Mode::Source;
    s.wrap_lines = true;
    s.invalidate_gutter();
    s.highlight_editor();
}

fn switcher_scene(s: &mut State) {
    demo(s);
    s.switcher = Some(Switcher {
        query: TextEdit::new(""),
    });
}

fn switcher_en_scene(s: &mut State) {
    demo_en(s);
    s.switcher = Some(Switcher {
        query: TextEdit::new(""),
    });
}

fn sidebar_menu_scene(s: &mut State) {
    demo(s);
    s.open_menu(120.0, 500.0, MenuTarget::Sidebar);
}

fn menu_scene(s: &mut State) {
    demo(s);
    s.open_menu(
        420.0,
        230.0,
        MenuTarget::Note("Proyectos/Kyanote.md".into()),
    );
}

fn rename_scene(s: &mut State) {
    demo(s);
    s.start_rename("Notas/Idea.md");
}

fn confirm_scene(s: &mut State) {
    demo(s);
    s.request_delete("Notas/Idea.md");
}

fn fonts_scene(s: &mut State) {
    demo(s);
    s.open_font_picker();
}

fn fonts_en_scene(s: &mut State) {
    demo_en(s);
    s.open_font_picker();
}

fn search_scene(s: &mut State) {
    demo(s);
    s.open_search();
}

fn search_en_scene(s: &mut State) {
    demo_en(s);
    s.open_search();
}

fn graph_scene(s: &mut State) {
    demo(s);
    s.open_graph(false);
}

fn graph_en_scene(s: &mut State) {
    demo_en(s);
    s.open_graph(false);
}

fn hybrid_scene(s: &mut State) {
    demo(s);
    s.mode = Mode::Hybrid;
}

fn hybrid_en_scene(s: &mut State) {
    demo_en(s);
    s.mode = Mode::Hybrid;
}

fn hybrid_active_en_scene(s: &mut State) {
    demo_en(s);
    s.mode = Mode::Hybrid;
    let front = crate::frontmatter::parse(&s.editor.text);
    let base = front.as_ref().map(|front| front.range.end).unwrap_or(0);
    let ranges = crate::blocks::ranges(&s.editor.text[base..]);
    if let Some(range) = ranges.get(2) {
        let text = s.editor.text[base + range.start..base + range.end].to_string();
        let mut edit = rich_editor(text);
        edit.set_caret(0);
        s.hybrid_edit = edit;
        s.style_hybrid();
        s.hybrid_range = (base + range.start, base + range.end);
        s.hybrid_active = Some(2);
    }
}

fn open_demo_table(s: &mut State) {
    let front = crate::frontmatter::parse(&s.editor.text);
    let base = front.as_ref().map(|front| front.range.end).unwrap_or(0);
    let source = s.editor.text[base..].to_string();
    let found = crate::blocks::ranges(&source)
        .into_iter()
        .enumerate()
        .find(|(_, range)| crate::table::is_table(&source[range.clone()]))
        .map(|(index, range)| (index, base + range.start..base + range.end));
    if let Some((index, absolute)) = found {
        s.mode = Mode::Hybrid;
        s.hybrid_active = None;
        s.table_editor_at(absolute, true, Some(index));
    }
}

fn table_scene(s: &mut State) {
    demo(s);
    open_demo_table(s);
}

fn table_en_scene(s: &mut State) {
    demo_en(s);
    open_demo_table(s);
}

fn html_en_scene(s: &mut State) {
    demo_en(s);
    s.mode = Mode::Preview;
    s.editor = rich_editor(
        "# HTML inline\n\nNormal text, <u>underlined text</u>, <span style=\"color:#e06c75\">red text</span> and <span style=\"color:blue\">blue text</span>.\n",
    );
}

fn link_dialog_en_scene(s: &mut State) {
    demo_en(s);
    s.mode = Mode::Source;
    s.editor.set_selection(2, 9);
    s.open_link_dialog();
}

fn image_dialog_en_scene(s: &mut State) {
    demo_en(s);
    s.mode = Mode::Source;
    s.open_image_dialog();
}

fn find_en_scene(s: &mut State) {
    demo_en(s);
    s.mode = Mode::Source;
    s.find = Some(FindState {
        query: TextEdit::new("notes"),
        replacement: TextEdit::new(""),
        matches: Vec::new(),
        current: 0,
        show_replace: true,
        case_sensitive: false,
        whole_word: false,
    });
    s.find_changed();
}

fn trash_en_scene(s: &mut State) {
    demo_en(s);
    s.trash_open = true;
    s.trash_entries = vec![
        TrashEntry {
            id: "demo-1".into(),
            original: "Notes/Old idea.md".into(),
            folder: false,
            deleted_at: 0,
        },
        TrashEntry {
            id: "demo-2".into(),
            original: "Projects/Archive".into(),
            folder: true,
            deleted_at: 0,
        },
    ];
}

fn no_panel_scene(s: &mut State) {
    demo(s);
    s.show_panel = false;
}

fn no_panel_en_scene(s: &mut State) {
    demo_en(s);
    s.show_panel = false;
}

fn font_scene(s: &mut State) {
    demo(s);
    s.choose_system_font("DejaVu Sans".into());
}

fn board_scene(s: &mut State) {
    demo(s);
    open_demo_board(s, "Ideas del proyecto");
}

fn board_en_scene(s: &mut State) {
    demo_en(s);
    open_demo_board(s, "Project ideas");
    s.board_selected = None;
}

fn open_demo_board(s: &mut State, title: &str) {
    s.board_enabled = true;
    s.board_open = true;
    s.board_cards.extend([
        BoardCard {
            id: 3,
            x: 56.0,
            y: 206.0,
            w: 300.0,
            h: 40.0,
            kind: BoardKind::Text,
            color: 3,
            fill: None,
            stroke: 2.0,
            opacity: 1.0,
            label: title.into(),
            points: Vec::new(),
            text_size: 24.0,
            font: 0,
            stroke_style: 0,
            round: true,
            align: 0,
            start_head: None,
            end_head: None,
            locked: false,
            start_bind: None,
            end_bind: None,
        },
        BoardCard {
            id: 4,
            x: 56.0,
            y: 276.0,
            w: 300.0,
            h: 56.0,
            kind: BoardKind::Line,
            color: 1,
            fill: None,
            stroke: 2.0,
            opacity: 1.0,
            label: String::new(),
            points: vec![[0.02, 0.15], [0.98, 0.85]],
            text_size: 18.0,
            font: 0,
            stroke_style: 0,
            round: true,
            align: 0,
            start_head: None,
            end_head: None,
            locked: false,
            start_bind: None,
            end_bind: None,
        },
        BoardCard {
            id: 5,
            x: 56.0,
            y: 364.0,
            w: 300.0,
            h: 76.0,
            kind: BoardKind::Arrow,
            color: 2,
            fill: None,
            stroke: 2.0,
            opacity: 1.0,
            label: String::new(),
            points: vec![[0.02, 0.2], [0.98, 0.8]],
            text_size: 18.0,
            font: 0,
            stroke_style: 0,
            round: true,
            align: 0,
            start_head: None,
            end_head: None,
            locked: false,
            start_bind: None,
            end_bind: None,
        },
        BoardCard {
            id: 6,
            x: 404.0,
            y: 206.0,
            w: 250.0,
            h: 170.0,
            kind: BoardKind::Draw,
            color: 4,
            fill: None,
            stroke: 2.0,
            opacity: 1.0,
            label: String::new(),
            points: vec![
                [0.05, 0.55],
                [0.2, 0.25],
                [0.35, 0.7],
                [0.5, 0.2],
                [0.65, 0.6],
                [0.8, 0.35],
                [0.95, 0.75],
            ],
            text_size: 18.0,
            font: 0,
            stroke_style: 0,
            round: true,
            align: 0,
            start_head: None,
            end_head: None,
            locked: false,
            start_bind: None,
            end_bind: None,
        },
    ]);
    s.normalize_board_ids();
    s.board_selected = Some(5);
}

fn vault_menu_scene(s: &mut State) {
    demo(s);
    s.vault_menu = true;
}

fn vaults_scene(s: &mut State) {
    demo(s);
    s.recent = vec![
        "/vault".into(),
        "/home/steve/Documents/Notas".into(),
        "/home/steve/Documents/Trabajo".into(),
    ];
    s.vault_switcher = true;
}

fn vaults_en_scene(s: &mut State) {
    demo_en(s);
    s.vault_switcher = true;
}

fn properties_scene(s: &mut State) {
    demo(s);
    s.editor =
        TextEdit::new("---\nstatus: listo\naliases: Inicio\n---\n\n# Bienvenido a Kyanote\n");
    s.open_frontmatter_editor();
}

fn properties_en_scene(s: &mut State) {
    demo_en(s);
    s.editor = TextEdit::new("---\nstatus: done\naliases: Home\n---\n\n# Welcome to Kyanote\n");
    s.open_frontmatter_editor();
}

fn palette_scene(s: &mut State) {
    demo(s);
    s.open_palette();
}

fn palette_en_scene(s: &mut State) {
    demo_en(s);
    s.open_palette();
}

fn links_scene(s: &mut State) {
    demo(s);
    s.mode = Mode::Source;
    s.editor = rich_editor("Enlazar [[Ide");
    s.highlight_editor();
    s.editor.set_caret(14);
    s.refresh_link_popup();
}

fn links_en_scene(s: &mut State) {
    demo_en(s);
    s.mode = Mode::Source;
    s.editor = rich_editor("Link to [[Ide");
    s.highlight_editor();
    s.editor.set_caret(12);
    s.refresh_link_popup();
}

const DEMO_ES: [(&str, &str); 4] = [
    (
        "Bienvenida.md",
        "# Bienvenido a Kyanote\n\nTus notas viven en una carpeta de archivos Markdown. Esta es la vista previa.\n\n- Escribí en [[Idea]] o abrí el buscador con **⌘O**.\n- Probá el panel de **backlinks** a la derecha.\n\n> [!nota]\n> Todo se guarda solo, sin diálogos.\n\n#bienvenida\n\n## Cómo se conecta\n\n```mermaid\nflowchart LR\n  Vault --> Notas\n  Notas --> Enlaces\n```\n\n```js\nconsole.log(\"Kyanote\");\n```\n\n| Concepto | Valor |\n| --- | --- |\n| Vault | Carpeta |\n| Nota | Markdown |\n",
    ),
    (
        "Notas/Idea.md",
        "# Idea\n\nUna nota enlazada desde [[Bienvenida]].\n\n## Pendientes\n\n- [ ] Probar el editor\n- [x] Abrir el vault\n\n#idea\n",
    ),
    (
        "Notas/Diario/2026-11-28.md",
        "# 2026-11-28\n\nHoy arranca Kyanote. La idea es simple: **tus notas, en cristal**.\n",
    ),
    (
        "Proyectos/Kyanote.md",
        "# Kyanote\n\nUn clon de Obsidian local-first.\n\n## Flujo\n\n```mermaid\nflowchart LR\n  Idea --> Nota\n  Nota --> Vault\n```\n\nVolver a [[Bienvenida]].\n\n#proyecto\n",
    ),
];

const DEMO_EN: [(&str, &str); 4] = [
    (
        "Welcome.md",
        "# Welcome to Kyanote\n\nYour notes live in a plain folder of Markdown files. This is the live preview.\n\n- Write in [[Idea]] or open the quick switcher with **⌘O**.\n- Try the **backlinks** panel on the right.\n\n> [!note]\n> Everything saves automatically, without dialogs.\n\n#welcome\n\n## How it connects\n\n```mermaid\nflowchart LR\n  Vault --> Notes\n  Notes --> Links\n```\n\n```js\nconsole.log(\"Kyanote\");\n```\n\n| Concept | Value |\n| --- | --- |\n| Vault | Folder |\n| Note | Markdown |\n",
    ),
    (
        "Notes/Idea.md",
        "# Idea\n\nA note linked from [[Welcome]].\n\n## To do\n\n- [ ] Try the editor\n- [x] Open the vault\n\n#idea\n",
    ),
    (
        "Notes/Daily/2026-11-28.md",
        "# 2026-11-28\n\nKyanote starts today. The idea is simple: **your notes, in crystal**.\n",
    ),
    (
        "Projects/Kyanote.md",
        "# Kyanote\n\nA local-first Obsidian alternative.\n\n## Flow\n\n```mermaid\nflowchart LR\n  Idea --> Note\n  Note --> Vault\n```\n\nBack to [[Welcome]].\n\n#project\n",
    ),
];

fn demo_es(s: &mut State) {
    s.lang = Lang::Es;
    s.lang_setting = LangSetting::Es;
    demo_with(s, &DEMO_ES);
}

fn demo_en(s: &mut State) {
    s.lang = Lang::En;
    s.lang_setting = LangSetting::En;
    demo_with(s, &DEMO_EN);
    s.recent = vec![
        "/vault".into(),
        "/home/steve/Documents/Notes".into(),
        "/home/steve/Documents/Work".into(),
    ];
    if let Some(card) = s.board_cards.get_mut(1) {
        card.label = "Task".into();
    }
}

fn demo(s: &mut State) {
    demo_with(s, &DEMO_ES);
}

fn demo_with(s: &mut State, notes: &[(&str, &str); 4]) {
    s.demo = true;
    s.recent = vec![
        "/vault".into(),
        "/home/steve/Documents/Notas".into(),
        "/home/steve/Documents/Trabajo".into(),
    ];
    s.root = Some(PathBuf::from("/vault"));
    s.notes = notes
        .iter()
        .map(|(path, text)| NoteMeta::from_text((*path).into(), text, 0))
        .collect();
    s.notes.sort_by_key(|n| n.path.to_lowercase());
    s.highlight_editor();
    for (path, _) in notes.iter().skip(1) {
        let mut parts: Vec<&str> = path.split('/').collect();
        parts.pop();
        let mut folder = String::new();
        for part in parts {
            if !folder.is_empty() {
                folder.push('/');
            }
            folder.push_str(part);
            s.expanded.insert(folder.clone());
        }
    }
    s.pinned.insert(notes[3].0.into());
    s.icon_colors.insert(notes[1].0.into(), 2);
    if let Some((folder, _)) = notes[3].0.rsplit_once('/') {
        s.icon_colors.insert(folder.into(), 4);
    }
    s.rebuild_rows();
    s.current = Some(notes[0].0.into());
    s.tabs = vec![notes[0].0.into(), notes[1].0.into(), notes[3].0.into()];
    s.active_tab = 0;
    s.editor = rich_editor(notes[0].1);
    s.mode = Mode::Preview;
    s.loading = false;
    s.dirty = false;
    s.status = Status::Notes(4);
    s.theme_setting = ThemeSetting::Dark;
    s.system_dark.set(true);
    s.highlight_editor();
}

fn inline_marks(text: &str, caret: usize, background: &str, accent: &str) -> Vec<MarkRange> {
    let mut out = Vec::new();
    let mut fence = false;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let active = caret >= offset && caret <= offset + body.len();
        let trimmed = body.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            offset += line.len();
            continue;
        }
        if !fence {
            let hashes = body.chars().take_while(|c| *c == '#').count();
            if hashes > 0 && hashes <= 6 && body[hashes..].starts_with(' ') {
                out.push(MarkRange::new(
                    offset..offset + body.len(),
                    Mark::Color(accent.to_string()),
                ));
                out.push(MarkRange::new(offset..offset + body.len(), Mark::Bold));
                if !active {
                    out.push(MarkRange::new(
                        offset..offset + hashes + 1,
                        Mark::Color(background.to_string()),
                    ));
                }
            }
            inline_spans(body, offset, active, background, accent, &mut out);
        }
        offset += line.len();
    }
    out
}

fn inline_spans(
    line: &str,
    base: usize,
    active: bool,
    background: &str,
    accent: &str,
    out: &mut Vec<MarkRange>,
) {
    let hide = |range: std::ops::Range<usize>, out: &mut Vec<MarkRange>| {
        if !active {
            out.push(MarkRange::new(range, Mark::Color(background.to_string())));
        }
    };
    let mut i = 0;
    while i < line.len() {
        let rest = &line[i..];
        if let Some(after) = rest.strip_prefix("<u>")
            && let Some(end) = after.find("</u>")
        {
            let start = i + 3;
            let finish = start + end;
            if finish > start {
                hide(base + i..base + start, out);
                hide(base + finish..base + finish + 4, out);
                out.push(MarkRange::new(base + start..base + finish, Mark::Underline));
            }
            i = finish + 4;
            continue;
        }
        if let Some(after) = rest.strip_prefix("<span")
            && let Some(gt) = after.find('>')
            && let Some(color) = wikilink::html_color(&after[..gt])
            && let Some(end) = after[gt + 1..].find("</span>")
        {
            let start = i + 5 + gt + 1;
            let finish = start + end;
            if finish > start {
                hide(base + i..base + start, out);
                hide(base + finish..base + finish + 7, out);
                let hex = color.hex();
                out.push(MarkRange::new(
                    base + start..base + finish,
                    Mark::Color(hex[..7].to_string()),
                ));
            }
            i = finish + 7;
            continue;
        }
        if let Some(after) = rest.strip_prefix("[[")
            && let Some(end) = after.find("]]")
        {
            let start = i + 2;
            let finish = start + end;
            if finish > start {
                hide(base + i..base + start, out);
                hide(base + finish..base + finish + 2, out);
                // Show only the target or alias, coloured like a link.
                let inner = &line[start..finish];
                let label_start = inner.find('|').map(|at| start + at + 1).unwrap_or(start);
                if label_start > start {
                    hide(base + start..base + label_start, out);
                }
                out.push(MarkRange::new(
                    base + label_start..base + finish,
                    Mark::Color(accent.to_string()),
                ));
            }
            i = finish + 2;
            continue;
        }
        if let Some(after) = rest.strip_prefix("==")
            && let Some(end) = after.find("==")
        {
            let start = i + 2;
            let finish = start + end;
            if finish > start {
                hide(base + i..base + start, out);
                hide(base + finish..base + finish + 2, out);
                out.push(MarkRange::new(
                    base + start..base + finish,
                    Mark::Color(accent.to_string()),
                ));
                out.push(MarkRange::new(base + start..base + finish, Mark::Bold));
            }
            i = finish + 2;
            continue;
        }
        if let Some(after) = rest.strip_prefix("**")
            && let Some(end) = after.find("**")
        {
            let start = i + 2;
            let finish = start + end;
            if finish > start {
                hide(base + i..base + start, out);
                hide(base + finish..base + finish + 2, out);
                out.push(MarkRange::new(base + start..base + finish, Mark::Bold));
            }
            i = finish + 2;
            continue;
        }
        if let Some(after) = rest.strip_prefix("~~")
            && let Some(end) = after.find("~~")
        {
            let start = i + 2;
            let finish = start + end;
            if finish > start {
                hide(base + i..base + start, out);
                hide(base + finish..base + finish + 2, out);
                out.push(MarkRange::new(base + start..base + finish, Mark::Strike));
            }
            i = finish + 2;
            continue;
        }
        if let Some(after) = rest.strip_prefix('`')
            && let Some(end) = after.find('`')
        {
            let start = i + 1;
            let finish = start + end;
            if finish > start {
                hide(base + i..base + start, out);
                hide(base + finish..base + finish + 1, out);
                out.push(MarkRange::new(base + start..base + finish, Mark::Code));
            }
            i = finish + 1;
            continue;
        }
        if rest.starts_with('*')
            && !rest.starts_with("**")
            && let Some(end) = rest[1..].find('*')
        {
            let start = i + 1;
            let finish = start + end;
            if finish > start {
                hide(base + i..base + start, out);
                hide(base + finish..base + finish + 1, out);
                out.push(MarkRange::new(base + start..base + finish, Mark::Italic));
            }
            i = finish + 1;
            continue;
        }
        i += rest.chars().next().map(char::len_utf8).unwrap_or(1);
    }
}

fn continuation(line: &str) -> Option<(String, bool)> {
    let trimmed = line.trim_start();
    let (marker, content) = if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
        ("- [ ] ", rest)
    } else if let Some(rest) = trimmed.strip_prefix("- [x] ") {
        ("- [ ] ", rest)
    } else if let Some(rest) = trimmed.strip_prefix("- [X] ") {
        ("- [ ] ", rest)
    } else if let Some(rest) = trimmed.strip_prefix("- ") {
        ("- ", rest)
    } else if let Some(rest) = trimmed.strip_prefix("* ") {
        ("* ", rest)
    } else if let Some(rest) = trimmed.strip_prefix("+ ") {
        ("+ ", rest)
    } else if let Some(rest) = trimmed.strip_prefix("> ") {
        ("> ", rest)
    } else {
        let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0
            && trimmed[digits..].starts_with(". ")
            && let Ok(number) = trimmed[..digits].parse::<u32>()
        {
            let marker = format!("{}. ", number + 1);
            return Some((marker, trimmed[digits + 2..].trim().is_empty()));
        }
        return None;
    };
    Some((marker.to_string(), content.trim().is_empty()))
}

fn find_matches(
    text: &str,
    query: &str,
    case_sensitive: bool,
    whole_word: bool,
) -> Vec<(usize, usize)> {
    if query.is_empty() {
        return Vec::new();
    }
    let mut matches = Vec::new();
    if case_sensitive {
        let mut from = 0;
        while let Some(at) = text[from..].find(query) {
            let start = from + at;
            let end = start + query.len();
            if !whole_word || word_bounds(text, start, end) {
                matches.push((start, end));
            }
            from = end.max(start + 1);
        }
    } else {
        let mut from = 0;
        while let Some((start, end)) = find_ci(text, query, from) {
            if !whole_word || word_bounds(text, start, end) {
                matches.push((start, end));
            }
            from = end.max(start + 1);
        }
    }
    matches
}

fn find_ci(text: &str, query: &str, from: usize) -> Option<(usize, usize)> {
    let query = query.to_lowercase();
    let mut start = from;
    while start <= text.len() {
        let rest = &text[start..];
        let mut chars = rest.char_indices();
        let mut matched = String::new();
        let mut end = start;
        for wanted in query.chars() {
            let (offset, ch) = chars.next()?;
            let mut lowered = ch.to_lowercase();
            let found = lowered.next()?;
            if found != wanted {
                break;
            }
            end = start + offset + ch.len_utf8();
            matched.push(found);
        }
        if matched.chars().count() == query.chars().count() {
            return Some((start, end));
        }
        let step = rest.chars().next().map(char::len_utf8)?;
        start += step;
    }
    None
}

fn word_bounds(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    !before.is_some_and(|ch| ch.is_alphanumeric() || ch == '_')
        && !after.is_some_and(|ch| ch.is_alphanumeric() || ch == '_')
}

fn percent_decode(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = |b: u8| match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                b'A'..=b'F' => Some(b - b'A' + 10),
                _ => None,
            };
            if let (Some(hi), Some(lo)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(hi * 16 + lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn file_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file://");
    if !text.starts_with('/') {
        out.push('/');
    }
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.' | b'~' | b':') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Turn a Markdown image source into an absolute `file://` URL so exported HTML and PDFs
/// still find local attachments. Remote and data URLs pass through.
fn resolve_export_image(root: Option<&Path>, note: &str, src: &str) -> String {
    if src.starts_with("http://")
        || src.starts_with("https://")
        || src.starts_with("data:")
        || src.starts_with("file:")
    {
        return src.into();
    }
    let decoded = percent_decode(src);
    let local = Path::new(&decoded);
    let Some(root) = root else {
        return src.into();
    };
    let mut candidates = Vec::new();
    if local.is_absolute() {
        candidates.push(local.to_path_buf());
    } else {
        let note_dir = Path::new(note).parent().unwrap_or(Path::new(""));
        candidates.push(root.join(note_dir).join(local));
        candidates.push(root.join(local));
        for folder in [
            "Adjuntos",
            "Attachments",
            "attachments",
            "adjuntos",
            "assets",
            "Assets",
        ] {
            candidates.push(root.join(folder).join(local));
        }
    }
    for candidate in candidates {
        if candidate.is_file() {
            return file_url(&candidate);
        }
    }
    src.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(path: &str, text: &str) -> NoteMeta {
        NoteMeta::from_text(path.into(), text, 0)
    }

    #[test]
    fn html_export_has_print_styles_and_the_rendered_note() {
        let s = demo_state();
        let (title, html) = s.html_document();
        assert_eq!(title, "Bienvenida");
        assert!(html.contains("@media print"));
        assert!(
            html.contains("<h1>Bienvenido a Kyanote</h1>") || html.contains("Bienvenido a Kyanote")
        );
        assert!(html.contains("<table>"));
    }

    #[test]
    fn export_images_become_absolute_file_urls() {
        let dir = std::env::temp_dir().join(format!("kyanote-export-img-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Adjuntos")).unwrap();
        std::fs::write(dir.join("Adjuntos/foto uno.png"), [1u8, 2, 3]).unwrap();
        let url = resolve_export_image(Some(&dir), "Notas/Nota.md", "Adjuntos/foto%20uno.png");
        assert!(url.starts_with("file://"), "{url}");
        assert!(url.ends_with("Adjuntos/foto%20uno.png"), "{url}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn code_copy_feedback_expires() {
        let mut s = demo_state();
        s.mark_code_copied(2);
        assert_eq!(s.copied_code, Some(2));
        assert!(!s.expire_copy_feedback(Instant::now()));
        assert!(s.expire_copy_feedback(Instant::now() + Duration::from_secs(2)));
        assert_eq!(s.copied_code, None);
    }

    #[test]
    fn wheel_zoom_steps_once_per_gesture() {
        let mut s = demo_state();
        s.editor_size = 15.0;
        s.zoom_by_wheel(10.0, true);
        assert_eq!(s.editor_size, 15.0, "small deltas accumulate");
        s.zoom_by_wheel(15.0, true);
        assert_eq!(s.editor_size, 14.0, "a trackpad gesture steps once");
        s.zoom_by_wheel(-24.0, true);
        assert_eq!(s.editor_size, 15.0, "the other direction steps back");
    }

    #[test]
    fn markdown_enter_continues_lists() {
        assert_eq!(continuation("- item"), Some(("- ".into(), false)));
        assert_eq!(continuation("- "), Some(("- ".into(), true)));
        assert_eq!(continuation("  * item"), Some(("* ".into(), false)));
        assert_eq!(continuation("- [x] done"), Some(("- [ ] ".into(), false)));
        assert_eq!(continuation("3. item"), Some(("4. ".into(), false)));
        assert_eq!(continuation("> quote"), Some(("> ".into(), false)));
        assert_eq!(continuation("plain"), None);
    }

    #[test]
    fn inline_marks_find_bold_and_code() {
        let marks = inline_marks("a **bold** and `code`\n", 0, "#000000", "#00ff00");
        assert!(marks.iter().any(|mark| matches!(mark.mark, Mark::Bold)));
        assert!(marks.iter().any(|mark| matches!(mark.mark, Mark::Code)));
    }

    #[test]
    fn inline_marks_find_html_underline_and_color() {
        let marks = inline_marks(
            "a <u>under</u> <span style=\"color:#ff0000\">red</span>\n",
            0,
            "#000000",
            "#00ff00",
        );
        assert!(
            marks
                .iter()
                .any(|mark| matches!(mark.mark, Mark::Underline))
        );
        assert!(
            marks
                .iter()
                .any(|mark| matches!(&mark.mark, Mark::Color(c) if c == "#ff0000"))
        );
    }

    #[test]
    fn board_duplicate_remaps_connector_bindings() {
        let mut s = demo_state();
        s.board_cards.truncate(2);
        let from = State::board_anchor(&s.board_cards[0], 1);
        let to = State::board_anchor(&s.board_cards[1], 3);
        s.board_commit_path(vec![from, to], BoardKind::Arrow);
        let old_shape = s.board_cards[0].id;
        let old_target = s.board_cards[1].id;
        let old_len = s.board_cards.len();
        s.board_selected = Some(0);
        s.board_extra_selected = (1..old_len).collect();
        s.duplicate_board_selected();
        let copy_start = old_len;
        let copy_shape = s.board_cards[copy_start].id;
        let copy_target = s.board_cards[copy_start + 1].id;
        let line = s.board_cards.last().expect("copied arrow");
        assert_ne!(line.start_bind.unwrap().0, old_shape);
        assert_ne!(line.end_bind.unwrap().0, old_target);
        assert_eq!(line.start_bind.unwrap().0, copy_shape);
        assert_eq!(line.end_bind.unwrap().0, copy_target);
    }

    #[test]
    fn board_file_round_trips_and_exports_svg() {
        let mut s = demo_state();
        s.board_commit_path(vec![[10.0, 10.0], [80.0, 50.0]], BoardKind::Draw);
        let file = BoardFile {
            version: 1,
            name: "Board".into(),
            updated: 1,
            cards: s.board_cards.clone(),
        };
        let text = serde_json::to_string_pretty(&file).unwrap();
        let parsed: BoardFile = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed.cards.len(), s.board_cards.len());
        let legacy = serde_json::to_string(&s.board_cards).unwrap();
        assert!(serde_json::from_str::<Vec<BoardCard>>(&legacy).is_ok());
        let (svg, width, height) = s.board_svg();
        assert!(width > 0.0 && height > 0.0);
        assert!(svg.contains("<svg") && svg.contains("</svg>"));
        assert!(svg.contains("<polyline"));
    }

    #[test]
    fn new_board_file_picks_an_unused_name() {
        let mut s = demo_state();
        let dir = std::env::temp_dir().join(format!("kyanote-new-board-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        s.root = Some(dir.clone());
        s.board_cards.clear();
        s.new_board_file();
        assert_eq!(s.board_file, "Board.excalidraw");
        assert!(s.board_cards.is_empty());
        std::fs::write(dir.join("Board.excalidraw"), "{}").unwrap();
        s.new_board_file();
        assert_eq!(s.board_file, "Board 2.excalidraw");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn free_draw_stays_active_and_unselected() {
        let mut s = demo_state();
        s.set_board_tool(BoardTool::Draw);
        s.board_commit_path(
            vec![[10.0, 10.0], [60.0, 40.0], [120.0, 80.0]],
            BoardKind::Draw,
        );
        assert_eq!(s.board_tool, BoardTool::Draw, "the pencil keeps drawing");
        assert!(s.board_selected.is_none(), "a new stroke is not boxed");
        assert!(s.board_extra_selected.is_empty());
        let stroke = s.board_cards.last().expect("stroke");
        assert_eq!(stroke.kind, BoardKind::Draw);
    }

    #[test]
    fn board_connects_shapes_and_follows_them() {
        let mut s = demo_state();
        s.board_cards.truncate(2);
        let left = s.board_cards[0].clone();
        let right = s.board_cards[1].clone();
        let from = State::board_anchor(&left, 1);
        let to = State::board_anchor(&right, 3);
        s.board_commit_path(vec![from, to], BoardKind::Arrow);
        let line = s.board_cards.last().expect("arrow");
        assert_eq!(line.start_bind, Some((left.id, 1)));
        assert_eq!(line.end_bind, Some((right.id, 3)));
        let before = line.x;
        s.board_cards[0].x -= 40.0;
        s.board_update_bindings();
        let after = s.board_cards.last().expect("arrow").x;
        assert_ne!(before, after, "moving a shape moves the connector");
    }

    #[test]
    fn board_keeps_tool_defaults_for_new_shapes() {
        let mut s = demo_state();
        s.set_board_stroke_width(4.0);
        s.set_board_stroke_style(2);
        s.board_commit_path(vec![[10.0, 10.0], [120.0, 80.0]], BoardKind::Line);
        let card = s.board_cards.last().expect("line");
        assert_eq!(card.stroke, 4.0);
        assert_eq!(card.stroke_style, 2);
    }

    #[test]
    fn parses_kyanote_protocol_links() {
        let parsed =
            parse_kyanote_uri("kyanote://open?vault=%2Ftmp%2Fvault&note=Notas%2FNota.md").unwrap();
        assert_eq!(parsed.0, PathBuf::from("/tmp/vault"));
        assert_eq!(parsed.1, "Notas/Nota.md");
        assert!(parse_kyanote_uri("kyanote://open?note=Nota.md").is_none());
    }

    #[test]
    fn notes_parse_aliases() {
        let note = NoteMeta::from_text(
            "Nota.md".into(),
            "---\naliases: Inicio, Home\n---\n# Nota\n",
            0,
        );
        assert_eq!(note.aliases, ["Inicio", "Home"]);
        let mut state = demo_state();
        state.notes.push(note);
        assert_eq!(state.resolve("Inicio"), Some("Nota.md".into()));
    }

    #[test]
    fn line_numbers_and_wrap_are_independent() {
        let mut s = demo_state();
        s.line_numbers = false;
        s.wrap_lines = true;
        s.toggle_line_numbers();
        assert!(s.line_numbers && s.wrap_lines, "numbers keep wrapping on");
        s.toggle_wrap_lines();
        assert!(s.line_numbers && !s.wrap_lines, "wrapping keeps numbers on");
        s.toggle_line_numbers();
        assert!(!s.line_numbers && !s.wrap_lines);
    }

    #[test]
    fn flattens_dirs_before_notes() {
        let notes = vec![note("b.md", ""), note("a/x.md", ""), note("a/y.md", "")];
        let rows = build_rows(&notes, &[], &[], &HashSet::new());
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["a", "x.md", "y.md", "b.md"]);
        assert_eq!(rows[1].depth, 1);
        assert_eq!(rows[1].parent, Some(0));
    }

    #[test]
    fn empty_dirs_appear_nested() {
        let notes = vec![note("a/x.md", "")];
        let dirs = vec!["a".to_string(), "a/b".to_string(), "a/b/c".to_string()];
        let rows = build_rows(&notes, &[], &dirs, &HashSet::new());
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["a", "b", "c", "x.md"]);
        assert_eq!(rows[1].depth, 1);
        assert_eq!(rows[2].depth, 2);
        assert_eq!(rows[2].parent, Some(1));
        assert_eq!(rows[3].parent, Some(0));
    }

    #[test]
    fn pinned_items_come_first() {
        let notes = vec![note("b.md", ""), note("a.md", ""), note("c/x.md", "")];
        let mut pinned = HashSet::new();
        pinned.insert("b.md".to_string());
        let rows = build_rows(&notes, &[], &[], &pinned);
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["b.md", "c", "x.md", "a.md"]);
    }

    #[test]
    fn fuzzy_matches_subsequences() {
        assert!(fuzzy_score("kn", "kyanote").is_some());
        assert!(fuzzy_score("zz", "kyanote").is_none());
        assert!(fuzzy_score("ky", "kyanote") > fuzzy_score("kn", "kyanote"));
    }

    #[test]
    fn graph_filters_by_title_or_tag() {
        let mut s = demo_state();
        s.notes = vec![note("Idea.md", "#idea"), note("Otra.md", "#otro")];
        s.current = Some("Idea.md".into());
        s.graph_global = true;
        s.graph_query = TextEdit::new("otro");
        let nodes: Vec<&str> = s.graph_nodes().iter().map(|n| n.path.as_str()).collect();
        assert_eq!(nodes, ["Otra.md"]);
        s.graph_query = TextEdit::new("");
        assert_eq!(s.graph_nodes().len(), 2);
    }

    #[test]
    fn backlinks_match_title_and_path() {
        let mut s = init();
        s.notes = vec![
            note("Idea.md", ""),
            note("Otra.md", "Ver [[Idea]]"),
            note("Carpeta/Tercera.md", "[[Carpeta/Idea]]"),
        ];
        s.current = Some("Idea.md".into());
        s.rebuild_rows();
        let links: Vec<&str> = s.backlinks().iter().map(|n| n.path.as_str()).collect();
        assert_eq!(links, ["Otra.md"]);
    }

    #[test]
    fn starts_in_source_when_line_numbers_are_on() {
        let state = init();
        assert_eq!(
            state.mode,
            if state.line_numbers {
                Mode::Source
            } else {
                Mode::Preview
            }
        );
    }

    #[test]
    fn modes_round_trip_through_prefs() {
        for mode in [Mode::Source, Mode::Hybrid, Mode::Preview] {
            assert_eq!(Mode::from_pref(mode.as_pref()), mode);
        }
    }

    #[test]
    fn tabs_reorder_and_keep_the_active_one() {
        let mut s = demo_state();
        s.active_tab = 0;
        s.move_tab(0, 2);
        assert_eq!(
            s.tabs,
            ["Notas/Idea.md", "Proyectos/Kyanote.md", "Bienvenida.md"]
        );
        assert_eq!(s.active_tab, 2);
    }

    #[test]
    fn panels_toggle() {
        let mut s = demo_state();
        assert!(s.show_panel);
        s.toggle_panel();
        assert!(!s.show_panel);
        s.toggle_panel();
        assert!(s.show_panel);
        assert!(s.show_sidebar);
        s.toggle_sidebar();
        assert!(!s.show_sidebar);
    }

    #[test]
    fn removing_the_current_vault_returns_to_welcome() {
        let mut s = demo_state();
        s.recent = vec!["/vault".into(), "/otro".into()];
        s.remove_vault("/vault");
        assert!(s.root.is_none());
        assert!(s.current.is_none());
        assert_eq!(s.recent, ["/otro"]);
    }

    #[test]
    fn demo_has_expected_shape() {
        let mut s = init();
        demo(&mut s);
        assert_eq!(s.notes.len(), 4);
        assert_eq!(s.expanded.len(), 3);
        assert!(s.rows.len() >= 6);
    }

    #[test]
    fn system_fonts_apply_to_the_editor() {
        let mut s = init();
        s.open_font_picker();
        let first = s
            .filtered_fonts()
            .first()
            .map(|(name, mono)| (name.clone(), *mono));
        if let Some((name, _)) = first {
            s.choose_system_font(name.clone());
            assert_eq!(s.editor_font_name.as_deref(), Some(name.as_str()));
            assert!(!s.font_picker);
        }
    }

    #[test]
    fn settings_round_trip() {
        let mut s = init();
        s.set_language(LangSetting::En);
        assert_eq!(s.t().settings, "Settings");
        s.set_theme(ThemeSetting::Light);
        assert!(!s.dark(true));
        s.set_theme(ThemeSetting::System);
        assert!(s.dark(true));
        s.set_accent(2);
        assert_eq!(s.accent, 2);
    }
}
