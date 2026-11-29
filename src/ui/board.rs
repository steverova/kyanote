//! Native board: tools, infinite grid, drag-created shapes, selection, properties and pan/zoom.

use rune::tok::type_;
use rune::{Color, El, Icon, LineCap, Phase, Shape, canvas_with, col, el, icon, row, text};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{BoardCard, BoardKind, BoardTool, State};
use crate::theme::{ACCENT_COUNT, Palette, accent};

const WORLD: f32 = 4000.0;

pub fn view(s: &State, p: &Palette, dark: bool) -> El {
    let t = s.t();
    let grid = canvas_with(move |_, _| {
        let mut shape = Shape::new();
        let color = if dark {
            Color::WHITE.alpha(0.035)
        } else {
            Color::BLACK.alpha(0.05)
        };
        let step = 32.0;
        let mut x = 0.0;
        while x < WORLD {
            shape = shape.line([x, 0.0], [x, WORLD], 1.0, LineCap::Butt, color);
            x += step;
        }
        let mut y = 0.0;
        while y < WORLD {
            shape = shape.line([0.0, y], [WORLD, y], 1.0, LineCap::Butt, color);
            y += step;
        }
        shape
    })
    .key("board-grid")
    .absolute(0.0, 0.0)
    .size(WORLD, WORLD);

    let mut content = el()
        .key("board-content")
        .absolute(0.0, 0.0)
        .size(WORLD, WORLD)
        .fill(Color::BLACK.alpha(0.0))
        .offset(s.board_pan[0], s.board_pan[1])
        .scale(s.board_zoom)
        .origin(0.0, 0.0)
        .on_drag(|s: &mut State, d: &mut rune::Drag, _| canvas_drag(s, d))
        .child(grid);

    for (index, card) in s.board_cards.iter().enumerate() {
        content = content.child(element(s, p, dark, index, card));
    }
    if let Some(draft) = &s.board_draft {
        content = content.child(draft_element(p, dark, draft, t.board_hint));
    }

    if s.board_tool == BoardTool::Select
        && let Some(index) = s.board_selected
        && let Some(card) = s.board_cards.get(index)
    {
        for (corner, (hx, hy)) in [
            (0u8, (card.x - 5.0, card.y - 5.0)),
            (1, (card.x + card.w - 5.0, card.y - 5.0)),
            (2, (card.x - 5.0, card.y + card.h - 5.0)),
            (3, (card.x + card.w - 5.0, card.y + card.h - 5.0)),
        ] {
            content = content.child(
                el().key(format!("board-handle-{corner}"))
                    .absolute(hx, hy)
                    .size(11.0, 11.0)
                    .radius(2.0)
                    .fill(p.text)
                    .border(2.0, p.accent)
                    .on_drag_start(move |s: &mut State, _| {
                        s.board_snapshot();
                        if let Some(card) = s.board_cards.get(index) {
                            s.board_resize = Some((index, corner, card.x, card.y, card.w, card.h));
                        }
                    })
                    .on_drag(move |s: &mut State, d: &mut rune::Drag, _| {
                        if let Some((idx, c, ox, oy, ow, oh)) = s.board_resize
                            && idx == index
                            && let Some(card) = s.board_cards.get_mut(index)
                        {
                            let (nx, ny, nw, nh) = match c {
                                0 => (ox + d.dx, oy + d.dy, ow - d.dx, oh - d.dy),
                                1 => (ox, oy + d.dy, ow + d.dx, oh - d.dy),
                                2 => (ox + d.dx, oy, ow - d.dx, oh + d.dy),
                                _ => (ox, oy, ow + d.dx, oh + d.dy),
                            };
                            if nw > 24.0 {
                                card.x = nx;
                                card.w = nw;
                            }
                            if nh > 24.0 {
                                card.y = ny;
                                card.h = nh;
                            }
                        }
                        if d.phase == Phase::Up {
                            s.board_resize = None;
                            s.board_save();
                        }
                    }),
            );
        }
    }

    let mut viewport = el()
        .key("board-canvas")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .clip_rounded(0.0)
        .on_wheel(|s: &mut State, e: rune::WheelEvent, _| {
            if e.mods.cmd || e.mods.ctrl {
                s.board_zoom_by(if e.dy > 0.0 { 0.9 } else { 1.1 });
            } else {
                s.board_pan[0] -= e.dx;
                s.board_pan[1] -= e.dy;
            }
            true
        })
        .child(content);

    if let Some(index) = s.board_selected
        && let Some(card) = s.board_cards.get(index)
    {
        viewport = viewport.child(properties(s, p, dark, card, index).absolute(12.0, 12.0));
    }

    viewport = viewport.child(
        row()
            .key("board-zoom")
            .h(28.0)
            .px(4.0)
            .gap(2.0)
            .center_y()
            .radius(8.0)
            .fill(p.card)
            .border(1.0, p.border)
            .pin(Some(12.0), None, None, Some(12.0))
            .child(zoom_button("board-zoom-out", "−", p, |s| {
                s.board_zoom_by(0.8)
            }))
            .child(
                text(format!("{:.0}%", s.board_zoom * 100.0))
                    .key("board-zoom-value")
                    .font(type_::SECTION)
                    .color(p.muted)
                    .w(42.0)
                    .center(),
            )
            .child(zoom_button("board-zoom-in", "+", p, |s| {
                s.board_zoom_by(1.25)
            }))
            .child(zoom_button("board-zoom-reset", "1:1", p, |s| {
                s.board_zoom = 1.0
            })),
    );

    let title = row()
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
                .key("board-close")
                .role("button")
                .label(t.close)
                .size(26.0, 26.0)
                .center()
                .radius(6.0)
                .hover(p.hover)
                .on_press(|s: &mut State| s.close_board())
                .micro_press()
                .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
        );

    let tools = row()
        .key("board-tools")
        .w_full()
        .h(40.0)
        .px(10.0)
        .gap(3.0)
        .center_y()
        .fill(p.sidebar)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .micro_controls()
        .child(tool(
            s,
            "board-select",
            &icons::CURSOR,
            t.select_tool,
            p,
            BoardTool::Select,
        ))
        .child(tool(
            s,
            "board-hand",
            &icons::HAND,
            t.hand_tool,
            p,
            BoardTool::Hand,
        ))
        .child(separator(p))
        .child(tool(
            s,
            "board-tool-card",
            &icons::FILE_TEXT,
            t.board_card,
            p,
            BoardTool::Card,
        ))
        .child(tool(
            s,
            "board-tool-rect",
            &icons::SQUARE,
            t.rectangle,
            p,
            BoardTool::Rect,
        ))
        .child(tool(
            s,
            "board-tool-ellipse",
            &icons::CIRCLE,
            t.ellipse,
            p,
            BoardTool::Ellipse,
        ))
        .child(tool(
            s,
            "board-tool-diamond",
            &icons::DIAMOND,
            t.diamond,
            p,
            BoardTool::Diamond,
        ))
        .child(tool(
            s,
            "board-eraser",
            &icons::ERASER,
            t.eraser,
            p,
            BoardTool::Eraser,
        ))
        .child(separator(p))
        .child(colors(s, p, dark))
        .child(el().grow(1.0))
        .child(icon_tool("board-undo", &icons::UNDO, t.undo, p, |s| {
            s.board_undo()
        }))
        .child(icon_tool("board-redo", &icons::REDO, t.redo, p, |s| {
            s.board_redo()
        }))
        .children(s.board_selected.map(|_| {
            icon_tool("board-delete", &icons::TRASH, t.delete, p, |s| {
                s.delete_board_selected()
            })
        }));

    col()
        .key("board")
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(p.bg)
        .child(title)
        .child(tools)
        .child(viewport)
}

