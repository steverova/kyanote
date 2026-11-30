//! Markdown formatting actions for the editor toolbar. Every action edits the active
//! `TextEdit` as one undo step and leaves the caret or selection where the writer expects it.

use rune::TextEdit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Bold,
    Italic,
    Underline,
    Strike,
    Heading1,
    Heading2,
    Heading3,
    BulletList,
    NumberedList,
    TaskList,
    Quote,
    InlineCode,
    Mermaid,
    Callout,
    Wikilink,
    Table,
    Rule,
    Undo,
    Redo,
    Clear,
}

pub fn apply(editor: &mut TextEdit, format: Format) {
    match format {
        Format::Bold => wrap(editor, "**", "**"),
        Format::Italic => wrap(editor, "*", "*"),
        Format::Underline => wrap(editor, "<u>", "</u>"),
        Format::Strike => wrap(editor, "~~", "~~"),
        Format::Heading1 => heading(editor, 1),
        Format::Heading2 => heading(editor, 2),
        Format::Heading3 => heading(editor, 3),
        Format::BulletList => toggle_prefix(editor, "- "),
        Format::NumberedList => toggle_prefix(editor, "1. "),
        Format::TaskList => toggle_prefix(editor, "- [ ] "),
        Format::Quote => toggle_prefix(editor, "> "),
        Format::InlineCode => wrap(editor, "`", "`"),
        Format::Mermaid => insert_block(editor, "```mermaid\nflowchart LR\n  A --> B\n```\n", 12),
        Format::Callout => insert_block(editor, "> [!note]\n> ", 13),
        Format::Wikilink => wikilink(editor),
        Format::Table => table(editor),
        Format::Rule => rule(editor),
        Format::Undo => editor.undo(),
        Format::Redo => editor.redo(),
        Format::Clear => clear(editor),
    }
}

/// Whether the current selection already carries `format`, so the toolbar can show it pressed.
pub fn active(editor: &TextEdit, format: Format) -> bool {
    let (a, b) = editor.range();
    let text = &editor.text;
    let selected = &text[a..b];
    let outside = |before: &str, after: &str| has_markers_outside(text, a, b, before, after);
    match format {
        Format::Bold => is_wrapped(selected, "**", "**") || outside("**", "**"),
        Format::Italic => is_wrapped(selected, "*", "*") || outside("*", "*"),
        Format::Underline => is_wrapped(selected, "<u>", "</u>") || outside("<u>", "</u>"),
        Format::Strike => is_wrapped(selected, "~~", "~~") || outside("~~", "~~"),
        Format::InlineCode => is_wrapped(selected, "`", "`") || outside("`", "`"),
        Format::Heading1 => heading_level(text, a, b) == Some(1),
        Format::Heading2 => heading_level(text, a, b) == Some(2),
        Format::Heading3 => heading_level(text, a, b) == Some(3),
        Format::BulletList => all_lines(text, a, b, |line| {
            leading(line).1.starts_with("- ")
                && !leading(line).1.starts_with("- [ ] ")
                && !leading(line).1.starts_with("- [x] ")
        }),
        Format::TaskList => all_lines(text, a, b, |line| {
            let rest = leading(line).1;
            rest.starts_with("- [ ] ") || rest.starts_with("- [x] ")
        }),
        Format::NumberedList => all_lines(text, a, b, |line| {
            let rest = leading(line).1;
            rest.split_once(". ").is_some_and(|(number, _)| {
                !number.is_empty() && number.chars().all(|c| c.is_ascii_digit())
            })
        }),
        Format::Quote => all_lines(text, a, b, |line| leading(line).1.starts_with("> ")),
        _ => false,
    }
}

fn is_wrapped(selected: &str, before: &str, after: &str) -> bool {
    selected.len() >= before.len() + after.len()
        && selected.starts_with(before)
        && selected.ends_with(after)
        && !(before == "*" && (selected.starts_with("**") || selected.ends_with("**")))
}

fn has_markers_outside(text: &str, a: usize, b: usize, before: &str, after: &str) -> bool {
    a >= before.len()
        && text[..a].ends_with(before)
        && !(before == "*" && text[..a].ends_with("**"))
        && text[b..].starts_with(after)
        && !(after == "*" && text[b..].starts_with("**"))
}

fn heading_level(text: &str, a: usize, b: usize) -> Option<usize> {
    let (start, end) = line_span(text, a, b);
    let first = text[start..end].lines().next().unwrap_or("");
    let (_, rest) = leading(first);
    let level = rest.chars().take_while(|c| *c == '#').count();
    (level > 0 && rest[level..].starts_with(' ')).then_some(level)
}

