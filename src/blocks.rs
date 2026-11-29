//! Top-level Markdown blocks for the hybrid view: each block is rendered as preview until the
//! writer clicks it, then only that block becomes editable.

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser};

pub fn ranges(src: &str) -> Vec<Range<usize>> {
    if src.trim().is_empty() {
        return Vec::new();
    }
    let mut starts = Vec::new();
    let mut depth = 0usize;
    for (event, range) in Parser::new_ext(src, Options::all()).into_offset_iter() {
        match event {
            Event::Start(_) => {
                if depth == 0 {
                    starts.push(range.start);
                }
                depth += 1;
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Rule | Event::Html(_) | Event::InlineHtml(_) if depth == 0 => {
                starts.push(range.start);
            }
            _ => {}
        }
    }
    starts.push(0);
    starts.sort_unstable();
    starts.dedup();
    let mut out = Vec::new();
    for (index, start) in starts.iter().copied().enumerate() {
        let end = starts.get(index + 1).copied().unwrap_or(src.len());
        if end > start {
            out.push(start..end);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_block_per_top_level_construct() {
        let src = "# Título\n\nPárrafo.\n\n- uno\n- dos\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n\n```rust\nfn main() {}\n```\n";
        let blocks = ranges(src);
        assert_eq!(blocks.len(), 5);
        assert!(src[blocks[0].clone()].starts_with("# Título"));
        assert!(src[blocks[2].clone()].starts_with("- uno"));
        assert!(src[blocks[3].clone()].starts_with("| a |"));
        assert!(src[blocks[4].clone()].starts_with("```rust"));
    }

    #[test]
    fn a_whole_list_is_one_block() {
        let src = "- uno\n- dos\n  - tres\n";
        assert_eq!(ranges(src).len(), 1);
    }
}
