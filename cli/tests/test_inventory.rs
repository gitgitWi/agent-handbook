mod common;

use common::{ap, commit_all, git_init, run, write};
use serde_json::Value;

fn fixture() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    git_init(repo);
    write(
        &repo.join("web/src/login.test.ts"),
        "it('logs in 1A-web-09/1', () => {})\nit.skip('later', () => {})\nvi.mock('x')\n",
    );
    write(
        &repo.join("api/tests/test_users.py"),
        "@pytest.mark.xfail\ndef test_create():\n    \"\"\"K-api-3 creates\"\"\"\n",
    );
    write(
        &repo.join("svc/src/test/kotlin/UserIntegrationTest.kt"),
        "@Test\n@Disabled\nfun `saves user`() {}\n",
    );
    write(
        &repo.join("cli/src/lib.rs"),
        "pub fn f() {}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn unit() {}\n    #[test]\n    #[ignore]\n    fn slow() {}\n}\n",
    );
    write(
        &repo.join("cli/tests/cli.rs"),
        "#[tokio::test]\nasync fn e2e_like() {}\n#[test]\n#[should_panic]\nfn boom() {}\n",
    );
    write(&repo.join("cli/src/main.rs"), "fn main() {}\n");
    commit_all(repo, "test: fixture");
    write(
        &repo.join("web/src/uncommitted.test.ts"),
        "it('new', () => {})\n",
    );
    tmp
}

fn json(args: &[&str]) -> Value {
    let tmp = fixture();
    let r = run(ap(tmp.path())
        .args(["test-inventory", "."])
        .args(args)
        .args(["--format", "json"]));
    assert_eq!(r.code, 0, "{}", r.stderr);
    serde_json::from_str(&r.stdout).unwrap()
}

#[test]
fn json_lists_every_language_from_the_ref() {
    let v = json(&[]);
    assert_eq!(v["ref"], "HEAD");
    let files: Vec<&str> = v["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["file"].as_str().unwrap())
        .collect();
    assert_eq!(files.len(), 5, "{files:?}");
    assert!(
        !files.contains(&"cli/src/main.rs"),
        "Rust files without tests are skipped"
    );
    assert!(
        !files.iter().any(|f| f.contains("uncommitted")),
        "reads the ref, not the worktree"
    );

    let tests = v["tests"].as_array().unwrap();
    let find = |name: &str| {
        tests
            .iter()
            .find(|t| t["name"].as_str().unwrap().starts_with(name))
            .unwrap_or_else(|| panic!("missing {name}"))
    };
    assert_eq!(find("logs in")["id"], "1A-web-09/1");
    assert_eq!(find("later")["marker"], "skip");
    assert_eq!(find("test_create")["marker"], "xfail");
    assert_eq!(find("test_create")["id"], "K-api-3");
    assert_eq!(find("saves user")["level"], "integration");
    assert_eq!(find("saves user")["marker"], "disabled");
    assert_eq!(find("unit")["level"], "unit");
    assert_eq!(find("slow")["marker"], "ignore");
    assert_eq!(find("e2e_like")["level"], "integration");
    assert_eq!(find("boom")["marker"], "should_panic");
    assert_eq!(find("boom")["line"], 5);
}

#[test]
fn filters_and_files_only() {
    let v = json(&["--ids-only"]);
    assert_eq!(v["tests"].as_array().unwrap().len(), 2);
    assert_eq!(v["files"].as_array().unwrap().len(), 2);

    let v = json(&["--path", r"\.rs$", "--files"]);
    assert_eq!(v["files"].as_array().unwrap().len(), 2);
    assert!(v["tests"].as_array().unwrap().is_empty());
}

#[test]
fn markdown_and_tsv_shapes() {
    let tmp = fixture();
    let r = run(ap(tmp.path()).args(["test-inventory", "."]));
    assert_eq!(r.code, 0);
    let first = r.stdout.lines().next().unwrap();
    assert_eq!(
        first,
        "ref `HEAD` · test files 5 · tests 8 (integration 3, unit 5) · expected-fail 1"
    );
    assert!(r.stdout.contains("| file | level | tests | lines | stand-in signals | appboot |\n| --- | --- | --- | --- | --- | --- |"));
    assert!(
        r.stdout
            .contains("| 1A-web-09/1 | unit |  | logs in 1A-web-09/1 | web/src/login.test.ts:1 |")
    );

    let r = run(ap(tmp.path()).args(["test-inventory", ".", "--format", "tsv", "--files"]));
    assert_eq!(r.code, 0);
    let lines: Vec<&str> = r.stdout.lines().collect();
    assert_eq!(
        lines[0],
        "file\tlevel\ttests\tlines\tstand-in signals\tappboot"
    );
    assert_eq!(lines.len(), 6);
}

#[test]
fn bad_ref_and_usage_exit_2() {
    let tmp = fixture();
    let r = run(ap(tmp.path()).args(["test-inventory", ".", "--ref", "nope"]));
    assert_eq!(r.code, 2);
    assert!(r.stderr.starts_with("✖ git ls-tree"));
    assert_eq!(run(ap(tmp.path()).arg("test-inventory")).code, 2);
    assert_eq!(
        run(ap(tmp.path()).args(["test-inventory", ".", "--format", "xml"])).code,
        2
    );
    assert_eq!(
        run(ap(tmp.path()).args(["test-inventory", ".", "--path", "("])).code,
        2
    );
}

#[test]
fn non_ascii_paths_are_listed() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    git_init(repo);
    write(
        &repo.join("src/한글.test.ts"),
        "it('한글 테스트', () => {})\n",
    );
    write(&repo.join("src/a.test.ts"), "it('a', () => {})\n");
    commit_all(repo, "test: unicode");
    let r = run(ap(repo).args(["test-inventory", ".", "--format", "json"]));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let v: Value = serde_json::from_str(&r.stdout).unwrap();
    let files: Vec<&str> = v["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["file"].as_str().unwrap())
        .collect();
    assert_eq!(files, vec!["src/a.test.ts", "src/한글.test.ts"]);
    assert_eq!(v["tests"][1]["name"], "한글 테스트");
}

#[test]
fn ref_starting_with_dash_is_rejected() {
    let tmp = fixture();
    let r = run(ap(tmp.path()).args(["test-inventory", ".", "--ref=--output=/tmp/x"]));
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("must not start with '-'"));
}
