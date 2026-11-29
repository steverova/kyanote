//! Kyanote's palette: Rune's semantic tokens plus a kyanite-cyan accent.

use rune::Color;
use rune::oklch;
use rune::tok;

use crate::i18n::Lang;

pub const ACCENT_COUNT: usize = 6;

const ES_NAMES: [&str; ACCENT_COUNT] = ["Kyanita", "Azul", "Violeta", "Verde", "Ámbar", "Rosa"];
const EN_NAMES: [&str; ACCENT_COUNT] = ["Kyanite", "Blue", "Violet", "Green", "Amber", "Rose"];

pub fn accent(index: usize, dark: bool) -> Color {
    let l = if dark { 0.74 } else { 0.55 };
    match index % ACCENT_COUNT {
        0 => oklch(l, 0.115, 215.0),
        1 => oklch(l, 0.15, 255.0),
        2 => oklch(l, 0.16, 300.0),
        3 => oklch(l + 0.03, 0.14, 152.0),
        4 => oklch(l + 0.05, 0.14, 72.0),
        _ => oklch(l + 0.01, 0.17, 8.0),
    }
}

pub fn accent_name(index: usize, lang: Lang) -> &'static str {
    match lang {
        Lang::Es => ES_NAMES[index % ACCENT_COUNT],
        Lang::En => EN_NAMES[index % ACCENT_COUNT],
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub sidebar: Color,
    pub panel: Color,
    pub editor: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub hover: Color,
    pub card: Color,
    pub danger: Color,
}

pub fn palette(dark: bool, accent_index: usize) -> Palette {
    let t = tok::theme(dark);
    let accent = accent(accent_index, dark);
    Palette {
        bg: t.bg,
        sidebar: if dark {
            oklch(0.167, 0.006, 255.0)
        } else {
            oklch(0.972, 0.004, 255.0)
        },
        panel: if dark {
            oklch(0.176, 0.005, 255.0)
        } else {
            oklch(0.986, 0.003, 255.0)
        },
        editor: if dark {
            oklch(0.205, 0.004, 255.0)
        } else {
            oklch(1.0, 0.0, 0.0)
        },
        border: t.separator,
        text: t.text,
        muted: t.text_secondary,
        faint: t.text_secondary.alpha(0.62),
        accent,
        accent_soft: accent.alpha(if dark { 0.16 } else { 0.11 }),
        hover: t.hover,
        card: t.card,
        danger: oklch(0.62, 0.18, 25.0),
    }
}