fn canvas_drag(s: &mut State, d: &mut rune::Drag) {
    match s.board_tool {
        BoardTool::Hand => match d.phase {
            Phase::Down => s.board_pan_start = Some(s.board_pan),
            Phase::Move => {
                if let Some(start) = s.board_pan_start {
                    s.board_pan = [start[0] + d.dx, start[1] + d.dy];
                }
            }
            Phase::Up => s.board_pan_start = None,
        },
        BoardTool::Select => {
            if d.phase == Phase::Down {
                s.board_selected = None;
            }
        }
        BoardTool::Eraser => {}
        tool => {
            let kind = match tool {
                BoardTool::Card => BoardKind::Card,
                BoardTool::Rect => BoardKind::Rect,
                BoardTool::Ellipse => BoardKind::Ellipse,
                BoardTool::Diamond => BoardKind::Diamond,
                _ => return,
            };
            if d.phase == Phase::Down {
                let label = if kind == BoardKind::Card {
                    format!("{} {}", s.t().board_card, s.board_cards.len() + 1)
                } else {
                    String::new()
                };
                s.board_draft = Some(BoardCard {
                    x: d.start_x,
                    y: d.start_y,
                    w: 0.0,
                    h: 0.0,
                    kind,
                    color: s.board_color,
                    fill: s.board_fill,
                    stroke: 2.0,
                    opacity: 1.0,
                    label,
                });
            }
            if d.phase == Phase::Move
                && let Some(draft) = &mut s.board_draft
            {
                draft.x = d.start_x.min(d.x);
                draft.y = d.start_y.min(d.y);
                draft.w = (d.x - d.start_x).abs();
                draft.h = (d.y - d.start_y).abs();
            }
            if d.phase == Phase::Up {
                s.board_commit_draft();
            }
        }
    }
}

