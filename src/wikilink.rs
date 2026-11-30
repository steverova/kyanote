//! Wikilinks: the `[[nota]]` syntax, link targets for the backlink index, and the rewrite
//! that lets the Markdown renderer draw them as links.

/// Every link target in `src`, normalized for matching (trimmed, lowercase, without alias,
/// heading or `.md`). Images (`![[...]]`) and fenced code blocks are ignored.
pub fn targets(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut fence = false;
    for line in src.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let bytes = line.as_bytes();
        let mut from = 0;
        while let Some(at) = line[from..].find("[[") {
            let start = from + at;
            let after = &line[start + 2..];
            let Some(end) = after.find("]]") else { break };
            let embed = start > 0 && bytes[start - 1] == b'!';
            if !embed && let Some(target) = normalize(&after[..end]) {
                out.push(target);
            }
            from = start + 2 + end + 2;
        }
    }
    out
}

/// Note, heading and block embeds (`![[Note]]`, `![[Note#Heading]]`, `![[Note#^id]]`).
pub fn embeds(src: &str) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    let mut fence = false;
    for line in src.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let mut from = 0;
        while let Some(at) = line[from..].find("![[") {
            let start = from + at;
            let after = &line[start + 3..];
            let Some(end) = after.find("]]") else { break };
            let inner = &after[..end];
            let target = inner.split('|').next().unwrap_or(inner);
            let (name, anchor) = match target.split_once('#') {
                Some((name, anchor)) => (name.trim(), Some(anchor.trim().to_string())),
                None => (target.trim(), None),
            };
            if !is_image(name) && (!name.is_empty() || anchor.is_some()) {
                out.push((name.to_string(), anchor));
            }
            from = start + 3 + end + 2;
        }
    }
    out
}

/// The section under `heading`, including the heading line, until the next heading of the same
/// or a higher level.
pub fn heading_text(text: &str, heading: &str) -> Option<String> {
    let wanted = heading.trim().trim_start_matches('#').trim().to_lowercase();
    if wanted.is_empty() {
        return None;
    }
    let lines: Vec<&str> = text.lines().collect();
    let (start, level) = lines.iter().enumerate().find_map(|(index, line)| {
        let trimmed = line.trim_start();
        let hashes = trimmed.chars().take_while(|c| *c == '#').count();
        if hashes == 0 || hashes > 6 || !trimmed[hashes..].starts_with(' ') {
            return None;
        }
        let title = trimmed[hashes..].trim();
        (title.to_lowercase() == wanted).then_some((index, hashes))
    })?;
    let mut end = lines.len();
    for (index, line) in lines.iter().enumerate().skip(start + 1) {
        let trimmed = line.trim_start();
        let hashes = trimmed.chars().take_while(|c| *c == '#').count();
        if hashes > 0 && hashes <= level && trimmed[hashes..].starts_with(' ') {
            end = index;
            break;
        }
    }
    Some(lines[start..end].join("\n").trim().to_string())
}

/// The text of the block ending in `^id`, without the id marker.
pub fn block_text(text: &str, id: &str) -> Option<String> {
    let needle = format!("^{}", id.trim_start_matches('^'));
    let at = text.find(&needle)?;
    let start = text[..at].rfind('\n').map(|line| line + 1).unwrap_or(0);
    let mut end = text[at..]
        .find('\n')
        .map(|offset| at + offset)
        .unwrap_or(text.len());
    // Include a contiguous Markdown block: paragraphs, lists and tables keep their lines.
    let line_start = |offset: usize| text[..offset].rfind('\n').map(|line| line + 1).unwrap_or(0);
    let mut begin = start;
    loop {
        let previous_end = begin.saturating_sub(1);
        if previous_end == 0 && begin == 0 {
            break;
        }
        let previous_start = line_start(previous_end);
        let previous = text[previous_start..previous_end].trim();
        if previous.is_empty() || previous.starts_with('#') {
            break;
        }
        begin = previous_start;
    }
    loop {
        if end >= text.len() {
            break;
        }
        let next_end = text[end + 1..]
            .find('\n')
            .map(|offset| end + 1 + offset)
            .unwrap_or(text.len());
        let next = text[end + 1..next_end].trim();
        if next.is_empty() || next.starts_with('#') {
            break;
        }
        end = next_end;
    }
    let body = &text[begin..end];
    Some(body.replace(&needle, "").trim_end().to_string())
}

