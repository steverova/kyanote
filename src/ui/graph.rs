//! A basic local/global note graph drawn with Rune's vector shapes.

use crate::ui::type_;
use rune::{
    Color, El, LineCap, Shape, TextStyle, Tx, canvas, col, el, icon, row, text, text_input,
};

use crate::icons;
use crate::motion::MicroMotion;
use crate::state::State;
use crate::theme::Palette;

const W: f32 = 760.0;
const H: f32 = 520.0;

pub fn overlay(s: &State, p: &Palette) -> El {
    let t = s.t();
    let nodes = s.graph_nodes();
    let count = nodes.len();

    let mut positions = Vec::with_capacity(count);
    let center = [W / 2.0, H / 2.0];
    let radius = (count as f32 * 22.0).clamp(90.0, 210.0);
    for index in 0..count {
        let angle = std::f32::consts::TAU * index as f32 / count.max(1) as f32
            - std::f32::consts::FRAC_PI_2;
        positions.push([
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ]);
    }

    let mut shape = Shape::new();
    for (index, note) in nodes.iter().enumerate() {
        for link in &note.links {
            if let Some(target) = s.resolve(link)
                && let Some(other) = nodes.iter().position(|node| node.path == target)
                && other != index
            {
                shape = shape.line(
                    positions[index],
                    positions[other],
                    1.0,
                    LineCap::Round,
                    p.border,
                );
            }
        }
    }

    let mut graph = el()
        .key("graph-canvas")
        .size(W, H)
        .child(canvas(shape).key("graph-edges").size(W, H));

    for (index, note) in nodes.iter().enumerate() {
        let [x, y] = positions[index];
        let path = note.path.clone();
        let current = s.current.as_deref() == Some(note.path.as_str());
        graph = graph.child(
            el().key(format!("graph-node-{index}"))
                .role("button")
                .focusable(true)
                .label(note.title.clone())
                .size(
                    if current { 14.0 } else { 10.0 },
                    if current { 14.0 } else { 10.0 },
                )
                .radius(7.0)
                .fill(if current { p.accent } else { p.muted })
                .absolute(x - 7.0, y - 7.0)
                .micro_press()
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    s.graph_open = false;
                    s.open_note(&path, tx);
                }),
        );
        graph = graph.child(
            text(note.title.clone())
                .key(format!("graph-label-{index}"))
                .font(type_::section())
                .color(if current { p.text } else { p.faint })
                .absolute(x + 9.0, y - 7.0),
        );
    }

    let panel = col()
        .key("graph")
        .gap(8.0)
        .padding(14.0)
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(26.0, 60.0, Color::BLACK.alpha(0.42))
        .micro_dialog()
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(icon(&icons::GRAPH, 16.0).color(p.accent))
                .child(
                    text(if s.graph_global {
                        t.graph_global
                    } else {
                        t.graph_local
                    })
                    .font(type_::title())
                    .color(p.text)
                    .grow(1.0),
                )
                .child(toggle("graph-local", t.graph_local, !s.graph_global, p))
                .child(toggle("graph-global", t.graph_global, s.graph_global, p))
                .child(
                    row()
                        .key("graph-close")
                        .role("button")
                        .focusable(true)
                        .label(t.cancel)
                        .size(24.0, 24.0)
                        .center()
                        .radius(5.0)
                        .hover(p.hover)
                        .on_press(|s: &mut State| s.graph_open = false)
                        .child(icon(&icons::CLOSE, 14.0).color(p.faint)),
                ),
        )
        .child(
            text_input(
                &s.graph_query,
                type_::scaled(TextStyle::new(14.0, 400.0).lh(20.0)),
            )
            .key("graph-filter")
            .single_line()
            .w_full()
            .label(t.graph_filter)
            .placeholder(t.graph_filter, p.faint)
            .color(p.text)
            .caret(p.accent, p.accent.alpha(0.24))
            .on_edit(|s: &mut State| &mut s.graph_query),
        )
        .child(if count == 0 {
            el().h(H)
                .center()
                .child(text(t.graph_empty).font(type_::body()).color(p.faint))
        } else {
            graph
        });

    el().key("graph-layer")
        .w_full()
        .h_full()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::BLACK.alpha(0.48))
        .center()
        .modal(true, |s: &mut State| s.graph_open = false)
        .child(panel)
}

fn toggle(key: &'static str, label: &str, selected: bool, p: &Palette) -> El {
    row()
        .key(key)
        .role("button")
        .focusable(true)
        .label(label)
        .h(26.0)
        .px(10.0)
        .center()
        .radius(6.0)
        .fill(if selected { p.accent_soft } else { p.bg })
        .hover(p.hover)
        .on_press(move |s: &mut State| s.graph_global = key == "graph-global")
        .child(
            text(label)
                .font(type_::section())
                .color(if selected { p.accent } else { p.muted }),
        )
}
