//! Small GFM table reader/writer for the table editor.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

pub fn is_table(src: &str) -> bool {
    let lines: Vec<&str> = src.lines().filter(|line| !line.trim().is_empty()).collect();
    lines.len() >= 2 && lines[0].trim_start().starts_with('|') && is_separator(lines[1])
}

pub fn parse(src: &str) -> Option<Table> {
    if !is_table(src) {
        return None;
    }
    let lines: Vec<&str> = src.lines().filter(|line| !line.trim().is_empty()).collect();
    let header = cells(lines[0]);
    let mut rows = Vec::new();
    for line in &lines[2..] {
        rows.push(cells(line));
    }
    Some(Table { header, rows })
}

pub fn render(header: &[String], rows: &[Vec<String>]) -> String {
    let columns = header.len().max(1);
    let mut out = String::new();
    out.push('|');
    for index in 0..columns {
        out.push(' ');
        out.push_str(header.get(index).map(String::as_str).unwrap_or(""));
        out.push_str(" |");
    }
    out.push('\n');
    out.push('|');
    for _ in 0..columns {
        out.push_str(" --- |");
    }
    out.push('\n');
    for row in rows {
        out.push('|');
        for index in 0..columns {
            out.push(' ');
            out.push_str(row.get(index).map(String::as_str).unwrap_or(""));
            out.push_str(" |");
        }
        out.push('\n');
    }
    out
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

fn is_separator(line: &str) -> bool {
    let cells = cells(line);
    !cells.is_empty()
        && cells.iter().all(|cell| {
            !cell.is_empty()
                && cell.chars().all(|ch| matches!(ch, '-' | ':' | ' '))
                && cell.contains('-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_renders_a_table() {
        let src = "| Nombre | Valor |\n| --- | --- |\n| Uno | 1 |\n| Dos | 2 |\n";
        let table = parse(src).expect("table");
        assert_eq!(table.header, ["Nombre", "Valor"]);
        assert_eq!(table.rows[1], ["Dos", "2"]);
        assert_eq!(render(&table.header, &table.rows), src);
    }

    #[test]
    fn rejects_a_plain_paragraph() {
        assert!(!is_table("Hola\nmundo"));
    }
}
