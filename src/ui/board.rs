//! Native board: tools, infinite grid, drag-created shapes, selection, properties and pan/zoom.

use crate::ui::type_;
use rune::{
    Align, Color, Cursor, El, Family, Icon, Key, KeyEvent, LineCap, Phase, ScrollSpec, Shape,
    TextStyle, Tx, canvas_with, col, el, icon, row, text, text_input,
};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{BoardCard, BoardKind, BoardTool, State};
use crate::theme::{ACCENT_COUNT, Palette, accent};

const WORLD: f32 = 100_000.0;

pub fn view(s: &State, p: &Palette, dark: bool) -> El {
    let t = s.t();
    let pan = s.board_pan;
    let zoom = s.board_zoom;
    let grid = canvas_with(move |size, _| {
        let [width, height] = size;
        let mut shape = Shape::new();
        let color = if dark {
            Color::WHITE.alpha(0.035)
        } else {
            Color::BLACK.alpha(0.05)
        };
        let step = (32.0 * zoom).max(4.0);
        let start_x = pan[0].rem_euclid(step);
        let start_y = pan[1].rem_euclid(step);
        let mut x = start_x;
        while x < width {
            shape = shape.line([x, 0.0], [x, height], 1.0, LineCap::Butt, color);
            x += step;
        }
        let mut y = start_y;
        while y < height {
            shape = shape.line([0.0, y], [width, y], 1.0, LineCap::Butt, color);
            y += step;
        }
        shape
    })
    .key("board-grid")
    .absolute(0.0, 0.0)
    .w_full()
    .h_full();

    let mut content = el()
        .key("board-content")
        .absolute(0.0, 0.0)
        .size(WORLD, WORLD)
        .fill(Color::BLACK.alpha(0.0))
        .offset(s.board_pan[0], s.board_pan[1])
        .scale(s.board_zoom)
        .origin(0.0, 0.0)
        .on_drag(|s: &mut State, d: &mut rune::Drag, tx: &mut Tx| canvas_drag(s, d, tx));

    for (index, card) in s.board_cards.iter().enumerate() {
        content = content.child(element(s, p, dark, index, card));
        if matches!(s.board_tool, BoardTool::Line | BoardTool::Arrow)
            && matches!(
                card.kind,
                BoardKind::Card | BoardKind::Rect | BoardKind::Ellipse | BoardKind::Diamond
            )
        {
            for side in 0..4 {
                let [x, y] = State::board_anchor(card, side);
                content = content.child(
                    el().key(format!("board-node-{}-{side}", card.id))
                        .absolute(x - 4.0, y - 4.0)
                        .size(8.0, 8.0)
                        .radius(4.0)
                        .fill(p.accent.alpha(0.55))
                        .border(1.0, p.text),
                );
            }
        }
    }
    if let Some(draft) = &s.board_draft {
        content = content.child(draft_element(p, dark, draft, t.board_hint));
    }
    if let Some(points) = &s.board_stroke {
        let points = points.clone();
        let color = accent(s.board_color.min(ACCENT_COUNT - 1), dark);
        let arrow = s.board_tool == BoardTool::Arrow;
        content = content.child(
            canvas_with(move |_, _| path_shape(&points, 0, u8::from(arrow), color, 2.0, 0))
                .absolute(0.0, 0.0)
                .size(WORLD, WORLD),
        );
    }
    if let Some([x, y, w, h]) = s.board_marquee {
        content = content.child(
            el().key("board-marquee")
                .absolute(x, y)
                .size(w.max(1.0), h.max(1.0))
                .fill(p.accent.alpha(0.10))
                .border(1.0, p.accent),
        );
    }

    let single = s.board_extra_selected.is_empty();
    if s.board_tool == BoardTool::Select
        && !s.board_space
        && single
        && let Some(index) = s.board_selected
        && let Some(card) = s.board_cards.get(index)
        && !card.locked
    {
        if matches!(card.kind, BoardKind::Line | BoardKind::Arrow) && card.points.len() >= 2 {
            for (which, point) in card.points.iter().take(2).enumerate() {
                let hx = card.x + point[0] * card.w - 5.5;
                let hy = card.y + point[1] * card.h - 5.5;
                content = content.child(
                    el().key(format!("board-point-{}-{which}", card.id))
                        .absolute(hx, hy)
                        .size(11.0, 11.0)
                        .radius(11.0)
                        .fill(p.accent)
                        .border(2.0, p.text)
                        .cursor(Cursor::Move)
                        .on_drag(move |s: &mut State, d: &mut rune::Drag, _| {
                            if d.phase == Phase::Down {
                                s.board_snapshot();
                                s.board_select_only(index);
                                if let Some(card) = s.board_cards.get(index)
                                    && let Some(point) = card.points.get(which)
                                {
                                    s.board_point_drag = Some((
                                        index,
                                        which,
                                        [card.x + point[0] * card.w, card.y + point[1] * card.h],
                                    ));
                                }
                            }
                            if d.phase == Phase::Move
                                && let Some((idx, point, origin)) = s.board_point_drag
                                && idx == index
                            {
                                let zoom = s.board_zoom;
                                s.board_move_point(
                                    index,
                                    point,
                                    origin[0] + d.dx / zoom,
                                    origin[1] + d.dy / zoom,
                                );
                            }
                            if d.phase == Phase::Up {
                                s.board_point_drag = None;
                                s.board_save();
                            }
                        }),
                );
            }
        } else {
            for (corner, (hx, hy)) in [
                (0u8, (card.x - 5.0, card.y - 5.0)),
                (1, (card.x + card.w - 5.0, card.y - 5.0)),
                (2, (card.x - 5.0, card.y + card.h - 5.0)),
                (3, (card.x + card.w - 5.0, card.y + card.h - 5.0)),
            ] {
                content = content.child(
                    el().key(format!("board-handle-{}-{corner}", card.id))
                        .absolute(hx, hy)
                        .size(11.0, 11.0)
                        .radius(2.0)
                        .fill(p.text)
                        .border(2.0, p.accent)
                        .cursor(if corner == 0 || corner == 3 {
                            Cursor::ResizeNwse
                        } else {
                            Cursor::ResizeNesw
                        })
                        .on_drag(move |s: &mut State, d: &mut rune::Drag, _| {
                            if d.phase == Phase::Down {
                                s.board_resize_moved = false;
                                if let Some(card) = s.board_cards.get(index) {
                                    s.board_resize =
                                        Some((index, corner, card.x, card.y, card.w, card.h));
                                }
                            }
                            if d.phase == Phase::Move && !s.board_resize_moved {
                                s.board_snapshot();
                                s.board_resize_moved = true;
                            }
                            if let Some((idx, c, ox, oy, ow, oh)) = s.board_resize
                                && idx == index
                                && let Some(card) = s.board_cards.get_mut(index)
                            {
                                let (dx, dy) = (d.dx / s.board_zoom, d.dy / s.board_zoom);
                                let (nx, ny, nw, nh) = match c {
                                    0 => (ox + dx, oy + dy, ow - dx, oh - dy),
                                    1 => (ox, oy + dy, ow + dx, oh - dy),
                                    2 => (ox + dx, oy, ow - dx, oh + dy),
                                    _ => (ox, oy, ow + dx, oh + dy),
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
                            if d.phase == Phase::Move {
                                s.board_update_bindings();
                            }
                            if d.phase == Phase::Up {
                                s.board_resize = None;
                                s.board_resize_moved = false;
                                s.board_save();
                            }
                        }),
                );
            }
        }
    }

    let mut viewport = el()
        .key("board-canvas")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .clip_rounded(0.0)
        .cursor(if s.board_space || s.board_tool == BoardTool::Hand {
            if s.board_pan_start.is_some() {
                Cursor::Grabbing
            } else {
                Cursor::Grab
            }
        } else if s.board_tool == BoardTool::Text {
            Cursor::Text
        } else if s.board_tool == BoardTool::Select {
            Cursor::Default
        } else {
            Cursor::Crosshair
        })
        .on_wheel(|s: &mut State, e: rune::WheelEvent, _| {
            if e.mods.cmd || e.mods.ctrl {
                s.board_zoom_at(if e.dy > 0.0 { 0.9 } else { 1.1 }, e.x, e.y);
            } else {
                s.board_pan[0] -= e.dx;
                s.board_pan[1] -= e.dy;
            }
            true
        });

    if s.board_grid {
        viewport = viewport.child(grid);
    }
    viewport = viewport.child(content);

    if s.board_props_open || s.board_selected.is_some() {
        let card = s.board_properties_card();
        viewport = viewport.child(properties(s, p, dark, &card, 0).absolute(12.0, 12.0));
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
                    .font(type_::section())
                    .color(p.muted)
                    .w(42.0)
                    .center(),
            )
            .child(zoom_button("board-zoom-in", "+", p, |s| {
                s.board_zoom_by(1.25)
            }))
            .child(zoom_button("board-zoom-reset", "1:1", p, |s| {
                s.board_zoom_reset()
            }))
            .child(zoom_icon(
                "board-zoom-fit",
                &icons::FIT,
                "Zoom to fit",
                p,
                |s| s.board_zoom_fit(false),
            ))
            .child(zoom_icon(
                "board-grid-toggle",
                &icons::GRID,
                "Grid",
                p,
                |s| s.toggle_board_grid(),
            )),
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
        .child(
            text(t.board_experimental)
                .font(type_::title())
                .color(p.text),
        )
        .child(text(t.board_hint).font(type_::section()).color(p.faint))
        .child(
            text(format!("Boards/{}", s.board_file))
                .key("board-file")
                .font(type_::section())
                .color(p.faint.alpha(0.8))
                .truncate(),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .key("board-new-file")
                .role("button")
                .focusable(true)
                .label(t.new_board)
                .h(24.0)
                .px(8.0)
                .gap(4.0)
                .center_y()
                .radius(5.0)
                .hover(p.hover)
                .on_press(|s: &mut State| s.new_board_file())
                .micro_press()
                .child(icon(&icons::PLUS, 12.0).color(p.accent))
                .child(text(t.new_board).font(type_::section()).color(p.muted)),
        )
        .child(
            row()
                .key("board-close")
                .role("button")
                .focusable(true)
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
        .child(tool_lock(s, p))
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
        .child(separator(p))
        .child(tool(
            s,
            "board-tool-text",
            &icons::TEXT,
            t.text_tool,
            p,
            BoardTool::Text,
        ))
        .child(tool(
            s,
            "board-tool-draw",
            &icons::DRAW,
            t.draw_tool,
            p,
            BoardTool::Draw,
        ))
        .child(tool(
            s,
            "board-tool-line",
            &icons::LINE,
            t.line_tool,
            p,
            BoardTool::Line,
        ))
        .child(tool(
            s,
            "board-tool-arrow",
            &icons::ARROW,
            t.arrow_tool,
            p,
            BoardTool::Arrow,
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
        .child(icon_tool(
            "board-properties-toggle",
            &icons::PALETTE,
            t.properties,
            p,
            |s| s.toggle_board_properties(),
        ))
        .child(el().grow(1.0))
        .child(icon_tool("board-undo", &icons::UNDO, t.undo, p, |s| {
            s.board_undo()
        }))
        .child(icon_tool("board-redo", &icons::REDO, t.redo, p, |s| {
            s.board_redo()
        }))
        .child(icon_tool_tx(
            "board-export",
            &icons::FILE_DOWN,
            t.export_png,
            p,
            |s, tx| s.export_board_png(tx),
        ))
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

fn canvas_drag(s: &mut State, d: &mut rune::Drag, tx: &mut Tx) {
    if s.board_space || s.board_tool == BoardTool::Hand {
        match d.phase {
            Phase::Down => s.board_pan_start = Some(s.board_pan),
            Phase::Move => {
                if let Some(start) = s.board_pan_start {
                    s.board_pan = [start[0] + d.dx, start[1] + d.dy];
                }
            }
            Phase::Up => s.board_pan_start = None,
        }
        return;
    }
    match s.board_tool {
        BoardTool::Select => match d.phase {
            Phase::Down => {
                if s.board_text_edit.is_some() {
                    s.commit_board_text();
                }
                s.board_clear_selection();
                s.board_marquee = Some([d.start_x, d.start_y, 0.0, 0.0]);
            }
            Phase::Move => {
                if let Some(rect) = &mut s.board_marquee {
                    rect[0] = d.start_x.min(d.x);
                    rect[1] = d.start_y.min(d.y);
                    rect[2] = (d.x - d.start_x).abs();
                    rect[3] = (d.y - d.start_y).abs();
                }
            }
            Phase::Up => {
                if let Some(rect) = s.board_marquee.take()
                    && (rect[2] > 4.0 || rect[3] > 4.0)
                {
                    s.board_select_rect(rect);
                }
            }
        },
        BoardTool::Eraser => {
            if matches!(d.phase, Phase::Move | Phase::Up) {
                s.erase_board_at(d.x, d.y);
            }
        }
        BoardTool::Text => {
            if d.phase == Phase::Down {
                s.add_board_text(d.start_x, d.start_y);
                tx.focus_when_shown("board-text-input", false);
            }
        }
        BoardTool::Draw | BoardTool::Line | BoardTool::Arrow => {
            let kind = match s.board_tool {
                BoardTool::Draw => BoardKind::Draw,
                BoardTool::Line => BoardKind::Line,
                _ => BoardKind::Arrow,
            };
            match d.phase {
                Phase::Down => {
                    s.board_stroke = Some(vec![[d.start_x, d.start_y]]);
                }
                Phase::Move => {
                    if let Some(points) = &mut s.board_stroke {
                        if matches!(s.board_tool, BoardTool::Line | BoardTool::Arrow) {
                            if points.len() < 2 {
                                points.push([d.x, d.y]);
                            } else {
                                points[1] = [d.x, d.y];
                            }
                        } else if points
                            .last()
                            .is_none_or(|p| (p[0] - d.x).abs() + (p[1] - d.y).abs() > 1.5)
                        {
                            points.push([d.x, d.y]);
                        }
                    }
                }
                Phase::Up => {
                    let mut points = s.board_stroke.take().unwrap_or_default();
                    if matches!(s.board_tool, BoardTool::Line | BoardTool::Arrow) {
                        if points.len() < 2 {
                            points.push([d.x, d.y]);
                        } else {
                            points[1] = [d.x, d.y];
                        }
                    } else if points
                        .last()
                        .is_none_or(|p| (p[0] - d.x).abs() + (p[1] - d.y).abs() > 1.5)
                    {
                        points.push([d.x, d.y]);
                    }
                    s.board_commit_path(points, kind);
                }
            }
        }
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
                    id: 0,
                    x: d.start_x,
                    y: d.start_y,
                    w: 0.0,
                    h: 0.0,
                    kind,
                    color: s.board_color,
                    fill: s.board_fill,
                    stroke: s.board_width,
                    opacity: 1.0,
                    label,
                    points: Vec::new(),
                    text_size: 18.0,
                    font: 0,
                    stroke_style: s.board_style,
                    round: s.board_round,
                    align: 0,
                    start_head: None,
                    end_head: None,
                    locked: false,
                    start_bind: None,
                    end_bind: None,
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
    let selected = s.board_is_selected(index);
    let editing = s
        .board_text_edit
        .as_ref()
        .is_some_and(|(edit_index, _)| *edit_index == index);
    let mut el = el()
        .key(format!("board-card-{}", card.id))
        .label(if card.label.trim().is_empty() {
            format!("Shape {}", card.id)
        } else {
            card.label.clone()
        })
        .absolute(card.x, card.y)
        .size(card.w, card.h)
        .opacity(card.opacity);
    if selected {
        el = el.border(2.0, p.text);
    }
    match s.board_tool {
        BoardTool::Select if !s.board_space && !editing && !card.locked => {
            el = el
                .cursor(Cursor::Move)
                .on_press(move |s: &mut State| {
                    if s.board_text_edit.is_some() {
                        s.commit_board_text();
                    }
                    s.board_focus(index);
                })
                .on_drag(move |s: &mut State, d: &mut rune::Drag, _| {
                    if d.phase == Phase::Down {
                        if s.board_text_edit.is_some() {
                            s.commit_board_text();
                        }
                        s.board_focus(index);
                        s.board_drag_moved = false;
                        s.board_drag = s
                            .board_selection_indices()
                            .into_iter()
                            .filter_map(|i| s.board_cards.get(i).map(|card| (i, card.x, card.y)))
                            .collect();
                    }
                    if d.phase == Phase::Move && !s.board_drag_moved {
                        s.board_snapshot();
                        s.board_drag_moved = true;
                    }
                    if d.phase == Phase::Move {
                        let (dx, dy) = (d.dx / s.board_zoom, d.dy / s.board_zoom);
                        for (drag, ox, oy) in s.board_drag.clone() {
                            if let Some(card) = s.board_cards.get_mut(drag) {
                                card.x = ox + dx;
                                card.y = oy + dy;
                            }
                        }
                        s.board_update_bindings();
                    }
                    if d.phase == Phase::Up {
                        s.board_drag.clear();
                        s.board_drag_moved = false;
                        s.board_save();
                    }
                })
                .micro_press();
            if matches!(card.kind, BoardKind::Card | BoardKind::Text) {
                el = el.on_double_press_tx(move |s: &mut State, tx: &mut Tx| {
                    s.board_snapshot();
                    s.start_board_text(index);
                    tx.focus_when_shown("board-text-input", false);
                });
            }
        }
        BoardTool::Select if !s.board_space && !editing => {
            el = el.on_press(move |s: &mut State| {
                if s.board_text_edit.is_some() {
                    s.commit_board_text();
                }
                s.board_focus(index);
            });
        }
        BoardTool::Eraser if !card.locked => {
            el = el.on_press(move |s: &mut State| {
                s.board_snapshot();
                s.board_cards.remove(index);
                s.board_clear_selection();
                s.board_save();
            });
        }
        _ => {}
    }
    if editing {
        let text_edit = &s.board_text_edit.as_ref().expect("edited board text").1;
        let field = text_input(
            text_edit,
            TextStyle::new(card.text_size, 400.0)
                .lh(card.text_size * 1.35)
                .family(board_family(card.font)),
        )
        .key("board-text-input")
        .label(s.t().text_tool)
        .autofocus()
        .w_full()
        .h_full()
        .padding(4.0)
        .color(p.text)
        .align(text_align(card.align))
        .caret(p.accent, p.accent.alpha(0.24))
        .on_edit(|s: &mut State| &mut s.board_text_edit.as_mut().expect("edited board text").1)
        .on_focus_lost(|s: &mut State, _: &mut Tx| s.commit_board_text())
        .on_key_preview(|s: &mut State, ev: &KeyEvent, _: &mut Tx| {
            if ev.key == Key::Escape {
                s.commit_board_text();
                true
            } else {
                false
            }
        });
        el = el.child(field);
    } else {
        el = el.child(body(card, p, dark));
    }
    if card.locked {
        let badge = rune::el()
            .absolute(card.w - 20.0, 4.0)
            .child(icon(&icons::LOCK, 12.0).color(p.faint));
        el = el.child(badge);
    }
    el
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
        BoardKind::Card => {
            let body = el()
                .w_full()
                .h_full()
                .radius(if card.round { 10.0 } else { 2.0 })
                .fill(
                    fill.map(|c| c.alpha(0.16))
                        .unwrap_or(Color::BLACK.alpha(0.0)),
                )
                .border(card.stroke, stroke)
                .child(
                    col()
                        .padding(12.0)
                        .gap(6.0)
                        .child(
                            text(card.label.clone())
                                .font(type_::label())
                                .color(p.text)
                                .align(text_align(card.align)),
                        )
                        .children(
                            (!hint.is_empty())
                                .then(|| text(hint).font(type_::section()).color(p.faint).wrap()),
                        ),
                );
            border_style(body, card)
        }
        BoardKind::Rect => {
            let body = el()
                .w_full()
                .h_full()
                .radius(if card.round { 7.0 } else { 0.0 })
                .fill(
                    fill.map(|c| c.alpha(0.2))
                        .unwrap_or(Color::BLACK.alpha(0.0)),
                )
                .border(card.stroke, stroke);
            border_style(body, card)
        }
        BoardKind::Ellipse => shape(card, dark, ShapeKind::Ellipse),
        BoardKind::Diamond => shape(card, dark, ShapeKind::Diamond),
        BoardKind::Text => el().w_full().h_full().padding(4.0).child(
            text(card.label.clone())
                .font(
                    TextStyle::new(card.text_size, 400.0)
                        .lh(card.text_size * 1.35)
                        .family(board_family(card.font)),
                )
                .color(p.text)
                .align(text_align(card.align))
                .wrap(),
        ),
        BoardKind::Line | BoardKind::Arrow | BoardKind::Draw => path_body(card, dark),
    }
}

fn text_align(align: u8) -> Align {
    match align {
        1 => Align::Center,
        2 => Align::End,
        _ => Align::Start,
    }
}

fn board_family(font: u8) -> Family {
    match font {
        1 => Family::Mono,
        2 => Family::Named("serif"),
        _ => Family::Sans,
    }
}

fn border_style(body: El, card: &BoardCard) -> El {
    match card.stroke_style {
        1 => body.border_dash(8.0, 5.0),
        2 => body.border_dash(1.5, 4.0),
        _ => body,
    }
}

fn path_body(card: &BoardCard, dark: bool) -> El {
    let w = card.w;
    let h = card.h;
    let points = card.points.clone();
    let start = card.start_head.unwrap_or(0);
    let end = card.end_head.unwrap_or(match card.kind {
        BoardKind::Arrow => 1,
        _ => 0,
    });
    let width = card.stroke;
    let style = card.stroke_style;
    let color = accent(card.color.min(ACCENT_COUNT - 1), dark);
    canvas_with(move |_, _| {
        let scaled: Vec<[f32; 2]> = points.iter().map(|p| [p[0] * w, p[1] * h]).collect();
        path_shape(&scaled, start, end, color, width, style)
    })
    .w_full()
    .h_full()
}

fn path_shape(
    points: &[[f32; 2]],
    start_head: u8,
    end_head: u8,
    color: Color,
    width: f32,
    style: u8,
) -> Shape {
    let mut shape = Shape::new();
    if points.len() < 2 {
        return shape;
    }
    shape = stroke_styled(shape, points.to_vec(), false, width, color, style);
    let first = points[0];
    let second = points[1];
    let last = points[points.len() - 1];
    let before = points[points.len() - 2];
    shape = head_shape(
        shape,
        first,
        [first[0] - second[0], first[1] - second[1]],
        start_head,
        color,
        width,
    );
    shape = head_shape(
        shape,
        last,
        [last[0] - before[0], last[1] - before[1]],
        end_head,
        color,
        width,
    );
    shape
}

fn head_shape(
    mut shape: Shape,
    tip: [f32; 2],
    direction: [f32; 2],
    head: u8,
    color: Color,
    width: f32,
) -> Shape {
    if head == 0 {
        return shape;
    }
    let len = (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
    if len < 0.001 {
        return shape;
    }
    let angle = direction[1].atan2(direction[0]);
    let size = (width * 4.5).max(10.0);
    match head {
        1 => {
            for delta in [0.55f32, -0.55] {
                let a = angle + std::f32::consts::PI + delta;
                shape = shape.line(
                    tip,
                    [tip[0] + size * a.cos(), tip[1] + size * a.sin()],
                    width,
                    LineCap::Round,
                    color,
                );
            }
        }
        2 => {
            let px = -angle.sin() * size * 0.55;
            let py = angle.cos() * size * 0.55;
            shape = shape.line(
                [tip[0] + px, tip[1] + py],
                [tip[0] - px, tip[1] - py],
                width,
                LineCap::Round,
                color,
            );
        }
        _ => {
            let radius = (width * 2.2).max(4.0);
            let circle: Vec<[f32; 2]> = (0..14)
                .map(|i| {
                    let a = i as f32 / 14.0 * std::f32::consts::TAU;
                    [tip[0] + radius * a.cos(), tip[1] + radius * a.sin()]
                })
                .collect();
            shape = shape.fill(circle, color);
        }
    }
    shape
}

fn stroke_styled(
    mut shape: Shape,
    points: Vec<[f32; 2]>,
    closed: bool,
    width: f32,
    color: Color,
    style: u8,
) -> Shape {
    if style == 0 {
        return shape.stroke_with(points, closed, width, LineCap::Round, color);
    }
    let mut path = points;
    if closed && path.len() > 2 {
        path.push(path[0]);
    }
    let (dash, gap): (f32, f32) = if style == 1 { (10.0, 6.0) } else { (1.0, 6.0) };
    let mut on = true;
    let mut remaining = dash;
    for pair in path.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.001 {
            continue;
        }
        let mut walked: f32 = 0.0;
        while walked < len {
            let step = remaining.min(len - walked);
            let t0 = walked / len;
            let t1 = (walked + step) / len;
            if on {
                shape = shape.line(
                    [a[0] + dx * t0, a[1] + dy * t0],
                    [a[0] + dx * t1, a[1] + dy * t1],
                    width,
                    LineCap::Round,
                    color,
                );
            }
            walked += step;
            remaining -= step;
            if remaining <= 0.001 {
                on = !on;
                remaining = if on { dash } else { gap };
            }
        }
    }
    shape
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
    let style = card.stroke_style;
    canvas_with(move |_, _| {
        let cx = w / 2.0;
        let cy = h / 2.0;
        let points: Vec<[f32; 2]> = match kind {
            ShapeKind::Diamond => vec![[cx, 0.0], [w, cy], [cx, h], [0.0, cy]],
            ShapeKind::Ellipse => (0..64)
                .map(|i| {
                    let a = i as f32 / 64.0 * std::f32::consts::TAU;
                    [cx + cx * a.cos(), cy + cy * a.sin()]
                })
                .collect(),
        };
        let mut shape = Shape::new();
        if let Some(fill) = fill {
            shape = shape.fill(points.clone(), fill.alpha(0.2));
        }
        stroke_styled(shape, points, true, width, stroke, style)
    })
    .w_full()
    .h_full()
}

fn properties(s: &State, p: &Palette, dark: bool, card: &BoardCard, _index: usize) -> El {
    let t = s.t();
    let is_text = card.kind == BoardKind::Text;
    let is_path = matches!(card.kind, BoardKind::Line | BoardKind::Arrow);
    let mut panel = col()
        .key("board-properties")
        .w(208.0)
        .max_h(620.0)
        .gap(6.0)
        .padding(10.0)
        .radius(10.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(18.0, 40.0, Color::BLACK.alpha(0.35))
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .micro_controls();
    let count = s.board_selection_indices().len();
    if count > 1 {
        panel = panel.child(
            text(format!("{count} selected"))
                .font(type_::section())
                .color(p.accent),
        );
    }
    panel = panel
        .child(label(p, t.stroke))
        .child(swatches(p, dark, card.color, |s, i| s.set_board_stroke(i)));
    if !is_text {
        panel = panel
            .child(label(p, t.background))
            .child(fill_swatches(p, dark, card.fill, |s, fill| {
                s.set_board_fill(fill)
            }))
            .child(label(p, t.stroke_width))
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
            .child(label(p, "Stroke style"))
            .child(
                row()
                    .gap(4.0)
                    .child(chip(p, "—", card.stroke_style == 0, |s| {
                        s.set_board_stroke_style(0)
                    }))
                    .child(chip(p, "- -", card.stroke_style == 1, |s| {
                        s.set_board_stroke_style(1)
                    }))
                    .child(chip(p, "···", card.stroke_style == 2, |s| {
                        s.set_board_stroke_style(2)
                    })),
            );
    }
    if matches!(card.kind, BoardKind::Card | BoardKind::Rect) {
        panel = panel.child(label(p, "Edges")).child(
            row()
                .gap(4.0)
                .child(chip(p, "Sharp", !card.round, |s| s.set_board_round(false)))
                .child(chip(p, "Round", card.round, |s| s.set_board_round(true))),
        );
    }
    if is_path {
        let start = card.start_head.unwrap_or(0);
        let end = card.end_head.unwrap_or(match card.kind {
            BoardKind::Arrow => 1,
            _ => 0,
        });
        panel = panel
            .child(label(p, "Start"))
            .child(
                row()
                    .gap(4.0)
                    .child(chip(p, "○", start == 0, |s| s.set_board_start_head(0)))
                    .child(chip(p, "→", start == 1, |s| s.set_board_start_head(1)))
                    .child(chip(p, "|", start == 2, |s| s.set_board_start_head(2)))
                    .child(chip(p, "●", start == 3, |s| s.set_board_start_head(3))),
            )
            .child(label(p, "End"))
            .child(
                row()
                    .gap(4.0)
                    .child(chip(p, "○", end == 0, |s| s.set_board_end_head(0)))
                    .child(chip(p, "→", end == 1, |s| s.set_board_end_head(1)))
                    .child(chip(p, "|", end == 2, |s| s.set_board_end_head(2)))
                    .child(chip(p, "●", end == 3, |s| s.set_board_end_head(3))),
            );
    }
    if is_text {
        panel = panel
            .child(label(p, "Font size"))
            .child(
                row()
                    .gap(4.0)
                    .child(chip(p, "S", card.text_size < 16.0, |s| {
                        s.set_board_text_size(14.0)
                    }))
                    .child(chip(
                        p,
                        "M",
                        card.text_size >= 16.0 && card.text_size < 21.0,
                        |s| s.set_board_text_size(18.0),
                    ))
                    .child(chip(
                        p,
                        "L",
                        card.text_size >= 21.0 && card.text_size < 28.0,
                        |s| s.set_board_text_size(24.0),
                    ))
                    .child(chip(p, "XL", card.text_size >= 28.0, |s| {
                        s.set_board_text_size(32.0)
                    })),
            )
            .child(label(p, "Font"))
            .child(
                row()
                    .gap(4.0)
                    .child(chip(p, "Sans", card.font == 0, |s| s.set_board_font(0)))
                    .child(chip(p, "Mono", card.font == 1, |s| s.set_board_font(1)))
                    .child(chip(p, "Serif", card.font == 2, |s| s.set_board_font(2))),
            )
            .child(label(p, "Align"))
            .child(
                row()
                    .gap(4.0)
                    .child(chip(p, "L", card.align == 0, |s| s.set_board_text_align(0)))
                    .child(chip(p, "C", card.align == 1, |s| s.set_board_text_align(1)))
                    .child(chip(p, "R", card.align == 2, |s| s.set_board_text_align(2))),
            );
    }
    panel = panel
        .child(label(p, t.opacity))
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
                    t.duplicate,
                    p,
                    |s| s.duplicate_board_selected(),
                ))
                .child(icon_tool(
                    "board-lock",
                    if card.locked {
                        &icons::UNLOCK
                    } else {
                        &icons::LOCK
                    },
                    if card.locked { "Unlock" } else { "Lock" },
                    p,
                    |s| s.toggle_board_lock(),
                ))
                .child(icon_tool("board-back", &icons::BACK, t.send_back, p, |s| {
                    s.board_layer(false)
                }))
                .child(icon_tool(
                    "board-front",
                    &icons::FRONT,
                    t.bring_front,
                    p,
                    |s| s.board_layer(true),
                ))
                .child(icon_tool("board-delete", &icons::TRASH, t.delete, p, |s| {
                    s.delete_board_selected()
                })),
        );
    panel.child(el().h(2.0))
}

fn label(p: &Palette, text_value: &str) -> El {
    text(text_value).font(type_::section()).color(p.faint)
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
        .focusable(true)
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
                .font(type_::section())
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
    let help = match tool_shortcut(value) {
        Some(shortcut) => format!("{label} — {shortcut}"),
        None => label.to_string(),
    };
    let mut button = row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(help.clone())
        .help(help)
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .on_press_tx(move |s: &mut State, tx: &mut Tx| {
            s.set_board_tool(value);
            tx.blur();
        })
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
        .focusable(true)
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

fn icon_tool_tx(
    key: &'static str,
    glyph: &'static Icon,
    label: &str,
    p: &Palette,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .help(label)
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .hover(p.hover)
        .on_press_tx(f)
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
        .focusable(true)
        .label(label)
        .size(22.0, 22.0)
        .center()
        .radius(5.0)
        .hover(p.hover)
        .on_press(f)
        .micro_press()
        .child(text(label).font(type_::section()).color(p.muted))
}

fn zoom_icon(
    key: &'static str,
    glyph: &'static Icon,
    label: &str,
    p: &Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .help(label)
        .size(22.0, 22.0)
        .center()
        .radius(5.0)
        .hover(p.hover)
        .on_press(f)
        .micro_press()
        .child(icon(glyph, 12.0).color(p.muted))
}

fn tool_shortcut(tool: BoardTool) -> Option<&'static str> {
    match tool {
        BoardTool::Select => Some("V or 1"),
        BoardTool::Hand => Some("H"),
        BoardTool::Card => Some("N or 9"),
        BoardTool::Rect => Some("R or 2"),
        BoardTool::Ellipse => Some("O or 4"),
        BoardTool::Diamond => Some("D or 3"),
        BoardTool::Text => Some("T or 8"),
        BoardTool::Draw => Some("P or 7"),
        BoardTool::Line => Some("L or 6"),
        BoardTool::Arrow => Some("A or 5"),
        BoardTool::Eraser => Some("E or 0"),
    }
}

fn tool_lock(s: &State, p: &Palette) -> El {
    let on = s.board_tool_lock;
    let mut button = row()
        .key("board-tool-lock")
        .role("switch")
        .checked(on)
        .label("Keep selected tool active after drawing")
        .help("Keep selected tool active — Q")
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .on_press(|s: &mut State| s.toggle_board_tool_lock())
        .micro_press();
    button = if on {
        button.fill(p.accent_soft)
    } else {
        button.hover(p.hover)
    };
    button.child(icon(&icons::LOCK, 13.0).color(if on { p.accent } else { p.muted }))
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
