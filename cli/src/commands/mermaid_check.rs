//! `ap mermaid-check`: render Mermaid blocks with the official Mermaid CLI in parallel.

use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::Duration;

use anyhow::Context;
use rayon::prelude::*;
use regex::Regex;

use crate::exit;
use crate::util::{self, TempDir, Waited, literal_regex};

static BLOCK: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"(?s)```mermaid\n(.*?)\n```"));
static LOG_HINT: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"(?i)error|unsupported|expecting|parse"));

const RENDER_TIMEOUT: Duration = Duration::from_secs(180);
const MERMAID_CLI_PACKAGE: &str = "@mermaid-js/mermaid-cli@latest";

/// Passing means the renderer exited 0 and wrote a non-empty SVG. Uses `mmdc` from PATH,
/// else `npx -y @mermaid-js/mermaid-cli@latest`. Each block has a 180 s timeout.
/// Renderers run in their own process group so a timeout stops the whole tree;
/// after Ctrl-C, stop leftover renderer processes yourself.
///
/// Exit: 0 = all rendered, 1 = render failure, 2 = bad usage, missing input, or missing tool.
#[derive(Debug, clap::Args)]
#[command(verbatim_doc_comment)]
pub struct Args {
    /// Markdown files to check.
    #[arg(
        value_name = "FILE",
        required_unless_present = "pr",
        conflicts_with = "pr"
    )]
    pub files: Vec<PathBuf>,
    /// Check the body of a GitHub pull request instead of files.
    #[arg(long, num_args = 2, value_names = ["OWNER/REPO", "N"])]
    pub pr: Option<Vec<String>>,
    /// Keep the temporary directory with the generated SVG files.
    #[arg(long)]
    pub keep: bool,
    /// Parallel render jobs.
    #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u16).range(1..))]
    pub jobs: u16,
}

#[derive(Debug)]
struct Block {
    file: usize,
    index: usize,
    source: String,
}

#[derive(Debug)]
enum Render {
    Ok { bytes: u64 },
    Failed { hints: Vec<String> },
}

pub fn run(args: &Args) -> anyhow::Result<u8> {
    let mut work = TempDir::new("ap-mermaid").context("creating temp dir")?;
    let files = match &args.pr {
        Some(pr) => match fetch_pr_body(pr, work.path()) {
            Some(path) => vec![path],
            None => return Ok(exit::USAGE),
        },
        None => args.files.clone(),
    };
    let missing: Vec<&PathBuf> = files.iter().filter(|f| !f.is_file()).collect();
    if !missing.is_empty() {
        for f in missing {
            eprintln!("✖ missing: {}", f.display());
        }
        return Ok(exit::USAGE);
    }
    let mut blocks = Vec::new();
    let mut counts = Vec::new();
    for (file, path) in files.iter().enumerate() {
        let text =
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let found = extract_blocks(&text);
        counts.push(found.len());
        blocks.extend(found.into_iter().enumerate().map(|(i, source)| Block {
            file,
            index: i + 1,
            source,
        }));
    }
    let renderer = if blocks.is_empty() {
        Vec::new()
    } else {
        match renderer() {
            Some(r) => r,
            None => {
                eprintln!(
                    "✖ neither mmdc nor npx found — install Node.js or npm i -g @mermaid-js/mermaid-cli"
                );
                return Ok(exit::USAGE);
            }
        }
    };
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(usize::from(args.jobs))
        .build()?;
    if blocks.len() > 1 && args.jobs > 1 {
        util::warm_npx(&renderer, RENDER_TIMEOUT);
    }
    let results: Vec<Render> = pool.install(|| {
        blocks
            .par_iter()
            .map(|b| render_block(&renderer, b, work.path()))
            .collect()
    });

    let mut failed = 0;
    let mut result_iter = blocks.iter().zip(&results).peekable();
    for (file, path) in files.iter().enumerate() {
        println!(
            "=== {} — {} mermaid block(s) ===",
            path.display(),
            counts[file]
        );
        while let Some((block, result)) = result_iter.next_if(|(b, _)| b.file == file) {
            let first = block.source.lines().next().unwrap_or_default();
            match result {
                Render::Ok { bytes } => {
                    println!("  [{}] RENDER ok  {first:<24} {bytes} bytes", block.index);
                }
                Render::Failed { hints } => {
                    failed += 1;
                    println!("  [{}] RENDER FAIL  {first}", block.index);
                    for h in hints {
                        println!("       {h}");
                    }
                    for l in block.source.lines().take(3) {
                        println!("       > {l}");
                    }
                    println!();
                }
            }
        }
    }
    println!();
    if failed == 0 {
        println!("✓ all {} block(s) rendered", blocks.len());
    } else {
        println!("✖ {failed} of {} block(s) failed", blocks.len());
    }
    if args.keep {
        work.keep();
        println!("SVG: {}", work.path().display());
    }
    Ok(if failed == 0 {
        exit::OK
    } else {
        exit::FINDINGS
    })
}

