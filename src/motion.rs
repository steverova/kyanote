//! Shared micro-motion: one place for the springs and enter transitions the chrome uses.
//!
//! Rune already animates what changes between commits; these helpers only choose the feel:
//! `SNAP` for controls (hover, active fills, the settings switch), `SETTLE` for chrome colours,
//! and a short scale/fade/offset entrance for popovers and dialogs. Reduce Motion is handled by
//! Rune; nothing here needs a manual check.

use rune::tok::motion;
use rune::{El, Spring, SpringPair, Transition};

/// Small controls: toolbar, topbar, tabs, menu items, switches.
pub const CONTROL: Spring = motion::SNAP;
/// Persistent chrome whose colours change with the theme or accent.
pub const CHROME: Spring = motion::SETTLE;
/// Commit-wide colour spring for a theme or accent change.
pub const COLOR: Spring = motion::CALM;

/// A menu, palette or popover: a short lift plus a fade.
pub fn popover_transition() -> Transition {
    Transition::scale(0.97)
        .combined(Transition::offset(0.0, -4.0))
        .combined(Transition::opacity())
        .springs(SpringPair::new(motion::MORPH, motion::MORPH_EXIT))
}

/// A tiny check that pops in where "Copy" was.
pub fn copy_feedback() -> Transition {
    Transition::scale(0.7)
        .allow_small_scale()
        .combined(Transition::opacity())
        .springs(SpringPair::new(motion::POP, motion::SNAP_EXIT))
}

/// A modal panel: barely scales in place so it does not grow from nothing.
pub fn dialog_transition() -> Transition {
    Transition::scale(0.985)
        .combined(Transition::opacity())
        .springs(SpringPair::new(motion::MORPH, motion::MORPH_EXIT))
}

/// Methods for the common motion recipes, so call sites stay one short chain link.
pub trait MicroMotion {
    /// Animate colour and layout changes on this element and its descendants.
    fn micro_controls(self) -> El;
    /// [`Self::micro_controls`] plus a small press-in scale for buttons.
    fn micro_press(self) -> El;
    /// Persistent chrome: slower colour changes.
    fn micro_chrome(self) -> El;
    /// Animate as a popover when mounted or removed.
    fn micro_popover(self) -> El;
    /// Animate as a modal dialog when mounted or removed.
    fn micro_dialog(self) -> El;
}

impl MicroMotion for El {
    fn micro_controls(self) -> El {
        self.motion(CONTROL)
    }

    fn micro_press(self) -> El {
        self.motion(CONTROL).press_scale(0.97)
    }

    fn micro_chrome(self) -> El {
        self.motion(CHROME)
    }

    fn micro_popover(self) -> El {
        self.motion(CONTROL).transition(popover_transition())
    }

    fn micro_dialog(self) -> El {
        self.motion(CONTROL).transition(dialog_transition())
    }
}
