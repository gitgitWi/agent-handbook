//! `ap commit-check`: Conventional Commit contract for branch commits.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::LazyLock;

use regex::Regex;

use crate::exit;
use crate::util::literal_regex;

const TYPES: &str = "feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert";
const MAX_LINES: usize = 5;

static SUBJECT: LazyLock<Regex> = LazyLock::new(|| {
    literal_regex(
        r"^(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(\([^()\s][^()]*\))?!?: \S",
    )
});
static TRAILER: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"^[A-Za-z-]+: "));
static SKIPPED: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"^((fixup|squash|amend)! |Merge )"));

/// Rules: a type prefix (feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert,
/// optional (scope) and !), then the subject plus at most four "- " body lines
/// (trailers and # comment lines excluded). Merge, fixup!, squash!, and amend! are skipped.
///
/// Exit: 0 = pass, 1 = violation, 2 = bad usage or git error.
#[derive(Debug, clap::Args)]
#[command(verbatim_doc_comment)]
pub struct Args {
    /// Inspect every non-merge commit in <BASE>..HEAD.
    #[arg(required_unless_present = "msg", conflicts_with = "msg")]
    pub base: Option<String>,
    /// Inspect one commit message file (for a commit-msg hook).
    #[arg(long, value_name = "FILE")]
    pub msg: Option<PathBuf>,
}

pub fn run(args: &Args) -> anyhow::Result<u8> {
    if let Some(file) = &args.msg {
        let Ok(message) = fs::read_to_string(file) else {
            eprintln!("usage error: cannot read message file: {}", file.display());
            return Ok(exit::USAGE);
        };
        let problems = check(&message);
        for p in &problems {
            println!("✖ {p}");
        }
        return Ok(if problems.is_empty() {
            exit::OK
        } else {
            exit::FINDINGS
        });
    }
    let Some(base) = &args.base else {
        return Ok(exit::USAGE);
    };
    if base.starts_with('-') {
        eprintln!("usage error: <base> must not start with '-': {base}");
        return Ok(exit::USAGE);
    }
    check_range(base)
}

fn check_range(base: &str) -> anyhow::Result<u8> {
    let output = match Command::new("git")
        .args([
            "log",
            "--no-merges",
            "--format=%h%x00%B%x1e",
            &format!("{base}..HEAD"),
        ])
        .output()
    {
        Ok(o) => o,
        Err(err) => {
            eprintln!("git: {err}");
            return Ok(exit::USAGE);
        }
    };
    if !output.status.success() {
        eprintln!("{}", String::from_utf8_lossy(&output.stderr).trim());
        return Ok(exit::USAGE);
    }
    let log = String::from_utf8_lossy(&output.stdout);
    let mut total = 0;
    let mut bad = 0;
    for record in log.split('\x1e') {
        let record = record.strip_prefix('\n').unwrap_or(record);
        let Some((hash, message)) = record.split_once('\0') else {
            continue;
        };
        if hash.is_empty() {
            continue;
        }
        total += 1;
        let problems = check(message);
        if !problems.is_empty() {
            bad += 1;
            let subject = message.lines().next().unwrap_or_default();
            println!("✖ {hash} {subject}\n    {}", problems.join(" · "));
        }
    }
    if bad == 0 {
        println!("commit-check: all {total} commit(s) pass");
        Ok(exit::OK)
    } else {
        println!(
            "commit-check: {bad} of {total} commit(s) break the rules — fix new commits; do not rewrite pushed commits without the user's approval"
        );
        Ok(exit::FINDINGS)
    }
}

/// Problems with one commit message; empty when it passes or is skipped.
pub(crate) fn check(message: &str) -> Vec<String> {
    let lines: Vec<&str> = message
        .split('\n')
        .filter(|l| !l.starts_with('#'))
        .collect();
    let subject = lines.first().map_or("", |s| s.trim());
    if SKIPPED.is_match(subject) {
        return Vec::new();
    }
    let mut problems = Vec::new();
    if !SUBJECT.is_match(subject) {
        problems.push(format!(
            "subject lacks a Conventional Commit prefix ({TYPES}: …)"
        ));
    }
    let body: Vec<&str> = lines
        .iter()
        .skip(1)
        .map(|l| l.trim_end())
        .filter(|l| !l.is_empty() && !TRAILER.is_match(l))
        .collect();
    if body.len() + 1 > MAX_LINES {
        problems.push(format!(
            "{} lines including the subject (max {MAX_LINES})",
            body.len() + 1
        ));
    }
    if body.iter().any(|l| !l.starts_with("- ")) {
        problems.push("body lines must start with \"- \"".to_owned());
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_messages() {
        assert!(check("feat: add ap").is_empty());
        assert!(check("fix(cli,docs)!: drop python\n\n- a\n- b\n").is_empty());
        assert!(check("docs: x\n\n- a\n- b\n- c\n- d\n\nCo-Authored-By: A <a@b.c>\n").is_empty());
    }

    #[test]
    fn rejects_bad_prefix_and_scope() {
        assert_eq!(check("update stuff").len(), 1);
        assert_eq!(check("feat(): empty scope").len(), 1);
        assert_eq!(check("feat( x): leading space").len(), 1);
        assert_eq!(check("feat:no space").len(), 1);
        assert_eq!(check("wip: nope").len(), 1);
    }

    #[test]
    fn enforces_body_shape() {
        let long = "feat: x\n\n- 1\n- 2\n- 3\n- 4\n- 5\n";
        assert_eq!(check(long), vec!["6 lines including the subject (max 5)"]);
        assert_eq!(
            check("feat: x\n\nplain body\n"),
            vec!["body lines must start with \"- \""]
        );
    }

    #[test]
    fn skips_merge_fixup_and_comments() {
        assert!(check("Merge branch 'main'").is_empty());
        assert!(check("fixup! feat: x").is_empty());
        assert!(check("squash! x\n\nanything").is_empty());
        assert!(check("amend! x").is_empty());
        assert!(check("# comment\nfeat: x\n# Please enter\n- a").is_empty());
    }
}
