mod common;

use std::time::Instant;

use common::{ap, path_with, run, script, write};

/// A fake `mmdc` that sleeps, fails on blocks containing FAIL, and writes an SVG otherwise.
fn fake_mmdc(bin: &std::path::Path) {
    script(
        &bin.join("mmdc"),
        "sleep 1\nif grep -q FAIL \"$2\"; then echo 'Parse error: expecting X' >&2; exit 1; fi\nprintf '<svg>ok</svg>' > \"$4\"",
    );
}

const FOUR_BLOCKS: &str =
    "```mermaid\nflowchart LR\n  A-->B\n```\n\n```mermaid\nsequenceDiagram\n  A->>B: hi\n```\n";

#[test]
fn renders_blocks_in_parallel() {
    let tmp = tempfile::tempdir().unwrap();
    let bin = tmp.path().join("bin");
    fake_mmdc(&bin);
    write(&tmp.path().join("a.md"), FOUR_BLOCKS);
    write(&tmp.path().join("b.md"), FOUR_BLOCKS);
    let start = Instant::now();
    let r = run(ap(tmp.path()).env("PATH", path_with(&bin)).args([
        "mermaid-check",
        "a.md",
        "b.md",
        "--jobs",
        "4",
    ]));
    let elapsed = start.elapsed();
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.contains("=== a.md — 2 mermaid block(s) ==="));
    assert!(r.stdout.contains("=== b.md — 2 mermaid block(s) ==="));
    assert_eq!(r.stdout.matches("RENDER ok").count(), 4);
    let ok_line = format!("  [1] RENDER ok  {:<24} 13 bytes", "flowchart LR");
    assert!(r.stdout.contains(&ok_line), "{}", r.stdout);
    assert!(r.stdout.contains("✓ all 4 block(s) rendered"));
    assert!(
        elapsed.as_secs_f64() < 3.5,
        "4 one-second renders took {elapsed:?}"
    );
}

#[test]
fn failure_shows_hints_and_exits_1() {
    let tmp = tempfile::tempdir().unwrap();
    let bin = tmp.path().join("bin");
    fake_mmdc(&bin);
    write(
        &tmp.path().join("a.md"),
        "```mermaid\nflowchart LR\n  FAIL here\n```\n",
    );
    let r =
        run(ap(tmp.path())
            .env("PATH", path_with(&bin))
            .args(["mermaid-check", "a.md", "--keep"]));
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("[1] RENDER FAIL  flowchart LR"));
    assert!(r.stdout.contains("       Parse error: expecting X"));
    assert!(r.stdout.contains("       >   FAIL here"));
    assert!(r.stdout.contains("✖ 1 of 1 block(s) failed"));
    let kept = r
        .stdout
        .lines()
        .find_map(|l| l.strip_prefix("SVG: "))
        .unwrap();
    assert!(std::path::Path::new(kept).is_dir());
    std::fs::remove_dir_all(kept).unwrap();
}

#[test]
fn no_blocks_needs_no_renderer() {
    let tmp = tempfile::tempdir().unwrap();
    write(&tmp.path().join("a.md"), "plain\n");
    let empty = tmp.path().join("empty-bin");
    std::fs::create_dir_all(&empty).unwrap();
    let r = run(ap(tmp.path())
        .env("PATH", path_with(&empty))
        .args(["mermaid-check", "a.md"]));
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("✓ all 0 block(s) rendered"));
}

#[test]
fn pr_body_via_gh() {
    let tmp = tempfile::tempdir().unwrap();
    let bin = tmp.path().join("bin");
    fake_mmdc(&bin);
    script(
        &bin.join("gh"),
        r#"[ "$1 $2 $3 $4 $5" = "pr view 7 --repo o/r" ] || exit 9
printf '{"body":"intro\\n```mermaid\\nflowchart TD\\n  A-->B\\n```\\n"}'"#,
    );
    let r = run(ap(tmp.path()).env("PATH", path_with(&bin)).args([
        "mermaid-check",
        "--pr",
        "o/r",
        "7",
    ]));
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.contains("pr.md — 1 mermaid block(s)"));

    let r = run(ap(tmp.path()).env("PATH", path_with(&bin)).args([
        "mermaid-check",
        "--pr",
        "o/r",
        "8",
    ]));
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("gh pr view failed"));
}

#[test]
fn usage_and_missing_input_exit_2() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(run(ap(tmp.path()).arg("mermaid-check")).code, 2);
    assert_eq!(
        run(ap(tmp.path()).args(["mermaid-check", "--pr", "o/r"])).code,
        2
    );
    assert_eq!(
        run(ap(tmp.path()).args(["mermaid-check", "x.md", "--jobs", "0"])).code,
        2
    );
    let r = run(ap(tmp.path()).args(["mermaid-check", "missing.md"]));
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("✖ missing: missing.md"));
}