/// Bodies of every ```` ```mermaid ```` fence.
pub(crate) fn extract_blocks(text: &str) -> Vec<String> {
    BLOCK
        .captures_iter(text)
        .filter_map(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
        .collect()
}

fn renderer() -> Option<Vec<OsString>> {
    if let Some(mmdc) = util::which("mmdc") {
        return Some(vec![mmdc.into_os_string()]);
    }
    let npx = util::which("npx")?;
    println!(
        "· mmdc not found → using npx (slow). For frequent use: npm i -g @mermaid-js/mermaid-cli"
    );
    Some(vec![
        npx.into_os_string(),
        "-y".into(),
        MERMAID_CLI_PACKAGE.into(),
    ])
}

fn fetch_pr_body(pr: &[String], work: &Path) -> Option<PathBuf> {
    let [repo, number] = pr else {
        eprintln!("✖ usage: ap mermaid-check --pr <owner/repo> <N>");
        return None;
    };
    let body = Command::new("gh")
        .args(["pr", "view", number, "--repo", repo, "--json", "body"])
        .stderr(Stdio::inherit())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok())
        .and_then(|v| v.get("body").and_then(|b| b.as_str()).map(str::to_owned));
    let Some(body) = body else {
        eprintln!("✖ gh pr view failed — check the GitHub account (gh auth switch)");
        return None;
    };
    let path = work.join("pr.md");
    fs::write(&path, body).ok()?;
    Some(path)
}

fn render_block(renderer: &[OsString], block: &Block, work: &Path) -> Render {
    let stem = work.join(format!("f{}-blk{}", block.file + 1, block.index));
    let input = stem.with_extension("mmd");
    let output = stem.with_extension("svg");
    let log = stem.with_extension("log");
    match spawn_render(renderer, &input, &output, &log, &block.source) {
        Ok(Waited::Exited(status)) if status.success() => match fs::metadata(&output) {
            Ok(meta) if meta.len() > 0 => return Render::Ok { bytes: meta.len() },
            _ => {}
        },
        Ok(Waited::TimedOut) => {
            return Render::Failed {
                hints: vec![format!(
                    "timeout after {}s — renderer killed",
                    RENDER_TIMEOUT.as_secs()
                )],
            };
        }
        Ok(Waited::Exited(_)) => {}
        Err(err) => {
            return Render::Failed {
                hints: vec![format!("cannot run renderer: {err}")],
            };
        }
    }
    let hints = fs::read_to_string(&log)
        .unwrap_or_default()
        .lines()
        .filter(|l| LOG_HINT.is_match(l))
        .take(3)
        .map(str::to_owned)
        .collect();
    Render::Failed { hints }
}

fn spawn_render(
    renderer: &[OsString],
    input: &Path,
    output: &Path,
    log: &Path,
    source: &str,
) -> std::io::Result<Waited> {
    let Some((program, rest)) = renderer.split_first() else {
        return Err(std::io::Error::other("empty renderer command"));
    };
    fs::write(input, source)?;
    let log_file = File::create(log)?;
    let mut cmd = Command::new(program);
    cmd.args(rest)
        .arg("-i")
        .arg(input)
        .arg("-o")
        .arg(output)
        .stdin(Stdio::null())
        .stdout(log_file.try_clone()?)
        .stderr(log_file);
    let mut child = util::own_process_group(&mut cmd).spawn()?;
    util::wait_with_timeout(&mut child, RENDER_TIMEOUT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_only_mermaid_fences() {
        let text = "x\n```mermaid\nflowchart LR\n  A --> B\n```\n```text\nno\n```\n```mermaid\nsequenceDiagram\n```\n";
        assert_eq!(
            extract_blocks(text),
            vec!["flowchart LR\n  A --> B", "sequenceDiagram"]
        );
        assert!(extract_blocks("```mermaid\nunterminated").is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn failing_renderer_reports_log_hints() {
        let dir = TempDir::new("ap-mermaid-test").unwrap();
        let script = dir.path().join("fake-mmdc");
        fs::write(
            &script,
            "#!/bin/sh\necho 'Parse error on line 1' >&2\nexit 1\n",
        )
        .unwrap();
        let block = Block {
            file: 0,
            index: 1,
            source: "flowchart LR\n  A -->".into(),
        };
        let renderer = vec![OsString::from("sh"), script.into_os_string()];
        match render_block(&renderer, &block, dir.path()) {
            Render::Failed { hints } => assert_eq!(hints, vec!["Parse error on line 1"]),
            Render::Ok { .. } => panic!("expected failure"),
        }
    }

    #[cfg(unix)]
    #[test]
    fn successful_renderer_needs_non_empty_svg() {
        let dir = TempDir::new("ap-mermaid-test").unwrap();
        let ok = dir.path().join("ok");
        fs::write(&ok, "#!/bin/sh\nprintf '<svg/>' > \"$4\"\n").unwrap();
        let empty = dir.path().join("empty");
        fs::write(&empty, "#!/bin/sh\n: > \"$4\"\n").unwrap();
        let block = Block {
            file: 0,
            index: 1,
            source: "flowchart LR".into(),
        };
        let run_with = |script: &Path| {
            render_block(
                &[OsString::from("sh"), script.as_os_str().to_owned()],
                &block,
                dir.path(),
            )
        };
        assert!(matches!(run_with(&ok), Render::Ok { bytes: 6 }));
        assert!(matches!(run_with(&empty), Render::Failed { .. }));
    }
}
