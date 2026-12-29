//! `ap table-to-list`: rewrite Markdown tables with 2+ columns as nested bullet lists.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use anyhow::Context;

use crate::exit;
use crate::markdown;

/// A row becomes one bullet led by its first cell. Each other non-empty cell becomes a
/// sub-bullet `<header>: <value>`; a 2-column row becomes `- **first** — value`.
/// Tables inside fenced code blocks and single-column tables are left alone.
///
/// Exit: 0 = success, 2 = bad usage or missing file.
#[derive(Debug, clap::Args)]
#[command(verbatim_doc_comment)]
pub struct Args {
    /// Print the converted text to stdout and change nothing.
    #[arg(short = 'n', long)]
    pub dry_run: bool,
    /// Markdown files to rewrite in place.
    #[arg(required = true, value_name = "FILE")]
    pub files: Vec<PathBuf>,
}

pub fn run(args: &Args) -> anyhow::Result<u8> {
    let missing: Vec<_> = args.files.iter().filter(|p| !p.is_file()).collect();
    if !missing.is_empty() {
        for p in missing {
            eprintln!("usage error: missing file: {}", p.display());
        }
        return Ok(exit::USAGE);
    }
    let mut stdout = std::io::stdout().lock();
    for path in &args.files {
        let text =
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let (converted, count) = convert(&text);
        if args.dry_run {
            stdout.write_all(converted.as_bytes())?;
            continue;
        }
        if count > 0 {
            fs::write(path, &converted).with_context(|| format!("writing {}", path.display()))?;
        }
        writeln!(stdout, "{}: {count} table(s) → lists", path.display())?;
    }
    Ok(exit::OK)
}

/// Convert every table with 2+ columns outside fences; returns the text and the count.
pub(crate) fn convert(text: &str) -> (String, usize) {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut fence = false;
    let mut converted = 0;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if markdown::is_fence(line) {
            fence = !fence;
            out.push(line.to_owned());
            i += 1;
            continue;
        }
        let head = if !fence && markdown::starts_table(&lines, i) {
            markdown::cells(line)
        } else {
            Vec::new()
        };
        if head.len() < 2 {
            out.push(line.to_owned());
            i += 1;
            continue;
        }
        i += 2;
        converted += 1;
        while i < lines.len() && markdown::is_row(lines[i]) {
            render_row(&head, markdown::cells(lines[i]), &mut out);
            i += 1;
        }
    }
    (out.join("\n"), converted)
}

fn render_row(head: &[String], mut row: Vec<String>, out: &mut Vec<String>) {
    if row.len() < head.len() {
        row.resize(head.len(), String::new());
    }
    let first = if row[0].is_empty() {
        "(empty)"
    } else {
        row[0].as_str()
    };
    let lead = if first.starts_with("**") || first.starts_with('`') {
        format!("- {first}")
    } else {
        format!("- **{first}**")
    };
    let rest: Vec<(&str, &str)> = head[1..]
        .iter()
        .zip(&row[1..])
        .filter(|(_, v)| !v.is_empty() && v.as_str() != "—")
        .map(|(h, v)| (h.as_str(), v.as_str()))
        .collect();
    if head.len() == 2
        && let Some((_, value)) = rest.first()
    {
        out.push(format!("{lead} — {value}"));
        return;
    }
    out.push(lead);
    for (h, v) in rest {
        let h = if h.is_empty() { "·" } else { h };
        out.push(format!("  - {h}: {v}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_columns_become_dash_pairs() {
        let (out, n) = convert("| key | value |\n| --- | --- |\n| a | 1 |\n| `b` | — |\n");
        assert_eq!(n, 1);
        assert_eq!(out, "- **a** — 1\n- `b`\n");
    }

    #[test]
    fn wide_tables_become_nested_lists() {
        let text = "| name | role | note |\n|---|---|---|\n| x | lead | |\n| | dev | busy |";
        let (out, n) = convert(text);
        assert_eq!(n, 1);
        assert_eq!(
            out,
            "- **x**\n  - role: lead\n- **(empty)**\n  - role: dev\n  - note: busy"
        );
    }

    #[test]
    fn escaped_pipes_are_preserved_as_text() {
        let (out, _) = convert("| expr | meaning |\n| -- | -- |\n| `a \\| b` | either |\n");
        assert_eq!(out, "- `a | b` — either\n");
    }

    #[test]
    fn fenced_and_single_column_tables_are_untouched() {
        let text = "```\n| a | b |\n| - | - |\n| --- | --- |\n```\n| solo |\n| --- |\n| 1 |\n";
        assert_eq!(convert(text), (text.to_owned(), 0));
    }

    #[test]
    fn empty_header_cell_renders_middle_dot() {
        let (out, _) = convert("| a | | c |\n| -- | -- | -- |\n| 1 | 2 | 3 |");
        assert_eq!(out, "- **1**\n  - ·: 2\n  - c: 3");
    }
}
