//! The YAML frontmatter block at the top of a note.

use std::ops::Range;

#[derive(Clone, Debug)]
pub struct Frontmatter {
    /// The whole block, including the two `---` fences.
    pub range: Range<usize>,
    /// The YAML between the fences.
    pub yaml: String,
    /// Simple `key: value` pairs for the panel.
    pub fields: Vec<(String, String)>,
}

pub fn parse(text: &str) -> Option<Frontmatter> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    let offset = text.len() - rest.len();
    let mut cursor = offset;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed == "---" {
            let end = cursor + line.len();
            let yaml = text[offset..cursor]
                .trim_end_matches(['\r', '\n'])
                .to_string();
            let fields = yaml
                .lines()
                .filter_map(|line| {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('#') {
                        return None;
                    }
                    let (key, value) = line.split_once(':')?;
                    Some((key.trim().to_string(), value.trim().to_string()))
                })
                .collect();
            return Some(Frontmatter {
                range: 0..end,
                yaml,
                fields,
            });
        }
        cursor += line.len();
    }
    None
}

pub fn block(yaml: &str) -> String {
    let yaml = yaml.trim();
    if yaml.is_empty() {
        String::new()
    } else {
        format!("---\n{yaml}\n---\n")
    }
}

/// Alias names from frontmatter (`aliases: a, b` or a YAML list).
pub fn aliases(yaml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_list = false;
    for line in yaml.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once(':') {
            let key = key.trim().to_lowercase();
            if key == "aliases" || key == "alias" {
                in_list = value.trim().is_empty();
                out.extend(split_aliases(value));
                continue;
            }
            if in_list {
                break;
            }
        }
        if in_list && let Some(value) = trimmed.strip_prefix("- ") {
            out.extend(split_aliases(value));
        }
    }
    out
}

fn split_aliases(value: &str) -> Vec<String> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|alias| {
            alias
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string()
        })
        .filter(|alias| !alias.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_block_and_its_fields() {
        let text = "---\ntags: idea, proyecto\naliases: Kyanote\ndraft: false\n---\n# Nota\n";
        let front = parse(text).expect("frontmatter");
        assert_eq!(front.range.start, 0);
        assert!(text[front.range.clone()].ends_with("---\n"));
        assert_eq!(front.fields[0], ("tags".into(), "idea, proyecto".into()));
        assert_eq!(front.fields[2], ("draft".into(), "false".into()));
        assert!(front.yaml.contains("aliases"));
    }

    #[test]
    fn no_block_without_a_closing_fence() {
        assert!(parse("---\ntags: x\n").is_none());
    }

    #[test]
    fn empty_yaml_removes_the_block() {
        assert_eq!(block("  "), "");
    }

    #[test]
    fn reads_inline_and_list_aliases() {
        assert_eq!(aliases("aliases: Uno, Dos"), ["Uno", "Dos"]);
        assert_eq!(aliases("aliases: [Uno, Dos]"), ["Uno", "Dos"]);
        assert_eq!(aliases("aliases:\n  - Uno\n  - Dos"), ["Uno", "Dos"]);
        assert!(aliases("tags: uno\naliases: Tres").contains(&"Tres".to_string()));
    }
}
