//! Local version history for the current note.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::ui::type_;
use rune::{El, col, el, icon, row, text};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn overlay(s: &State, p: &Palette) -> El {
    let t = s.t();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or(0);
    let mut list = col().key("history-list").w_full().gap(2.0);
    if s.history_entries.is_empty() {
        list = list.child(
            text(t.history_empty)
                .font(type_::body())
                .color(p.faint)
                .padding(18.0),
        );
    }
    for entry in &s.history_entries {
        let id = entry.id;
        list = list.child(
            row()
                .key(format!("history-{id}"))
                .w_full()
                .h(38.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .hover(p.hover)
                .child(icon(&icons::CLOCK, 14.0).color(p.muted))
                .child(
                    text(age(now.saturating_sub(entry.at)))
                        .font(type_::section())
                        .color(p.text)
                        .grow(1.0),
                )
                .child(
                    row()
                        .key(format!("history-restore-{id}"))
                        .role("button")
                        .focusable(true)
                        .label(t.restore)
                        .h(26.0)
                        .px(9.0)
                        .center()
                        .radius(5.0)
                        .fill(p.accent_soft)
                        .on_press(move |s: &mut State| s.restore_history(id))
                        .micro_press()
                        .child(text(t.restore).font(type_::section()).color(p.accent)),
                ),
        );
    }

    let panel = col()
        .key("history")
        .w(460.0)
        .h(380.0)
        .gap(10.0)
        .padding(16.0)
        .radius(12.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(24.0, 50.0, rune::Color::BLACK.alpha(0.4))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(icon(&icons::HISTORY, 16.0).color(p.accent))
                .child(text(t.history).font(type_::title()).color(p.text).grow(1.0))
                .child(
                    text(s.history_path.rsplit('/').next().unwrap_or(&s.history_path))
                        .font(type_::section())
                        .color(p.faint),
                )
                .child(
                    row()
                        .key("history-close")
                        .role("button")
                        .focusable(true)
                        .label(t.close)
                        .size(24.0, 24.0)
                        .center()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.close_history())
                        .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
                ),
        )
        .child(
            el().key("history-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(rune::ScrollSpec {
                    stick_bottom: false,
                })
                .child(list),
        );

    el().key("history-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rune::Color::BLACK.alpha(0.42))
        .center()
        .modal(true, |s: &mut State| s.close_history())
        .child(panel)
}

fn age(seconds: u64) -> String {
    if seconds < 60 {
        "just now".into()
    } else if seconds < 3_600 {
        format!("{}m ago", seconds / 60)
    } else if seconds < 86_400 {
        format!("{}h ago", seconds / 3_600)
    } else {
        format!("{}d ago", seconds / 86_400)
    }
}