fn element(s: &State, p: &Palette, dark: bool, index: usize, card: &BoardCard) -> El {
    let selected = s.board_selected == Some(index);
    let mut el = el()
        .key(format!("board-card-{index}"))
        .absolute(card.x, card.y)
        .size(card.w, card.h)
        .opacity(card.opacity);
    if selected {
        el = el.border(2.0, p.text);
    }
    match s.board_tool {
        BoardTool::Select => {
            el = el
                .on_press(move |s: &mut State| s.board_selected = Some(index))
                .on_drag_start(move |s: &mut State, _| {
                    s.board_selected = Some(index);
                    s.board_snapshot();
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
                        s.board_save();
                    }
                })
                .micro_press();
        }
        BoardTool::Eraser => {
            el = el.on_press(move |s: &mut State| {
                s.board_selected = Some(index);
                s.delete_board_selected();
            });
        }
        _ => {}
    }
    el.child(body(card, p, dark))
}

fn draft_element(p: &Palette, dark: bool, draft: &BoardCard, hint: &str) -> El {
    el().key("board-draft")
        .absolute(draft.x, draft.y)
        .size(draft.w.max(1.0), draft.h.max(1.0))
        .opacity(0.7)
        .border(1.0, p.accent)
        .child(body_with_hint(draft, p, dark, hint))
}

fn body(card: &BoardCard, p: &Palette, dark: bool) -> El {
    body_with_hint(card, p, dark, "")
}

fn body_with_hint(card: &BoardCard, p: &Palette, dark: bool, hint: &str) -> El {
    let stroke = accent(card.color.min(ACCENT_COUNT - 1), dark);
    let fill = card.fill.map(|i| accent(i.min(ACCENT_COUNT - 1), dark));
    match card.kind {
        BoardKind::Card => el()
            .w_full()
            .h_full()
            .radius(10.0)
            .fill(
                fill.map(|c| c.alpha(0.16))
                    .unwrap_or(Color::BLACK.alpha(0.0)),
            )
            .border(card.stroke, stroke)
            .child(
                col()
                    .padding(12.0)
                    .gap(6.0)
                    .child(text(card.label.clone()).font(type_::LABEL).color(p.text))
                    .children(
                        (!hint.is_empty())
                            .then(|| text(hint).font(type_::SECTION).color(p.faint).wrap()),
                    ),
            ),
        BoardKind::Rect => el()
            .w_full()
            .h_full()
            .radius(7.0)
            .fill(
                fill.map(|c| c.alpha(0.2))
                    .unwrap_or(Color::BLACK.alpha(0.0)),
            )
            .border(card.stroke, stroke),
        BoardKind::Ellipse => shape(card, dark, ShapeKind::Ellipse),
        BoardKind::Diamond => shape(card, dark, ShapeKind::Diamond),
    }
}

