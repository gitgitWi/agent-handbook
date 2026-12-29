//! `ap doc-lint`: portable formatting and hygiene rules for handbook Markdown.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use rayon::prelude::*;
use regex::{Regex, RegexBuilder};
use walkdir::WalkDir;

use crate::exit;
use crate::markdown;
use crate::util::{clip, literal_regex};

static MODEL_PIN: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"(?i)(opus|sonnet|haiku|fable|gpt|grok|gemini)-[0-9]"));
static LEGACY_DUP: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"brief-ko|plan-ko|tasks\.ko"));

const PRETTIER_IGNORE: &str = "<!-- prettier-ignore -->";

/// Paths may be files or directories; directories are scanned recursively for .md and .mdx.
/// references/ and skills/global/statechart/ are skipped when found through a directory,
/// and scanned when passed explicitly.
///
/// Exit: 0 = no findings, 1 = findings, 2 = bad usage, invalid regex, or missing path.
#[derive(Debug, clap::Args)]
#[command(verbatim_doc_comment)]
pub struct Args {
    /// Markdown files or directories to scan.
    #[arg(required = true, value_name = "PATH")]
    pub paths: Vec<PathBuf>,
    /// Flag Markdown tables with 2+ columns (a `<!-- prettier-ignore -->` in the 2 lines above exempts one).
    #[arg(long)]
    pub check_tables: bool,
    /// Check minor model version pins (default on).
    #[arg(long, overrides_with = "no_check_model_pins", hide = true)]
    pub check_model_pins: bool,
    /// Skip the minor model version pin check.
    #[arg(long)]
    pub no_check_model_pins: bool,
    /// Check legacy duplicate-language references (default on).
    #[arg(long, overrides_with = "no_check_legacy_dups", hide = true)]
    pub check_legacy_dups: bool,
    /// Skip the legacy duplicate-language reference check.
    #[arg(long)]
    pub no_check_legacy_dups: bool,
    /// Report lines matching this case-insensitive regex as forbidden leaks.
    #[arg(long, value_name = "REGEX")]
    pub leak_regex: Option<String>,
}

#[derive(Debug, Clone, Copy)]
struct Checks<'a> {
    tables: bool,
    model_pins: bool,
    legacy_dups: bool,
    leak: Option<&'a Regex>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Finding {
    path: String,
    line: usize,
    message: String,
}

pub fn run(args: &Args) -> anyhow::Result<u8> {
    let leak = match args.leak_regex.as_deref().filter(|s| !s.is_empty()) {
        None => None,
        Some(pattern) => match RegexBuilder::new(pattern).case_insensitive(true).build() {
            Ok(rx) => Some(rx),
            Err(err) => {
                eprintln!("usage error: invalid --leak-regex: {err}");
                return Ok(exit::USAGE);
            }
        },
    };
    let Some(files) = discover(&args.paths) else {
        return Ok(exit::USAGE);
    };
    let checks = Checks {
        tables: args.check_tables,
        model_pins: !args.no_check_model_pins,
        legacy_dups: !args.no_check_legacy_dups,
        leak: leak.as_ref(),
    };
    let scanned: Vec<&PathBuf> = files
        .iter()
        .filter(|(path, explicit)| *explicit || !ignored_by_default(path))
        .map(|(path, _)| path)
        .collect();
    let findings: Vec<Finding> = scanned
        .par_iter()
        .flat_map_iter(|path| scan_file(path, checks))
        .collect();
    for f in &findings {
        println!("{}:{}: {}", f.path, f.line, f.message);
    }
    if findings.is_empty() {
        println!("doc-lint: 0 findings in {} markdown file(s)", scanned.len());
        Ok(exit::OK)
    } else {
        println!("doc-lint: {} finding(s)", findings.len());
        Ok(exit::FINDINGS)
    }
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("mdx"))
}

/// Markdown files with an "explicit" flag; `None` after reporting a missing path.
fn discover(paths: &[PathBuf]) -> Option<Vec<(PathBuf, bool)>> {
    let mut files = Vec::new();
    let mut missing = false;
    for raw in paths {
        if !raw.exists() {
            eprintln!("usage error: missing path: {}", raw.display());
            missing = true;
        } else if raw.is_file() {
            if is_markdown(raw) {
                files.push((raw.clone(), true));
            }
        } else if raw.is_dir() {
            files.extend(
                WalkDir::new(raw)
                    .sort_by_file_name()
                    .into_iter()
                    .filter_map(Result::ok)
                    .map(walkdir::DirEntry::into_path)
                    .filter(|p| p.is_file() && is_markdown(p))
                    .map(|p| (p, false)),
            );
        }
    }
    (!missing).then_some(files)
}

fn ignored_by_default(path: &Path) -> bool {
    if path
        .components()
        .any(|c| c == Component::Normal("references".as_ref()))
    {
        return true;
    }
    let joined = path.to_string_lossy().replace('\\', "/");
    joined.contains("skills/global/statechart/") || joined.ends_with("skills/global/statechart")
}

fn scan_file(path: &Path, checks: Checks<'_>) -> Vec<Finding> {
    let shown = path.display().to_string();
    let text = match fs::read(path).map(String::from_utf8) {
        Ok(Ok(text)) => text,
        Ok(Err(_)) => return vec![finding(&shown, 0, "not valid UTF-8".into())],
        Err(err) => return vec![finding(&shown, 0, format!("read error: {err}"))],
    };
    scan_text(&shown, &text, checks)
}