/// `[[target|alias]]` and `[[target#heading]]` to a Markdown link the renderer understands.
/// Fenced code blocks are left alone; Obsidian callouts (`> [!note]`) become bold quotes.
pub fn to_markdown(src: &str) -> String {
    let src = callouts(src);
    let src = src.as_str();
    let mut out = String::with_capacity(src.len() + 16);
    let mut fence = false;
    for line in src.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            out.push_str(line);
            continue;
        }
        if fence {
            out.push_str(line);
            continue;
        }
        let mut rest = line;
        while let Some(at) = rest.find("[[") {
            let embed = at > 0 && rest[..at].ends_with('!');
            if embed {
                out.push_str(&rest[..at - 1]);
            } else {
                out.push_str(&rest[..at]);
            }
            let after = &rest[at + 2..];
            let Some(end) = after.find("]]") else {
                out.push_str(&rest[at..]);
                rest = "";
                break;
            };
            let inner = &after[..end];
            let (target, alias) = match inner.split_once('|') {
                Some((t, a)) => (t.trim(), a.trim()),
                None => (inner.trim(), inner.trim()),
            };
            let label = if alias.is_empty() { target } else { alias };
            let label = label.replace('[', "(").replace(']', ")");
            if embed && is_image(target) {
                out.push_str("![");
                out.push_str(&label);
                out.push_str("](");
                out.push_str(&encode(target));
                out.push(')');
            } else {
                out.push('[');
                out.push_str(&label);
                out.push_str("](kyanote://");
                out.push_str(&encode(target));
                out.push(')');
            }
            rest = &after[end + 2..];
        }
        out.push_str(rest);
    }
    out
}

/// Whether a wikilink target names a picture we can show inline.
pub fn is_image(target: &str) -> bool {
    let extension = target.rsplit('.').next().unwrap_or("").to_lowercase();
    matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "avif" | "bmp"
    )
}

/// Every local image the note shows: `![[picture.png]]` embeds and Markdown `![alt](path)`
/// images. Remote and `data:` URLs are skipped.
pub fn image_sources(src: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut fence = false;
    for line in src.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let mut from = 0;
        while let Some(at) = line[from..].find("![[") {
            let start = from + at;
            let after = &line[start + 3..];
            let Some(end) = after.find("]]") else { break };
            let inner = &after[..end];
            let target = inner.split(['|', '#']).next().unwrap_or(inner).trim();
            if is_image(target) && !out.iter().any(|s| s == target) {
                out.push(target.to_string());
            }
            from = start + 3 + end + 2;
        }
        let mut from = 0;
        while let Some(at) = line[from..].find("![") {
            let start = from + at;
            let after = &line[start + 2..];
            let Some(close) = after.find(']') else { break };
            let rest = &after[close + 1..];
            if !rest.starts_with('(') {
                from = start + 2;
                continue;
            }
            let Some(end) = rest.find(')') else { break };
            let dest = rest[1..end].trim();
            let dest = dest
                .strip_prefix('<')
                .and_then(|d| d.split('>').next())
                .unwrap_or(dest);
            let dest = dest.split_whitespace().next().unwrap_or("").trim();
            if !dest.is_empty() && !dest.starts_with("data:") && !out.iter().any(|s| s == dest) {
                out.push(dest.to_string());
            }
            from = start + 2 + close + 1 + end + 1;
        }
    }
    out
}

fn callouts(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for line in src.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix('>')
            && let Some(inner) = rest.trim_start().strip_prefix("[!")
            && let Some(end) = inner.find(']')
        {
            let label = capitalize(inner[..end].trim());
            let after = inner[end + 1..].trim();
            let indent = &line[..line.len() - trimmed.len()];
            out.push_str(indent);
            out.push_str("> **");
            out.push_str(&label);
            out.push_str("**");
            if !after.is_empty() {
                out.push(' ');
                out.push_str(after);
            }
            if line.ends_with('\n') {
                out.push('\n');
            }
            continue;
        }
        out.push_str(line);
    }
    out
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
        None => String::new(),
    }
}

/// Byte offsets of the `[` in every GFM task marker (`- [ ]`, `- [x]`, nested too), skipping
/// fenced code. The order matches the renderer's task list, so it maps a rendered checkbox back
/// to its source marker.
pub fn task_markers(src: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut fence = false;
    let mut offset = 0;
    for line in src.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            offset += line.len();
            continue;
        }
        if !fence {
            let indent = line.len() - trimmed.len();
            let bytes = trimmed.as_bytes();
            if bytes.len() >= 5
                && matches!(bytes[0], b'-' | b'*' | b'+')
                && bytes[1] == b' '
                && bytes[2] == b'['
                && matches!(bytes[3], b' ' | b'x' | b'X')
                && bytes[4] == b']'
            {
                out.push(offset + indent + 2);
            }
        }
        offset += line.len();
    }
    out
}

