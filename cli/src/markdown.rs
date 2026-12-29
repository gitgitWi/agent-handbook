//! Markdown table detection shared by `doc-lint` and `table-to-list`.

use std::sync::LazyLock;

use regex::Regex;

use crate::util::literal_regex;

static ROW: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"^\s*\|.*\|\s*$"));
static SEP: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"^\s*\|?\s*:?-{2,}:?\s*(\|\s*:?-{2,}:?\s*)*\|?\s*$"));

pub(crate) fn is_fence(line: &str) -> bool {
    line.trim_start().starts_with("```")
}

pub(crate) fn is_row(line: &str) -> bool {
    ROW.is_match(line)
}

/// A table starts at `lines[i]` when that line is a row and the next line is a separator.
pub(crate) fn starts_table<S: AsRef<str>>(lines: &[S], i: usize) -> bool {
    lines.get(i).is_some_and(|l| is_row(l.as_ref()))
        && lines.get(i + 1).is_some_and(|l| SEP.is_match(l.as_ref()))
}

fn trim_outer_pipes(line: &str) -> &str {
    let s = line.trim();
    let s = s.strip_prefix('|').unwrap_or(s);
    match s.strip_suffix('|') {
        Some(inner) if !s.ends_with("\\|") => inner,
        _ => s,
    }
}

/// Number of cells in a row, splitting on every `|` (escaped pipes included).
pub(crate) fn column_count(line: &str) -> usize {
    trim_outer_pipes(line).split('|').count()
}

/// Cells of a row with `\|` unescaped to `|` and surrounding whitespace trimmed.
pub(crate) fn cells(line: &str) -> Vec<String> {
    let s = trim_outer_pipes(line);
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cur.push('|');
                chars.next();
            }
            '|' => parts.push(std::mem::take(&mut cur).trim().to_owned()),
            _ => cur.push(c),
        }
    }
    parts.push(cur.trim().to_owned());
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_table_start() {
        let lines = ["| a | b |", "| --- | :---: |", "| 1 | 2 |"];
        assert!(starts_table(&lines, 0));
        assert!(!starts_table(&lines, 1));
        assert!(!starts_table(&lines, 2));
    }

    #[test]
    fn separator_without_outer_pipes() {
        assert!(starts_table(&["| a | b |", "--- | ---"], 0));
        assert!(!starts_table(&["| a | b |", "- | -"], 0));
    }

    #[test]
    fn cells_unescape_pipes() {
        assert_eq!(cells(r"| a \| b | c |"), vec!["a | b", "c"]);
        assert_eq!(cells(r"| a | ends \|"), vec!["a", "ends |"]);
    }

    #[test]
    fn column_count_splits_naively() {
        assert_eq!(column_count("| a | b |"), 2);
        assert_eq!(column_count("| only |"), 1);
    }

    #[test]
    fn fence_detection_ignores_indent() {
        assert!(is_fence("   ```mermaid"));
        assert!(!is_fence("text ```"));
    }
}