fn all_lines(text: &str, a: usize, b: usize, predicate: impl Fn(&str) -> bool) -> bool {
    let (start, end) = line_span(text, a, b);
    let mut any = false;
    for line in text[start..end].split('\n') {
        if line.trim().is_empty() {
            continue;
        }
        any = true;
        if !predicate(line) {
            return false;
        }
    }
    any
}

fn replace(
    editor: &mut TextEdit,
    range: (usize, usize),
    text: String,
    select: Option<(usize, usize)>,
    caret: Option<usize>,
) {
    editor.undo_group(|editor| {
        editor.set_selection(range.0, range.1);
        editor.insert(&text);
        if let Some((anchor, focus)) = select {
            editor.set_selection(anchor, focus);
        } else if let Some(caret) = caret {
            editor.set_caret(caret);
        }
    });
}

fn wrap(editor: &mut TextEdit, before: &str, after: &str) {
    let (a, b) = editor.range();
    let text = editor.text.clone();
    let selected = &text[a..b];

    // A selection that is already wrapped (the toolbar leaves it covering the markers) turns
    // the format off instead of nesting it again.
    let wrapped = is_wrapped(selected, before, after);
    if wrapped {
        let inner = &selected[before.len()..selected.len() - after.len()];
        replace(
            editor,
            (a, b),
            inner.to_string(),
            Some((a, a + inner.len())),
            None,
        );
        return;
    }

    // Markers just outside the selection or caret: **|text|** → text.
    let before_outside = a >= before.len()
        && text[..a].ends_with(before)
        && !(before == "*" && text[..a].ends_with("**"));
    let after_outside =
        text[b..].starts_with(after) && !(after == "*" && text[b..].starts_with("**"));
    if before_outside && after_outside {
        let start = a - before.len();
        let end = b + after.len();
        let inner = text[a..b].to_string();
        replace(
            editor,
            (start, end),
            inner.clone(),
            Some((start, start + inner.len())),
            None,
        );
        return;
    }

    if selected.is_empty() {
        let text = format!("{before}{after}");
        replace(editor, (a, b), text, None, Some(a + before.len()));
    } else {
        let text = format!("{before}{selected}{after}");
        replace(
            editor,
            (a, b),
            text.clone(),
            Some((a, a + text.len())),
            None,
        );
    }
}

fn line_span(text: &str, start: usize, end: usize) -> (usize, usize) {
    let line_start = text[..start].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = text[end..]
        .find('\n')
        .map(|i| end + i)
        .unwrap_or(text.len());
    (line_start, line_end)
}

fn map_lines(editor: &mut TextEdit, map: impl Fn(&str, usize) -> String) {
    let (a, b) = editor.range();
    let (start, end) = line_span(&editor.text, a, b);
    let block = editor.text[start..end].to_string();
    let lines: Vec<&str> = block.split('\n').collect();
    let mapped = lines
        .iter()
        .enumerate()
        .map(|(index, line)| map(line, index))
        .collect::<Vec<_>>()
        .join("\n");
    let caret = if a == b {
        Some(start + mapped.len())
    } else {
        None
    };
    let select = if a == b {
        None
    } else {
        Some((start, start + mapped.len()))
    };
    replace(editor, (start, end), mapped, select, caret);
}

fn leading(line: &str) -> (&str, &str) {
    let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
    (&line[..indent], &line[indent..])
}

fn toggle_prefix(editor: &mut TextEdit, prefix: &str) {
    let (a, b) = editor.range();
    let (start, end) = line_span(&editor.text, a, b);
    let block = &editor.text[start..end];
    let non_empty: Vec<&str> = block
        .split('\n')
        .filter(|line| !line.trim().is_empty())
        .collect();
    let all = !non_empty.is_empty()
        && non_empty
            .iter()
            .all(|line| leading(line).1.starts_with(prefix));
    map_lines(editor, |line, _| {
        let (indent, rest) = leading(line);
        if rest.trim().is_empty() {
            return line.to_string();
        }
        if all {
            rest.strip_prefix(prefix)
                .map(|rest| format!("{indent}{rest}"))
                .unwrap_or_else(|| line.to_string())
        } else {
            format!("{indent}{prefix}{rest}")
        }
    });
}

fn heading(editor: &mut TextEdit, level: usize) {
    let (a, b) = editor.range();
    let (start, end) = line_span(&editor.text, a, b);
    let block = &editor.text[start..end];
    let first = block.lines().next().unwrap_or("");
    let (_, rest) = leading(first);
    let existing = rest.chars().take_while(|c| *c == '#').count();
    let remove = existing == level && rest[existing..].starts_with(' ');
    map_lines(editor, |line, _| {
        let (indent, rest) = leading(line);
        if rest.trim().is_empty() {
            return line.to_string();
        }
        let hashes = rest.chars().take_while(|c| *c == '#').count();
        let body = if hashes > 0 && rest[hashes..].starts_with(' ') {
            &rest[hashes + 1..]
        } else {
            rest
        };
        if remove {
            format!("{indent}{body}")
        } else {
            format!("{indent}{} {body}", "#".repeat(level))
        }
    });
}

