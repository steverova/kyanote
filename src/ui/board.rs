//! Experimental native board: a grid with draggable cards. This branch is the board playground.

use rune::tok::type_;
use rune::{Color, El, LineCap, Phase, Shape, canvas_with, col, el, icon, row, text};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

pub fn view(s: &State, p: &Palette, dark: bool) -> El {
    let t = s.t();
    let grid_color = if dark {
        Color::WHITE.alpha(0.035)
    } else {
        Color::BLACK.alpha(0.05)
    };
    let grid = canvas_with(move |[w, h], _| {
        let mut shape = Shape::new();
        let step = 32.0;
        let mut x = 0.0;
        while x < w {
            shape = shape.line([x, 0.0], [x, h], 1.0, LineCap::Butt, grid_color);
            x += step;
        }
        let mut y = 0.0;
        while y < h {
            shape = shape.line([0.0, y], [w, y], 1.0, LineCap::Butt, grid_color);
            y += step;
        }
        shape
    })
    .key("board-grid")
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));

    let mut canvas = el()
        .key("board-canvas")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(p.bg)
        .clip_rounded(0.0)
        .child(grid);
    for (index, card) in s.board_cards.iter().enumerate() {
        canvas = canvas.child(
            el().key(format!("board-card-{index}"))
                .absolute(card.x, card.y)
                .size(190.0, 108.0)
                .radius(10.0)
                .fill(p.accent_soft)
                .border(1.0, p.accent.alpha(0.55))
                .on_drag_start(move |s: &mut State, _| {
                    if let Some(card) = s.board_cards.get(index) {
                        s.board_drag = Some((index, card.x, card.y));
                    }
                })
                .on_drag(move |s: &mut State, d: &mut rune::Drag, _| {
                    if let Some((drag, ox, oy)) = s.board_drag
                        && drag == index
                        && let Some(card) = s.board_cards.get_mut(index)
                    {
                        card.x = ox + d.dx;
                        card.y = oy + d.dy;
                    }
                    if d.phase == Phase::Up {
                        s.board_drag = None;
                    }
                })
                .micro_press()
                .child(
                    col()
                        .padding(12.0)
                        .gap(6.0)
                        .child(text(card.label.clone()).font(type_::LABEL).color(p.text))
                        .child(
                            text(t.board_hint)
                                .font(type_::SECTION)
                                .color(p.faint)
                                .wrap(),
                        ),
                ),
        );
    }

    let header = row()
        .key("board-bar")
        .w_full()
        .h(44.0)
        .px(12.0)
        .gap(8.0)
        .center_y()
        .fill(p.sidebar)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .child(icon(&icons::BOARD, 16.0).color(p.accent))
        .child(text(t.board_experimental).font(type_::TITLE).color(p.text))
        .child(text(t.board_hint).font(type_::SECTION).color(p.faint))
        .child(el().grow(1.0))
        .child(
            row()
                .key("board-add")
                .role("button")
                .label(t.board_card)
                .h(28.0)
                .px(9.0)
                .gap(6.0)
                .center_y()
                .radius(6.0)
                .fill(p.accent_soft)
                .hover(p.hover)
                .on_press(|s: &mut State| s.add_board_card())
                .micro_press()
                .child(icon(&icons::PLUS, 13.0).color(p.accent))
                .child(text(t.board_card).font(type_::LABEL).color(p.accent)),
        )
        .child(
            row()
                .key("board-close")
                .role("button")
                .label(t.close)
                .size(26.0, 26.0)
                .center()
                .radius(6.0)
                .hover(p.hover)
                .on_press(|s: &mut State| s.board_open = false)
                .micro_press()
                .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
        );

    col()
        .key("board")
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(p.bg)
        .child(header)
        .child(canvas)
}