#[derive(Clone, Copy)]
enum ShapeKind {
    Ellipse,
    Diamond,
}

fn shape(card: &BoardCard, dark: bool, kind: ShapeKind) -> El {
    let stroke = accent(card.color.min(ACCENT_COUNT - 1), dark);
    let fill = card.fill.map(|i| accent(i.min(ACCENT_COUNT - 1), dark));
    let w = card.w;
    let h = card.h;
    let width = card.stroke;
    canvas_with(move |_, _| {
        let cx = w / 2.0;
        let cy = h / 2.0;
        let points = match kind {
            ShapeKind::Diamond => vec![[cx, 0.0], [w, cy], [cx, h], [0.0, cy]],
            ShapeKind::Ellipse => (0..48)
                .map(|i| {
                    let a = i as f32 / 48.0 * std::f32::consts::TAU;
                    [cx + cx * a.cos(), cy + cy * a.sin()]
                })
                .collect(),
        };
        let mut shape = Shape::new();
        if let Some(fill) = fill {
            shape = shape.fill(points.clone(), fill.alpha(0.2));
        }
        shape.stroke_with(points, true, width, LineCap::Round, stroke)
    })
    .w_full()
    .h_full()
}

fn properties(s: &State, p: &Palette, dark: bool, card: &BoardCard, _index: usize) -> El {
    let mut panel = col()
        .key("board-properties")
        .w(196.0)
        .gap(6.0)
        .padding(10.0)
        .radius(10.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(18.0, 40.0, Color::BLACK.alpha(0.35))
        .micro_controls()
        .child(label(p, s.t().stroke))
        .child(swatches(p, dark, card.color, |s, i| s.set_board_stroke(i)))
        .child(label(p, s.t().background))
        .child(fill_swatches(p, dark, card.fill, |s, fill| {
            s.set_board_fill(fill)
        }))
        .child(label(p, s.t().stroke_width))
        .child(
            row()
                .gap(4.0)
                .child(chip(p, "1", card.stroke <= 1.0, |s| {
                    s.set_board_stroke_width(1.0)
                }))
                .child(chip(p, "2", card.stroke > 1.0 && card.stroke < 3.0, |s| {
                    s.set_board_stroke_width(2.0)
                }))
                .child(chip(p, "4", card.stroke >= 3.0, |s| {
                    s.set_board_stroke_width(4.0)
                })),
        )
        .child(label(p, s.t().opacity))
        .child(
            row()
                .gap(4.0)
                .child(chip(p, "100", card.opacity >= 0.9, |s| {
                    s.set_board_opacity(1.0)
                }))
                .child(chip(
                    p,
                    "60",
                    card.opacity > 0.4 && card.opacity < 0.9,
                    |s| s.set_board_opacity(0.6),
                ))
                .child(chip(p, "30", card.opacity <= 0.4, |s| {
                    s.set_board_opacity(0.3)
                })),
        )
        .child(separator(p))
        .child(
            row()
                .gap(4.0)
                .child(icon_tool(
                    "board-duplicate",
                    &icons::COPY,
                    s.t().duplicate,
                    p,
                    |s| s.duplicate_board_selected(),
                ))
                .child(icon_tool(
                    "board-back",
                    &icons::BACK,
                    s.t().send_back,
                    p,
                    |s| s.board_layer(false),
                ))
                .child(icon_tool(
                    "board-front",
                    &icons::FRONT,
                    s.t().bring_front,
                    p,
                    |s| s.board_layer(true),
                ))
                .child(icon_tool(
                    "board-delete",
                    &icons::TRASH,
                    s.t().delete,
                    p,
                    |s| s.delete_board_selected(),
                )),
        );
    panel = panel.child(el().h(2.0));
    panel
}

fn label(p: &Palette, text_value: &str) -> El {
    text(text_value).font(type_::SECTION).color(p.faint)
}

fn swatches(
    p: &Palette,
    dark: bool,
    selected: usize,
    f: impl Fn(&mut State, usize) + 'static + Copy,
) -> El {
    let mut row = row().gap(4.0);
    for i in 0..ACCENT_COUNT {
        let on = selected == i;
        row = row.child(
            el().key(format!("board-stroke-{i}"))
                .role("radio")
                .checked(on)
                .size(20.0, 20.0)
                .radius(10.0)
                .fill(accent(i, dark))
                .border(
                    if on { 2.0 } else { 1.0 },
                    if on { p.text } else { p.border },
                )
                .on_press(move |s: &mut State| f(s, i))
                .micro_press(),
        );
    }
    row
}

fn fill_swatches(
    p: &Palette,
    dark: bool,
    selected: Option<usize>,
    f: impl Fn(&mut State, Option<usize>) + 'static + Copy,
) -> El {
    let mut row = row().gap(4.0);
    row = row.child(
        el().key("board-fill-none")
            .role("radio")
            .checked(selected.is_none())
            .size(20.0, 20.0)
            .radius(10.0)
            .fill(p.bg)
            .border(1.0, p.border)
            .on_press(move |s: &mut State| f(s, None))
            .micro_press()
            .child(icon(&icons::CLOSE, 10.0).color(p.faint)),
    );
    for i in 0..ACCENT_COUNT {
        let on = selected == Some(i);
        row = row.child(
            el().key(format!("board-fill-{i}"))
                .role("radio")
                .checked(on)
                .size(20.0, 20.0)
                .radius(10.0)
                .fill(accent(i, dark))
                .border(
                    if on { 2.0 } else { 1.0 },
                    if on { p.text } else { p.border },
                )
                .on_press(move |s: &mut State| f(s, Some(i)))
                .micro_press(),
        );
    }
    row
}

fn chip(p: &Palette, label: &'static str, on: bool, f: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(format!("board-chip-{label}"))
        .role("button")
        .label(label)
        .h(24.0)
        .px(8.0)
        .center()
        .radius(5.0)
        .fill(if on { p.accent_soft } else { p.bg })
        .border(1.0, if on { p.accent } else { p.border })
        .on_press(f)
        .micro_press()
        .child(
            text(label)
                .font(type_::SECTION)
                .color(if on { p.accent } else { p.muted }),
        )
}

fn tool(
    s: &State,
    key: &'static str,
    glyph: &'static Icon,
    label: &str,
    p: &Palette,
    value: BoardTool,
) -> El {
    let on = s.board_tool == value;
    let mut button = row()
        .key(key)
        .role("button")
        .label(label)
        .help(label)
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .on_press(move |s: &mut State| s.set_board_tool(value))
        .micro_press();
    if on {
        button = button.fill(p.accent_soft);
    } else {
        button = button.hover(p.hover);
    }
    button.child(icon(glyph, 14.0).color(if on { p.accent } else { p.muted }))
}

fn icon_tool(
    key: &'static str,
    glyph: &'static Icon,
    label: &str,
    p: &Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .help(label)
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .hover(p.hover)
        .on_press(f)
        .micro_press()
        .child(icon(glyph, 14.0).color(p.muted))
}

fn zoom_button(
    key: &'static str,
    label: &'static str,
    p: &Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .size(22.0, 22.0)
        .center()
        .radius(5.0)
        .hover(p.hover)
        .on_press(f)
        .micro_press()
        .child(text(label).font(type_::SECTION).color(p.muted))
}

fn colors(s: &State, p: &Palette, dark: bool) -> El {
    let mut bar = row().key("board-colors").gap(3.0).center_y();
    for i in 0..ACCENT_COUNT {
        let on = s.board_color == i;
        bar = bar.child(
            el().key(format!("board-color-{i}"))
                .role("radio")
                .checked(on)
                .size(17.0, 17.0)
                .radius(9.0)
                .fill(accent(i, dark))
                .border(
                    if on { 2.0 } else { 1.0 },
                    if on { p.text } else { p.border },
                )
                .on_press(move |s: &mut State| s.set_board_stroke(i))
                .micro_press(),
        );
    }
    bar
}

fn separator(p: &Palette) -> El {
    el().w(1.0).h(20.0).mx(4.0).fill(p.border)
}