fn insert_block(editor: &mut TextEdit, block: &str, caret: usize) {
    let (a, b) = editor.range();
    replace(
        editor,
        (a, b),
        block.to_string(),
        None,
        Some(a + caret.min(block.len())),
    );
}

/// Replace the selection with a fenced code block in `language`.
pub fn insert_code_block(editor: &mut TextEdit, language: &str) {
    let (a, b) = editor.range();
    let selected = editor.text[a..b].to_string();
    let language = language.trim();
    let opening = format!("```{language}\n");
    let body = if selected.is_empty() {
        String::new()
    } else {
        selected
    };
    let text = format!("{opening}{body}\n```");
    let caret = a + opening.len() + body.len();
    replace(editor, (a, b), text, None, Some(caret));
}

/// Replace the selection with `[label](url)`. An empty label uses the URL as the visible text.
pub fn insert_link(editor: &mut TextEdit, label: &str, url: &str) {
    let (a, b) = editor.range();
    let label = label.trim();
    let url = url.trim();
    let label = if label.is_empty() { url } else { label };
    let label = label.replace(']', "\\]");
    let text = format!("[{label}]({url})");
    let caret = a + text.len();
    replace(editor, (a, b), text, None, Some(caret));
}

/// Replace the selection with a Markdown image.
pub fn insert_image(editor: &mut TextEdit, alt: &str, src: &str) {
    let (a, b) = editor.range();
    let alt = alt.trim().replace(']', "\\]");
    let text = format!("![{alt}]({})", src.trim());
    let caret = a + text.len();
    replace(editor, (a, b), text, None, Some(caret));
}

fn wikilink(editor: &mut TextEdit) {
    let (a, b) = editor.range();
    let selected = editor.text[a..b].to_string();
    if selected.is_empty() {
        replace(editor, (a, b), "[[]]".into(), None, Some(a + 2));
    } else {
        let text = format!("[[{selected}]]");
        replace(
            editor,
            (a, b),
            text.clone(),
            Some((a, a + text.len())),
            None,
        );
    }
}

fn table(editor: &mut TextEdit) {
    let (a, b) = editor.range();
    let text = editor.text.clone();
    let before = &text[..a];
    let after = &text[b..];
    let mut insert = String::new();
    if !before.is_empty() && !before.ends_with("\n\n") {
        if before.ends_with('\n') {
            insert.push('\n');
        } else {
            insert.push_str("\n\n");
        }
    }
    let start = insert.len();
    insert.push_str("|  |  |\n| --- | --- |\n|  |  |");
    // Leave the caret inside the first header cell, like Obsidian's table command.
    let caret = a + start + 2;
    if !after.is_empty() && !after.starts_with("\n\n") {
        if after.starts_with('\n') {
            insert.push('\n');
        } else {
            insert.push_str("\n\n");
        }
    }
    replace(editor, (a, b), insert, None, Some(caret));
}

fn rule(editor: &mut TextEdit) {
    let (a, b) = editor.range();
    replace(editor, (a, b), "\n---\n".into(), None, Some(a + 5));
}