/// Inline `#tags` in a note, lowercased and deduplicated. Headings (`# `), URLs and fenced code
/// are ignored; inline code spans are skipped too.
pub fn tags(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut fence = false;
    for line in src.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let mut code = false;
        let mut previous = ' ';
        let mut chars = line.char_indices().peekable();
        while let Some((index, ch)) = chars.next() {
            if ch == '`' {
                code = !code;
                previous = ch;
                continue;
            }
            if code {
                previous = ch;
                continue;
            }
            if ch == '#' {
                let boundary = previous.is_whitespace()
                    || matches!(previous, '(' | '[' | '{' | ',' | ';' | ':' | '“' | '«');
                let next = chars.peek().map(|(_, next)| *next);
                if boundary && next.is_some_and(|next| next.is_alphanumeric() || next == '_') {
                    let mut end = index + ch.len_utf8();
                    while let Some((at, next)) = chars.peek().copied() {
                        if next.is_alphanumeric() || matches!(next, '_' | '-' | '/') {
                            end = at + next.len_utf8();
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    let tag = &line[index + ch.len_utf8()..end];
                    if !tag.is_empty() {
                        out.push(tag.to_lowercase());
                    }
                    previous = tag.chars().next_back().unwrap_or('#');
                    continue;
                }
            }
            previous = ch;
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Rewrite wikilinks that point at `old` after a rename or move. A bare `[[Note]]` becomes
/// `[[New note]]`; `[[folder/Note]]` becomes the new vault-relative path. Headings, aliases and
/// image embeds keep their shape, and fenced code is left alone.
pub fn rewrite_targets(
    src: &str,
    old_path: &str,
    old_stem: &str,
    new_path: &str,
    new_stem: &str,
) -> (String, bool) {
    let old_path = old_path.to_lowercase();
    let old_stem = old_stem.to_lowercase();
    let mut out = String::with_capacity(src.len());
    let mut changed = false;
    let mut fence = false;
    for line in src.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            out.push_str(line);
            continue;
        }
        if fence {
            out.push_str(line);
            continue;
        }
        let mut rest = line;
        while let Some(at) = rest.find("[[") {
            let embed = at > 0 && rest[..at].ends_with('!');
            if embed {
                out.push_str(&rest[..at - 1]);
            } else {
                out.push_str(&rest[..at]);
            }
            let after = &rest[at + 2..];
            let Some(end) = after.find("]]") else {
                out.push_str(&rest[at..]);
                rest = "";
                break;
            };
            let inner = &after[..end];
            let split = inner.find(['#', '|']).unwrap_or(inner.len());
            let (target, suffix) = inner.split_at(split);
            let normalized = normalize(target);
            let replacement = match normalized {
                Some(target) if target == old_path && new_path != old_path => Some(new_path),
                Some(target)
                    if !target.contains('/') && target == old_stem && new_stem != old_stem =>
                {
                    Some(new_stem)
                }
                _ => None,
            };
            match replacement {
                Some(replacement) => {
                    out.push_str("[[");
                    out.push_str(replacement);
                    out.push_str(suffix);
                    out.push_str("]]");
                    changed = true;
                }
                None => out.push_str(&rest[at..at + 2 + end + 2]),
            }
            rest = &after[end + 2..];
        }
        out.push_str(rest);
    }
    (out, changed)
}

/// Trim, drop the alias and heading, drop `.md` and a leading folder marker, lowercase.
pub fn normalize(raw: &str) -> Option<String> {
    let raw = raw.split('|').next().unwrap_or(raw);
    let raw = raw.split('#').next().unwrap_or(raw);
    let raw = raw.trim().trim_start_matches("./").replace('\\', "/");
    let raw = raw.strip_suffix(".md").unwrap_or(&raw).trim();
    if raw.is_empty() {
        return None;
    }
    Some(raw.to_lowercase())
}

/// Percent-encode a link target for a Markdown destination.
pub fn encode(target: &str) -> String {
    let mut out = String::new();
    for b in target.trim().bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Decode `encode`'s output.
pub fn decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
            if let Some(v) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parse a CSS-like colour value used by `<span style="color:…">`: `#rgb`, `#rrggbb` or a
/// basic name.
pub fn html_color(spec: &str) -> Option<rune::Color> {
    let at = spec.to_lowercase().find("color:")?;
    let value = &spec[at + 6..];
    let value = value.split([';', '"', '\'']).next()?.trim().to_lowercase();
    let hex = match value.as_str() {
        "red" => "#e06c75",
        "orange" => "#e5a05a",
        "yellow" => "#e5c07b",
        "green" => "#98c379",
        "cyan" | "teal" => "#56b6c2",
        "blue" => "#61afef",
        "purple" | "violet" => "#c678dd",
        "pink" => "#e06cb5",
        "gray" | "grey" => "#9aa0a6",
        "white" => "#ffffff",
        "black" => "#000000",
        other => other,
    };
    rune::color::hex(hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_targets_without_aliases_or_headings() {
        let src = "[[Idea]] and [[Otra#Sección|alias]]\n```\n[[nope]]\n```\n![[foto.png]]";
        assert_eq!(targets(src), ["idea", "otra"]);
    }

    #[test]
    fn rewrites_links_for_markdown() {
        let md = to_markdown("Ver [[Mi nota|la nota]] y [[Otra]].");
        assert_eq!(
            md,
            "Ver [la nota](kyanote://Mi%20nota) y [Otra](kyanote://Otra)."
        );
    }

    #[test]
    fn rewrites_outside_fences_only() {
        let md = to_markdown("[[a]]\n```\n[[b]]\n```\n");
        assert_eq!(md, "[a](kyanote://a)\n```\n[[b]]\n```\n");
    }

    #[test]
    fn embeds_images_and_links_notes() {
        assert_eq!(
            to_markdown("![[foto.png]] y ![[Otra nota]]"),
            "![foto.png](foto.png) y [Otra nota](kyanote://Otra%20nota)"
        );
    }

    #[test]
    fn finds_local_image_sources() {
        let src = "![[foto.png]]\n![alt](Notas/imagen%20dos.jpg \"t\")\n![web](https://x/y.png)\n```\n![[no.png]]\n```";
        assert_eq!(
            image_sources(src),
            ["foto.png", "Notas/imagen%20dos.jpg", "https://x/y.png"]
        );
    }

    #[test]
    fn task_markers_skip_fenced_code() {
        let src = "- [ ] uno\n  - [x] dos\n```\n- [ ] no\n```\n";
        let markers = task_markers(src);
        assert_eq!(markers.len(), 2);
        assert_eq!(&src[markers[0]..markers[0] + 3], "[ ]");
        assert_eq!(&src[markers[1]..markers[1] + 3], "[x]");
    }

    #[test]
    fn finds_inline_tags_and_ignores_headings_and_code() {
        let src = "# Título\n\nHola #idea y #Proyecto/Kyanote, no # esto.\n`#codigo`\n```\n#oculto\n```\n";
        assert_eq!(tags(src), ["idea", "proyecto/kyanote"]);
    }

    #[test]
    fn rewrites_bare_and_pathed_links() {
        let src = "[[Vieja]] y [[Carpeta/Vieja#Hola|alias]] y [[Otra]].\n";
        let (out, changed) = rewrite_targets(src, "Carpeta/Vieja", "Vieja", "Nueva/Idea", "Idea");
        assert!(changed);
        assert_eq!(out, "[[Idea]] y [[Nueva/Idea#Hola|alias]] y [[Otra]].\n");
    }

    #[test]
    fn moving_without_renaming_keeps_bare_links() {
        let src = "[[Vieja]] y [[Carpeta/Vieja]]\n";
        let (out, changed) = rewrite_targets(src, "Carpeta/Vieja", "Vieja", "Otra/Vieja", "Vieja");
        assert!(changed);
        assert_eq!(out, "[[Vieja]] y [[Otra/Vieja]]\n");
    }

    #[test]
    fn rename_skips_fenced_code() {
        let src = "[[Vieja]]\n```\n[[Vieja]]\n```\n";
        let (out, _) = rewrite_targets(src, "Vieja", "Vieja", "Nueva", "Nueva");
        assert_eq!(out, "[[Nueva]]\n```\n[[Vieja]]\n```\n");
    }

    #[test]
    fn callouts_become_bold_quotes() {
        assert_eq!(to_markdown("> [!note]\n> Hola\n"), "> **Note**\n> Hola\n");
        assert_eq!(to_markdown("> [!NOTA] Cuidado\n"), "> **Nota** Cuidado\n");
    }

    #[test]
    fn encode_round_trips() {
        for target in ["Mi nota", "carpeta/Nota 2", "¿Qué?", "a%b"] {
            assert_eq!(decode(&encode(target)), target);
        }
    }

    #[test]
    fn extracts_a_heading_section() {
        let text = "# Uno\n\nA\n\n## Dos\n\nB\n\n## Tres\n\nC\n";
        assert_eq!(heading_text(text, "Dos").as_deref(), Some("## Dos\n\nB"));
        assert_eq!(
            heading_text(text, "Uno").as_deref(),
            Some("# Uno\n\nA\n\n## Dos\n\nB\n\n## Tres\n\nC")
        );
        assert!(heading_text(text, "Nope").is_none());
    }

    #[test]
    fn extracts_a_block_by_id() {
        let text = "# Título\n\nPrimer párrafo\ncon dos líneas ^bloque\n\n- uno\n- dos ^lista\n";
        assert_eq!(
            block_text(text, "^bloque").as_deref(),
            Some("Primer párrafo\ncon dos líneas")
        );
        assert_eq!(block_text(text, "^lista").as_deref(), Some("- uno\n- dos"));
        assert!(block_text(text, "^nope").is_none());
    }
}
