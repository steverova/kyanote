//! App typography scaled by the UI size setting.
//!
//! Rune's design tokens are constants, so the app wraps them here: every UI text style goes
//! through these functions and picks up the scale kept in the current thread. The setting is
//! small (80%..150%) and edits re-run the view, so the whole interface grows together.

use std::cell::Cell;

use rune::TextStyle;
use rune::tok::type_ as base;

pub const MIN: f32 = 0.8;
pub const MAX: f32 = 1.5;
pub const STEP: f32 = 0.05;

thread_local! {
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
}

pub fn scale() -> f32 {
    SCALE.with(Cell::get)
}

pub fn set_scale(scale: f32) {
    let clean = if scale.is_finite() {
        scale.clamp(MIN, MAX)
    } else {
        1.0
    };
    SCALE.with(|current| current.set(clean));
}

pub fn scaled(style: TextStyle) -> TextStyle {
    let k = scale();
    if (k - 1.0).abs() < f32::EPSILON {
        return style;
    }
    TextStyle {
        size: style.size * k,
        line_height: if style.line_height > 0.0 {
            style.line_height * k
        } else {
            0.0
        },
        tracking: style.tracking * k,
        ..style
    }
}

pub fn body() -> TextStyle {
    scaled(base::BODY)
}

pub fn label() -> TextStyle {
    scaled(base::LABEL)
}

pub fn section() -> TextStyle {
    scaled(base::SECTION)
}

pub fn title() -> TextStyle {
    scaled(base::TITLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_tokens_and_clamps() {
        set_scale(1.2);
        assert!((body().size - base::BODY.size * 1.2).abs() < 0.001);
        assert!((label().size - base::LABEL.size * 1.2).abs() < 0.001);
        set_scale(9.0);
        assert_eq!(scale(), MAX);
        set_scale(f32::NAN);
        assert_eq!(scale(), 1.0);
    }
}