fn clear(editor: &mut TextEdit) {
    let (a, b) = editor.range();
    if a == b {
        return;
    }
    let selected = editor.text[a..b].to_string();
    let mut clean = selected;
    for marker in ["**", "__", "~~", "*", "_", "`", "<u>", "</u>"] {
        clean = clean.replace(marker, "");
    }
    replace(
        editor,
        (a, b),
        clean.clone(),
        Some((a, a + clean.len())),
        None,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str, anchor: usize, focus: usize) -> TextEdit {
        let mut editor = TextEdit::new(text);
        editor.set_selection(anchor, focus);
        editor
    }

    #[test]
    fn bold_wraps_a_selection() {
        let mut editor = at("hola mundo", 0, 4);
        apply(&mut editor, Format::Bold);
        assert_eq!(editor.text, "**hola** mundo");
        editor.undo();
        assert_eq!(editor.text, "hola mundo");
    }

    fn toggled_twice(source: &str, anchor: usize, focus: usize, format: Format) -> TextEdit {
        let mut editor = at(source, anchor, focus);
        apply(&mut editor, format);
        let (a, b) = editor.range();
        let _ = (a, b);
        apply(&mut editor, format);
        editor
    }

    #[test]
    fn inline_formats_toggle_off_on_a_second_press() {
        for format in [
            Format::Bold,
            Format::Italic,
            Format::Underline,
            Format::Strike,
            Format::InlineCode,
        ] {
            let editor = toggled_twice("hola", 0, 4, format);
            assert_eq!(editor.text, "hola", "{format:?} toggles off");
        }
    }

    #[test]
    fn bold_toggles_a_selection_that_includes_its_markers() {
        let mut editor = at("**hola** mundo", 0, 8);
        apply(&mut editor, Format::Bold);
        assert_eq!(editor.text, "hola mundo");
    }

    #[test]
    fn bold_with_a_caret_toggles_the_empty_pair() {
        let mut editor = at("hola", 4, 4);
        apply(&mut editor, Format::Bold);
        assert_eq!(editor.text, "hola****");
        apply(&mut editor, Format::Bold);
        assert_eq!(editor.text, "hola");
    }

    #[test]
    fn italic_on_selected_bold_nests_instead_of_stripping_bold() {
        let mut editor = at("**hola**", 0, 8);
        apply(&mut editor, Format::Italic);
        assert_eq!(editor.text, "***hola***");
    }

    #[test]
    fn active_reflects_inline_markers_and_lists() {
        let mut bold = at("hola", 0, 4);
        apply(&mut bold, Format::Bold);
        assert!(active(&bold, Format::Bold));
        apply(&mut bold, Format::Bold);
        assert!(!active(&bold, Format::Bold));

        let inside = at("**hola**", 2, 6);
        assert!(active(&inside, Format::Bold));
        assert!(!active(&inside, Format::Italic));

        let heading = at("## Titulo", 0, 0);
        assert!(active(&heading, Format::Heading2));
        assert!(!active(&heading, Format::Heading1));

        let bullets = at("- uno\n- dos", 0, 0);
        assert!(active(&bullets, Format::BulletList));
        assert!(!active(&bullets, Format::Quote));

        let tasks = at("- [x] uno\n- [ ] dos", 0, 0);
        assert!(active(&tasks, Format::TaskList));
        assert!(!active(&tasks, Format::BulletList));

        let numbered = at("1. uno\n22. dos", 0, 0);
        assert!(active(&numbered, Format::NumberedList));

        let quote = at("> cita", 0, 0);
        assert!(active(&quote, Format::Quote));
    }

    #[test]
    fn heading_replaces_and_toggles() {
        let mut editor = at("Titulo", 0, 0);
        apply(&mut editor, Format::Heading2);
        assert_eq!(editor.text, "## Titulo");
        apply(&mut editor, Format::Heading2);
        assert_eq!(editor.text, "Titulo");
        apply(&mut editor, Format::Heading1);
        assert_eq!(editor.text, "# Titulo");
    }

    #[test]
    fn list_prefixes_every_selected_line() {
        let mut editor = at("uno\ndos", 0, 7);
        apply(&mut editor, Format::BulletList);
        assert_eq!(editor.text, "- uno\n- dos");
        apply(&mut editor, Format::BulletList);
        assert_eq!(editor.text, "uno\ndos");
    }

    #[test]
    fn insert_link_keeps_the_selection_as_the_label() {
        let mut editor = at("Kyanote rocks", 0, 7);
        insert_link(&mut editor, "Kyanote", "https://kyanote.app");
        assert_eq!(editor.text, "[Kyanote](https://kyanote.app) rocks");
        assert_eq!(editor.range(), (30, 30));
    }

    #[test]
    fn insert_link_without_a_label_uses_the_url() {
        let mut editor = at("", 0, 0);
        insert_link(&mut editor, "", "https://kyanote.app");
        assert_eq!(editor.text, "[https://kyanote.app](https://kyanote.app)");
    }

    #[test]
    fn insert_image_replaces_the_selection() {
        let mut editor = at("caption", 0, 7);
        insert_image(&mut editor, "Logo", "logo.png");
        assert_eq!(editor.text, "![Logo](logo.png)");
    }

    #[test]
    fn code_block_uses_the_requested_language() {
        let mut editor = at("let x = 1;", 0, 10);
        insert_code_block(&mut editor, "rust");
        assert_eq!(editor.text, "```rust\nlet x = 1;\n```");
    }

    #[test]
    fn table_is_a_clean_block_with_the_caret_in_the_first_cell() {
        let mut editor = at("Hola", 4, 4);
        apply(&mut editor, Format::Table);
        assert_eq!(editor.text, "Hola\n\n|  |  |\n| --- | --- |\n|  |  |");
        assert_eq!(editor.range().0, 8, "caret sits in the first header cell");
    }

    #[test]
    fn table_after_a_blank_line_does_not_add_extra_newlines() {
        let mut editor = at("Hola\n\n", 6, 6);
        apply(&mut editor, Format::Table);
        assert_eq!(editor.text, "Hola\n\n|  |  |\n| --- | --- |\n|  |  |");
    }

    #[test]
    fn wikilink_wraps_the_selection() {
        let mut editor = at("Kyanote", 0, 7);
        apply(&mut editor, Format::Wikilink);
        assert_eq!(editor.text, "[[Kyanote]]");
    }
}
