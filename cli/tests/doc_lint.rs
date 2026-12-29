mod common;

use common::{ap, run, write};

#[test]
fn directory_scan_skips_references_and_statechart() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("docs/ok.md"), "# fine\n\n- list\n");
    write(&root.join("docs/references/pinned.md"), "gpt-4 here\n");
    write(
        &root.join("docs/skills/global/statechart/SKILL.md"),
        "opus-4 here\n",
    );
    write(&root.join("docs/notes.txt"), "gpt-4 is not markdown\n");

    let r = run(ap(root).args(["doc-lint", "docs"]));
    assert_eq!(r.code, 0, "{}", r.stdout);
    assert_eq!(
        r.stdout.trim(),
        "doc-lint: 0 findings in 1 markdown file(s)"
    );

    let r = run(ap(root).args(["doc-lint", "docs/references/pinned.md"]));
    assert_eq!(r.code, 1);
    assert!(
        r.stdout
            .contains("docs/references/pinned.md:1: minor model version pin: gpt-4 here")
    );
    assert!(r.stdout.trim_end().ends_with("doc-lint: 1 finding(s)"));
}

#[test]
fn tables_only_with_flag_and_findings_are_ordered() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    for i in 0..20 {
        write(
            &root.join(format!("d/{i:02}.md")),
            "| a | b |\n| --- | --- |\n",
        );
    }
    let r = run(ap(root).args(["doc-lint", "d"]));
    assert_eq!(r.code, 0);
    let r = run(ap(root).args(["doc-lint", "--check-tables", "d"]));
    assert_eq!(r.code, 1);
    let files: Vec<&str> = r
        .stdout
        .lines()
        .filter_map(|l| l.split(':').next())
        .collect();
    let mut sorted = files.clone();
    sorted.sort_unstable();
    assert_eq!(files, sorted, "parallel scan keeps path order");
    assert!(r.stdout.contains("doc-lint: 20 finding(s)"));
}

#[test]
fn toggles_and_leak_regex() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write(
        &root.join("a.md"),
        "sonnet-4\nsee brief-ko\nAcmeCorp wiki\n",
    );
    let r = run(ap(root).args([
        "doc-lint",
        "a.md",
        "--no-check-model-pins",
        "--no-check-legacy-dups",
    ]));
    assert_eq!(r.code, 0, "{}", r.stdout);
    let r = run(ap(root).args([
        "doc-lint",
        "a.md",
        "--no-check-model-pins",
        "--no-check-legacy-dups",
        "--leak-regex",
        "acmecorp",
    ]));
    assert_eq!(r.code, 1);
    assert!(
        r.stdout
            .contains("a.md:3: forbidden leak pattern: AcmeCorp wiki")
    );
}

#[test]
fn usage_errors_exit_2() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("a.md"), "ok\n");
    assert_eq!(run(ap(root).arg("doc-lint")).code, 2);
    let r = run(ap(root).args(["doc-lint", "a.md", "missing.md"]));
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("usage error: missing path: missing.md"));
    let r = run(ap(root).args(["doc-lint", "a.md", "--leak-regex", "("]));
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("invalid --leak-regex"));
}

#[test]
fn invalid_utf8_is_a_finding() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("bad.md"), [0xff, 0xfe, b'\n']).unwrap();
    let r = run(ap(tmp.path()).args(["doc-lint", "bad.md"]));
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("bad.md:0: not valid UTF-8"));
}
