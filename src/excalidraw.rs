//! Minimal Excalidraw-compatible board document.
//!
//! Kyanote keeps its own card model in memory but writes the standard `.excalidraw` envelope
//! (`{ "type": "excalidraw", "version": 2, "elements": [...] }`) so files can be opened in
//! Excalidraw and imported back. Only the fields Kyanote uses are mapped.

use serde::{Deserialize, Serialize};

use crate::state::{BoardCard, BoardKind};

#[derive(Clone, Serialize, Deserialize)]
pub struct File {
    #[serde(rename = "type")]
    pub kind: String,
    pub version: u32,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub elements: Vec<Element>,
    #[serde(rename = "appState", default)]
    pub app_state: serde_json::Value,
    #[serde(default)]
    pub files: serde_json::Value,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Element {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub width: f32,
    #[serde(default)]
    pub height: f32,
    #[serde(default)]
    pub angle: f32,
    #[serde(default)]
    pub stroke_color: String,
    #[serde(default)]
    pub background_color: String,
    #[serde(default)]
    pub fill_style: String,
    #[serde(default)]
    pub stroke_width: f32,
    #[serde(default)]
    pub stroke_style: String,
    #[serde(default)]
    pub roughness: f32,
    #[serde(default)]
    pub opacity: f32,
    #[serde(default)]
    pub group_ids: Vec<String>,
    #[serde(default)]
    pub index: Option<String>,
    #[serde(default)]
    pub frame_id: Option<String>,
    #[serde(default)]
    pub bound_elements: Option<Vec<BoundElement>>,
    #[serde(default)]
    pub points: Vec<[f32; 2]>,
    #[serde(default)]
    pub pressures: Vec<f32>,
    #[serde(default)]
    pub simulate_pressure: bool,
    #[serde(default)]
    pub stroke_options: serde_json::Value,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub original_text: String,
    #[serde(default)]
    pub font_size: f32,
    #[serde(default)]
    pub font_family: u8,
    #[serde(default)]
    pub text_align: String,
    #[serde(default)]
    pub vertical_align: String,
    #[serde(default)]
    pub container_id: Option<String>,
    #[serde(default)]
    pub line_height: f32,
    #[serde(default)]
    pub auto_resize: bool,
    #[serde(default)]
    pub base_font_size: Option<f32>,
    #[serde(default)]
    pub start_binding: Option<Binding>,
    #[serde(default)]
    pub end_binding: Option<Binding>,
    #[serde(default)]
    pub start_arrowhead: Option<String>,
    #[serde(default)]
    pub end_arrowhead: Option<String>,
    #[serde(default)]
    pub polygon: bool,
    #[serde(default)]
    pub elbowed: bool,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub is_deleted: bool,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub version_nonce: u64,
    #[serde(default)]
    pub updated: u64,
    #[serde(default)]
    pub created: Option<u64>,
    #[serde(default)]
    pub roundness: Option<serde_json::Value>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundElement {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Binding {
    pub element_id: String,
    #[serde(default)]
    pub focus: f32,
    #[serde(default)]
    pub gap: f32,
}

pub fn from_cards(cards: &[BoardCard], dark: bool, background: &str) -> File {
    let mut elements: Vec<Element> = cards
        .iter()
        .flat_map(|card| match card.kind {
            BoardKind::Card => {
                let mut rect = element(card, "rectangle", dark);
                rect.roundness = card.round.then(|| serde_json::json!({ "type": 3 }));
                let mut label = element(card, "text", dark);
                label.id = format!("{}-text", card.id);
                label.x += 12.0;
                label.y += 8.0;
                label.width = (card.w - 24.0).max(1.0);
                label.height = (card.h - 16.0).max(1.0);
                label.text = card.label.clone();
                label.original_text = card.label.clone();
                label.font_size = 14.0;
                label.base_font_size = Some(14.0);
                label.font_family = 2;
                label.line_height = 1.25;
                label.vertical_align = "top".into();
                label.auto_resize = true;
                label.container_id = Some(card.id.to_string());
                rect.bound_elements = Some(vec![BoundElement {
                    id: label.id.clone(),
                    kind: "text".into(),
                }]);
                vec![rect, label]
            }
            BoardKind::Rect | BoardKind::Ellipse | BoardKind::Diamond => {
                let kind = match card.kind {
                    BoardKind::Ellipse => "ellipse",
                    BoardKind::Diamond => "diamond",
                    _ => "rectangle",
                };
                let mut el = element(card, kind, dark);
                el.roundness = card.round.then(|| serde_json::json!({ "type": 3 }));
                vec![el]
            }
            BoardKind::Text => {
                let mut el = element(card, "text", dark);
                el.text = card.label.clone();
                el.original_text = card.label.clone();
                el.font_size = card.text_size;
                el.base_font_size = Some(card.text_size);
                el.font_family = match card.font {
                    1 => 3,
                    2 => 2,
                    _ => 2,
                };
                el.text_align = match card.align {
                    1 => "center",
                    2 => "right",
                    _ => "left",
                }
                .into();
                el.vertical_align = "top".into();
                el.line_height = 1.25;
                el.auto_resize = true;
                vec![el]
            }
            BoardKind::Line | BoardKind::Arrow | BoardKind::Draw => {
                let kind = match card.kind {
                    BoardKind::Line => "line",
                    BoardKind::Arrow => "arrow",
                    _ => "freedraw",
                };
                let mut el = element(card, kind, dark);
                el.points = card
                    .points
                    .iter()
                    .map(|point| [point[0] * card.w, point[1] * card.h])
                    .collect();
                if card.kind != BoardKind::Draw {
                    el.start_binding = binding(card.start_bind);
                    el.end_binding = binding(card.end_bind);
                    el.start_arrowhead = arrowhead(card.start_head.unwrap_or(0));
                    el.end_arrowhead =
                        arrowhead(card.end_head.unwrap_or(if card.kind == BoardKind::Arrow {
                            1
                        } else {
                            0
                        }));
                } else {
                    el.simulate_pressure = true;
                    el.pressures = vec![0.5; el.points.len()];
                    el.stroke_options = serde_json::json!({
                        "variability": "variable",
                        "streamline": 0.3
                    });
                }
                vec![el]
            }
        })
        .collect();
    let mut attached: Vec<(String, BoundElement)> = Vec::new();
    for element in &elements {
        if !matches!(element.kind.as_str(), "line" | "arrow") {
            continue;
        }
        for target in [&element.start_binding, &element.end_binding]
            .into_iter()
            .flatten()
        {
            attached.push((
                target.element_id.clone(),
                BoundElement {
                    id: element.id.clone(),
                    kind: "arrow".into(),
                },
            ));
        }
    }
    for (target, bound) in attached {
        if let Some(element) = elements.iter_mut().find(|element| element.id == target) {
            element
                .bound_elements
                .get_or_insert_with(Vec::new)
                .push(bound);
        }
    }
    File {
        kind: "excalidraw".into(),
        version: 2,
        source: "https://github.com/steverova/kyanote".into(),
        elements,
        app_state: serde_json::json!({ "viewBackgroundColor": background }),
        files: serde_json::json!({}),
    }
}

pub fn to_cards(file: &File) -> Vec<BoardCard> {
    let labels: std::collections::HashMap<String, String> = file
        .elements
        .iter()
        .filter(|element| element.kind == "text")
        .filter_map(|element| {
            element
                .container_id
                .clone()
                .map(|id| (id, element.text.clone()))
        })
        .collect();
    let mut cards = Vec::new();
    let mut next_id = 1u64;
    for element in &file.elements {
        if element.kind == "text" && element.container_id.is_some() {
            continue;
        }
        let kind = match element.kind.as_str() {
            "rectangle" => BoardKind::Rect,
            "ellipse" => BoardKind::Ellipse,
            "diamond" => BoardKind::Diamond,
            "text" => BoardKind::Text,
            "line" => BoardKind::Line,
            "arrow" => BoardKind::Arrow,
            "freedraw" => BoardKind::Draw,
            _ => continue,
        };
        let id = element
            .id
            .split('-')
            .next()
            .and_then(|id| id.parse::<u64>().ok())
            .unwrap_or_else(|| {
                next_id += 1;
                next_id
            });
        let mut card = BoardCard {
            id,
            x: element.x,
            y: element.y,
            w: element.width.max(1.0),
            h: element.height.max(1.0),
            kind,
            color: color_index(&element.stroke_color),
            fill: fill_index(&element.background_color),
            stroke: if element.stroke_width > 0.0 {
                element.stroke_width
            } else {
                2.0
            },
            opacity: if element.opacity > 0.0 {
                element.opacity
            } else {
                1.0
            },
            label: element.text.clone(),
            points: element.points.clone(),
            text_size: if element.font_size > 0.0 {
                element.font_size
            } else {
                18.0
            },
            font: match element.font_family {
                1 | 3 => 1,
                _ => 0,
            },
            stroke_style: match element.stroke_style.as_str() {
                "dashed" => 1,
                "dotted" => 2,
                _ => 0,
            },
            round: element.roundness.is_some(),
            align: match element.text_align.as_str() {
                "center" => 1,
                "right" => 2,
                _ => 0,
            },
            start_head: arrowhead_value(element.start_arrowhead.as_deref()),
            end_head: arrowhead_value(element.end_arrowhead.as_deref()),
            locked: element.locked,
            start_bind: element
                .start_binding
                .as_ref()
                .and_then(|binding| parse_binding(binding, 1)),
            end_bind: element
                .end_binding
                .as_ref()
                .and_then(|binding| parse_binding(binding, 3)),
        };
        if let Some(label) = labels.get(&element.id) {
            card.label = label.clone();
            if card.kind == BoardKind::Rect {
                card.kind = BoardKind::Card;
            }
        }
        if matches!(
            card.kind,
            BoardKind::Line | BoardKind::Arrow | BoardKind::Draw
        ) {
            if card.points.is_empty() {
                card.points = vec![[0.0, 0.0], [card.w, card.h]];
            }
            let min_x = card
                .points
                .iter()
                .map(|p| p[0])
                .fold(f32::INFINITY, f32::min);
            let min_y = card
                .points
                .iter()
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            let max_x = card
                .points
                .iter()
                .map(|p| p[0])
                .fold(f32::NEG_INFINITY, f32::max);
            let max_y = card
                .points
                .iter()
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max);
            card.x += min_x;
            card.y += min_y;
            card.w = (max_x - min_x).max(1.0);
            card.h = (max_y - min_y).max(1.0);
            card.points = card
                .points
                .iter()
                .map(|p| {
                    [
                        ((p[0] - min_x) / card.w).clamp(0.0, 1.0),
                        ((p[1] - min_y) / card.h).clamp(0.0, 1.0),
                    ]
                })
                .collect();
        }
        cards.push(card);
    }
    cards
}

fn element(card: &BoardCard, kind: &str, dark: bool) -> Element {
    Element {
        id: card.id.to_string(),
        kind: kind.into(),
        x: card.x,
        y: card.y,
        width: card.w,
        height: card.h,
        stroke_color: hex(crate::theme::accent(
            card.color.min(crate::theme::ACCENT_COUNT - 1),
            dark,
        )),
        background_color: card
            .fill
            .map(|index| {
                hex(crate::theme::accent(
                    index.min(crate::theme::ACCENT_COUNT - 1),
                    dark,
                ))
            })
            .unwrap_or_else(|| "transparent".into()),
        fill_style: if card.fill.is_some() {
            "solid".into()
        } else {
            "hachure".into()
        },
        stroke_width: card.stroke,
        stroke_style: match card.stroke_style {
            1 => "dashed",
            2 => "dotted",
            _ => "solid",
        }
        .into(),
        roughness: 1.0,
        opacity: card.opacity,
        seed: card.id,
        version: 1,
        updated: 1,
        created: Some(1),
        index: Some("a0".into()),
        ..Element::default()
    }
}

fn hex(color: rune::Color) -> String {
    let value = color.hex();
    value[..7].to_string()
}

fn color_index(value: &str) -> usize {
    // Keep the first accent when importing files from elsewhere; Kyanote has no stable palette
    // mapping by arbitrary hex.
    let _ = value;
    0
}

fn fill_index(value: &str) -> Option<usize> {
    (!matches!(value, "" | "transparent" | "none")).then_some(0)
}

fn binding(value: Option<(u64, u8)>) -> Option<Binding> {
    value.map(|(id, _)| Binding {
        element_id: id.to_string(),
        focus: 0.0,
        gap: 8.0,
    })
}

fn parse_binding(binding: &Binding, side: u8) -> Option<(u64, u8)> {
    binding.element_id.parse::<u64>().ok().map(|id| (id, side))
}

fn arrowhead(value: u8) -> Option<String> {
    match value {
        1 => Some("arrow".into()),
        2 => Some("bar".into()),
        3 => Some("dot".into()),
        _ => None,
    }
}

fn arrowhead_value(value: Option<&str>) -> Option<u8> {
    match value {
        Some("arrow") | Some("triangle") => Some(1),
        Some("bar") => Some(2),
        Some("dot") | Some("circle") => Some(3),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_kyanote_cards_through_excalidraw_json() {
        let mut state = crate::state::demo_state();
        state.board_commit_path(vec![[10.0, 10.0], [80.0, 40.0]], BoardKind::Draw);
        state.board_commit_path(vec![[10.0, 10.0], [400.0, 300.0]], BoardKind::Arrow);
        let file = from_cards(&state.board_cards, true, "#111111");
        let json = serde_json::to_string_pretty(&file).unwrap();
        assert!(json.contains("\"type\": \"excalidraw\""));
        for key in [
            "isDeleted",
            "frameId",
            "boundElements",
            "originalText",
            "verticalAlign",
            "lineHeight",
        ] {
            assert!(json.contains(key), "missing {key}");
        }
        let parsed: File = serde_json::from_str(&json).unwrap();
        let cards = to_cards(&parsed);
        assert_eq!(cards.len(), state.board_cards.len());
        assert!(cards.iter().any(|card| card.kind == BoardKind::Draw));
        assert!(cards.iter().any(|card| card.kind == BoardKind::Arrow));
    }
}
