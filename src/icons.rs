//! Kyanote's icon set, backed by the official [Lucide](https://lucide.dev) library.
//!
//! Lucide ships every icon as static SVG; `rune::Icon::svg` takes that markup directly, so the
//! app gets the library's full catalog with one dependency and no runtime cost.

use lucide_static_svg::Icon as L;
use rune::Icon;

const fn i(icon: L) -> Icon {
    Icon::svg(icon.name(), icon.svg_str())
}

pub static FOLDER: Icon = i(L::Folder);
pub static FOLDER_OPEN: Icon = i(L::FolderOpen);
pub static FOLDER_PLUS: Icon = i(L::FolderPlus);
pub static FILE: Icon = i(L::File);
pub static FILE_TEXT: Icon = i(L::FileText);
pub static FILE_DOWN: Icon = i(L::FileDown);
pub static FILE_CODE: Icon = i(L::FileCode);
pub static FILE_PLUS: Icon = i(L::FilePlus);
pub static SEARCH: Icon = i(L::Search);
pub static PLUS: Icon = i(L::Plus);
pub static CLOSE: Icon = i(L::X);
pub static CHEVRON_RIGHT: Icon = i(L::ChevronRight);
pub static CHEVRON_DOWN: Icon = i(L::ChevronDown);
pub static CHEVRON_UP: Icon = i(L::ChevronUp);
pub static REFRESH: Icon = i(L::RefreshCw);
pub static PENCIL: Icon = i(L::SquarePen);
pub static TRASH: Icon = i(L::Trash);
pub static COPY: Icon = i(L::Copy);
pub static SCISSORS: Icon = i(L::Scissors);
pub static CLIPBOARD: Icon = i(L::Clipboard);
pub static SELECT_ALL: Icon = i(L::SquareDashedMousePointer);
pub static EXTERNAL: Icon = i(L::ExternalLink);
pub static WINDOW: Icon = i(L::AppWindow);
pub static TAB: Icon = i(L::PanelsTopLeft);
pub static LINK: Icon = i(L::Link);
pub static LINK2: Icon = i(L::Link2);
pub static OUTGOING: Icon = i(L::ArrowUpRight);
pub static INFO: Icon = i(L::Info);
pub static HASH: Icon = i(L::Hash);
pub static SETTINGS: Icon = i(L::Settings);
pub static SUN: Icon = i(L::Sun);
pub static MOON: Icon = i(L::Moon);
pub static PANEL: Icon = i(L::PanelRight);
pub static PANEL_LEFT: Icon = i(L::PanelLeft);
pub static COLUMNS: Icon = i(L::Columns2);
pub static SOURCE: Icon = i(L::CodeXml);
pub static PALETTE: Icon = i(L::Palette);
pub static FONT: Icon = i(L::CaseSensitive);
pub static TEXT_SIZE: Icon = i(L::ALargeSmall);
pub static GLOBE: Icon = i(L::Languages);
pub static GRAPH: Icon = i(L::Network);
pub static VAULTS: Icon = i(L::Library);
pub static SWITCH: Icon = i(L::ArrowLeftRight);
pub static CHECK: Icon = i(L::Check);
pub static CALENDAR: Icon = i(L::Calendar);
pub static CLOCK: Icon = i(L::Clock);
pub static HISTORY: Icon = i(L::Clock);
pub static BOARD: Icon = i(L::LayoutDashboard);
pub static SQUARE: Icon = i(L::Square);
pub static CIRCLE: Icon = i(L::Circle);
pub static DIAMOND: Icon = i(L::Diamond);
pub static CURSOR: Icon = i(L::MousePointer2);
pub static HAND: Icon = i(L::Hand);
pub static TEXT: Icon = i(L::TextCursor);
pub static LOCK: Icon = i(L::Lock);
pub static UNLOCK: Icon = i(L::LockOpen);
pub static GRID: Icon = i(L::Grid3x3);
pub static FIT: Icon = i(L::Maximize2);
pub static DRAW: Icon = i(L::Pencil);
pub static LINE: Icon = i(L::Minus);
pub static ARROW: Icon = i(L::MoveUpRight);
pub static FRONT: Icon = i(L::BringToFront);
pub static BACK: Icon = i(L::SendToBack);
pub static MORE: Icon = i(L::Ellipsis);
pub static MINIMIZE: Icon = i(L::Minus);
pub static MAXIMIZE: Icon = i(L::Square);
pub static COMMAND: Icon = i(L::Command);
pub static BRACES: Icon = i(L::Braces);
pub static ARROW_LEFT: Icon = i(L::ArrowLeft);
pub static ARROW_RIGHT: Icon = i(L::ArrowRight);
pub static EYE: Icon = i(L::Eye);
pub static TAG: Icon = i(L::Tag);
pub static TAGS: Icon = i(L::Tags);
pub static PIN: Icon = i(L::Pin);
pub static PIN_OFF: Icon = i(L::PinOff);

// Text-formatting icons for the editor toolbar.
pub static BOLD: Icon = Icon::svg(
    "bold",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 5h6a3.5 3.5 0 0 1 0 7H7z"/><path d="M7 12h7a4 4 0 0 1 0 8H7z"/></svg>"#,
);
pub static ITALIC: Icon = i(L::Italic);
pub static UNDERLINE: Icon = i(L::Underline);
pub static STRIKE: Icon = i(L::Strikethrough);
pub static HEADING_1: Icon = i(L::Heading1);
pub static HEADING_2: Icon = i(L::Heading2);
pub static HEADING_3: Icon = i(L::Heading3);
pub static BULLET_LIST: Icon = i(L::List);
pub static NUMBERED_LIST: Icon = i(L::ListOrdered);
pub static TASK_LIST: Icon = i(L::ListTodo);
pub static QUOTE: Icon = i(L::TextQuote);
pub static CODE: Icon = i(L::Code);
pub static CODE_BLOCK: Icon = i(L::SquareCode);
pub static TABLE: Icon = i(L::Table);
pub static RULE: Icon = i(L::Minus);
pub static UNDO: Icon = i(L::Undo2);
pub static REDO: Icon = i(L::Redo2);
pub static ERASER: Icon = i(L::Eraser);
pub static IMAGE: Icon = i(L::Image);
