mod common;

use common::{ap, commit_all, git_init, run, write};

fn repo_with_base() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    git_init(tmp.path());
    commit_all(tmp.path(), "chore: base");
    tmp
}

#[test]
fn range_passes_with_valid_commits() {
    let tmp = repo_with_base();
    let repo = tmp.path();
    common::git(repo, &["branch", "base"]);
    write(&repo.join("a"), "1");
    commit_all(
        repo,
        "feat(cli): add ap\n\n- one\n- two\n\nCo-Authored-By: X <x@example.invalid>",
    );
    commit_all(repo, "fixup! feat(cli): add ap");
    let r = run(ap(repo).args(["commit-check", "base"]));
    assert_eq!(r.code, 0, "{}", r.stdout);
    assert_eq!(r.stdout.trim(), "commit-check: all 2 commit(s) pass");
}

#[test]
fn range_reports_violations() {
    let tmp = repo_with_base();
    let repo = tmp.path();
    common::git(repo, &["branch", "base"]);
    commit_all(repo, "update things\n\nplain body");
    commit_all(repo, "docs: ok");
    let r = run(ap(repo).args(["commit-check", "base"]));
    assert_eq!(r.code, 1);
    assert!(
        r.stdout
            .contains("update things\n    subject lacks a Conventional Commit prefix")
    );
    assert!(r.stdout.contains("body lines must start with \"- \""));
    assert!(
        r.stdout
            .contains("commit-check: 1 of 2 commit(s) break the rules")
    );
}

#[test]
fn message_file_mode() {
    let tmp = tempfile::tempdir().unwrap();
    let good = tmp.path().join("good");
    let bad = tmp.path().join("bad");
    write(
        &good,
        "test: cover\n\n- a\n# Please enter the commit message\n",
    );
    write(&bad, "nope\n\n- 1\n- 2\n- 3\n- 4\n- 5\n");
    assert_eq!(
        run(ap(tmp.path()).args(["commit-check", "--msg", "good"])).code,
        0
    );
    let r = run(ap(tmp.path()).args(["commit-check", "--msg", "bad"]));
    assert_eq!(r.code, 1);
    assert_eq!(r.stdout.lines().count(), 2);
    assert!(r.stdout.lines().all(|l| l.starts_with("✖ ")));
}

#[test]
fn usage_and_git_errors_exit_2() {
    let tmp = repo_with_base();
    let repo = tmp.path();
    assert_eq!(run(ap(repo).arg("commit-check")).code, 2);
    assert_eq!(
        run(ap(repo).args(["commit-check", "main", "--msg", "x"])).code,
        2
    );
    assert_eq!(
        run(ap(repo).args(["commit-check", "--msg", "missing"])).code,
        2
    );
    let r = run(ap(repo).args(["commit-check", "no-such-ref"]));
    assert_eq!(r.code, 2);
    assert!(!r.stderr.is_empty());
}

#[test]
fn base_starting_with_dash_is_rejected() {
    let tmp = repo_with_base();
    let target = tmp.path().join("leak");
    let r = run(ap(tmp.path())
        .args(["commit-check", "--"])
        .arg(format!("--output={}", target.display())));
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("must not start with '-'"));
    assert!(!target.exists());
}