fn finding(path: &str, line: usize, message: String) -> Finding {
    Finding {
        path: path.to_owned(),
        line,
        message,
    }
}

fn scan_text(path: &str, text: &str, checks: Checks<'_>) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    if checks.tables {
        out.extend(
            table_findings(&lines)
                .into_iter()
                .map(|n| finding(path, n, "markdown table with 2+ columns".into())),
        );
    }
    let line_rules: [(bool, Option<&Regex>, &str); 3] = [
        (
            checks.model_pins,
            Some(&*MODEL_PIN),
            "minor model version pin",
        ),
        (
            checks.legacy_dups,
            Some(&*LEGACY_DUP),
            "legacy duplicate-language reference",
        ),
        (checks.leak.is_some(), checks.leak, "forbidden leak pattern"),
    ];
    for (enabled, rx, label) in line_rules {
        let Some(rx) = rx.filter(|_| enabled) else {
            continue;
        };
        for (n, line) in lines.iter().enumerate() {
            if rx.is_match(line) {
                out.push(finding(
                    path,
                    n + 1,
                    format!("{label}: {}", clip(line.trim(), 120)),
                ));
            }
        }
    }
    out
}

/// 1-based line numbers of tables with 2+ columns outside fences and prettier-ignore.
fn table_findings(lines: &[&str]) -> Vec<usize> {
    let mut found = Vec::new();
    let mut fence = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if markdown::is_fence(line) {
            fence = !fence;
            i += 1;
            continue;
        }
        if fence || !markdown::starts_table(lines, i) {
            i += 1;
            continue;
        }
        let ignored = lines[i.saturating_sub(2)..i]
            .iter()
            .any(|l| l.contains(PRETTIER_IGNORE));
        if markdown::column_count(line) >= 2 && !ignored {
            found.push(i + 1);
        }
        while i < lines.len() && markdown::is_row(lines[i]) {
            i += 1;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Checks<'static> = Checks {
        tables: true,
        model_pins: true,
        legacy_dups: true,
        leak: None,
    };

    fn lines_of(findings: &[Finding]) -> Vec<usize> {
        findings.iter().map(|f| f.line).collect()
    }

    #[test]
    fn flags_two_column_table() {
        let text = "intro\n\n| a | b |\n| - | - |\n| 1 | 2 |\n";
        let f = scan_text("x.md", "| a | b |\n| -- | -- |\n| 1 | 2 |\n", ALL);
        assert_eq!(lines_of(&f), vec![1]);
        assert_eq!(f[0].message, "markdown table with 2+ columns");
        assert!(
            scan_text("x.md", text, ALL).is_empty(),
            "single-dash separators are not tables"
        );
    }

    #[test]
    fn single_column_table_is_allowed() {
        assert!(scan_text("x.md", "| only |\n| --- |\n| 1 |\n", ALL).is_empty());
    }

    #[test]
    fn prettier_ignore_within_two_lines_exempts_table() {
        let exempt = "<!-- prettier-ignore -->\n\n| a | b |\n| --- | --- |\n";
        assert!(scan_text("x.md", exempt, ALL).is_empty());
        let too_far = "<!-- prettier-ignore -->\n\n\n| a | b |\n| --- | --- |\n";
        assert_eq!(lines_of(&scan_text("x.md", too_far, ALL)), vec![4]);
    }

    #[test]
    fn tables_inside_fences_are_skipped() {
        let text = "```text\n| a | b |\n| --- | --- |\n```\n";
        assert!(scan_text("x.md", text, ALL).is_empty());
    }

    #[test]
    fn model_pins_and_legacy_dups() {
        let text = "use Sonnet-4 here\nsee plan-ko.md\nclaude-opus is fine\n";
        let f = scan_text("x.md", text, ALL);
        assert_eq!(lines_of(&f), vec![1, 2]);
        assert!(f[0].message.starts_with("minor model version pin: "));
        assert!(
            f[1].message
                .starts_with("legacy duplicate-language reference: ")
        );
        let off = Checks {
            model_pins: false,
            legacy_dups: false,
            ..ALL
        };
        assert!(scan_text("x.md", text, off).is_empty());
    }

    #[test]
    fn leak_regex_is_case_insensitive() {
        let rx = RegexBuilder::new("acme")
            .case_insensitive(true)
            .build()
            .unwrap();
        let checks = Checks {
            leak: Some(&rx),
            ..ALL
        };
        let f = scan_text("x.md", "ok\nInternal ACME wiki\n", checks);
        assert_eq!(lines_of(&f), vec![2]);
        assert!(
            f[0].message
                .starts_with("forbidden leak pattern: Internal ACME wiki")
        );
    }

    #[test]
    fn long_lines_are_clipped_to_120_chars() {
        let line = format!("gpt-5 {}", "x".repeat(300));
        let f = scan_text("x.md", &line, ALL);
        assert_eq!(f[0].message.len(), "minor model version pin: ".len() + 120);
    }

    #[test]
    fn default_ignores() {
        assert!(ignored_by_default(Path::new("references/a.md")));
        assert!(ignored_by_default(Path::new(
            "./skills/global/statechart/SKILL.md"
        )));
        assert!(!ignored_by_default(Path::new(
            "skills/global/planner/SKILL.md"
        )));
        assert!(!ignored_by_default(Path::new("guides/references-guide.md")));
    }
}
