mod common;

use std::fs;
use std::path::Path;

use common::{ap, path_with, run, script, write};
use serde_json::Value;

/// A fake tla-ts: passes every config except names containing "Bad".
fn fake_tla(dir: &Path) -> std::path::PathBuf {
    script(
        &dir.join("fake-tla"),
        r#"cfg=""; while [ $# -gt 0 ]; do [ "$1" = "-config" ] && cfg="$2"; shift; done
case "$cfg" in
  *Bad*) echo "Error: Invariant TypeOK is violated."; echo "5 states generated, 3 distinct states found"; exit 12 ;;
  *) echo "9 states generated, 4 distinct states found"; echo "Model checking completed. No error has been found."; exit 0 ;;
esac"#,
    )
}

fn projects(root: &Path) {
    write(&root.join("projects/alpha/specs/tla/Lock.cfg"), "");
    write(&root.join("projects/alpha/specs/tla/Lock-Bad.cfg"), "");
    write(&root.join("projects/beta/specs/tla/Queue.cfg"), "");
    write(&root.join("projects/gamma/specs/lean/lakefile.lean"), "");
}

#[test]
fn no_specs_exits_2() {
    let tmp = tempfile::tempdir().unwrap();
    let r = run(ap(tmp.path()).arg("spec-verify"));
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("No formal specs found under"));
}

#[test]
fn list_needs_no_tool() {
    let tmp = tempfile::tempdir().unwrap();
    projects(tmp.path());
    let empty = tmp.path().join("empty-bin");
    fs::create_dir_all(&empty).unwrap();
    let r = run(ap(tmp.path())
        .env("PATH", path_with(&empty))
        .args(["spec-verify", "--list"]));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "alpha\t2 cfg\tprojects/alpha/specs/tla\t(no expected.json)\nbeta\t1 cfg\tprojects/beta/specs/tla\t(no expected.json)\ngamma\tlean\tprojects/gamma/specs/lean\n"
    );
    let r = run(ap(tmp.path()).args(["spec-verify", "beta", "--list"]));
    assert_eq!(r.stdout.lines().count(), 1);
}

#[test]
fn missing_tla_ts_exits_3() {
    let tmp = tempfile::tempdir().unwrap();
    projects(tmp.path());
    let empty = tmp.path().join("empty-bin");
    fs::create_dir_all(&empty).unwrap();
    let r = run(ap(tmp.path())
        .env("PATH", path_with(&empty))
        .arg("spec-verify"));
    assert_eq!(r.code, 3, "{}", r.stdout);
    assert!(r.stderr.contains("tla-ts not found"));
    let r = run(ap(tmp.path())
        .env("PATH", path_with(&empty))
        .env("TLA_TS", "/nonexistent/tla")
        .arg("spec-verify"));
    assert_eq!(r.code, 3);
    let r =
        run(ap(tmp.path())
            .env("PATH", path_with(&empty))
            .args(["spec-verify", "--engine", "jvm"]));
    assert_eq!(r.code, 3);
    assert!(r.stderr.contains("TLC not found"));
}

#[test]
fn new_then_update_then_ok() {
    let tmp = tempfile::tempdir().unwrap();
    projects(tmp.path());
    let tla = fake_tla(tmp.path());
    let spec = |args: &[&str]| {
        run(ap(tmp.path())
            .env("TLA_TS", &tla)
            .arg("spec-verify")
            .args(args))
    };

    let r = spec(&["--jobs", "2"]);
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.contains("## alpha (0/2 matched)"));
    assert!(
        r.stdout
            .contains("NEW     Lock-Bad.cfg: violation TypeOK · 3 distinct")
    );
    assert!(
        r.stdout
            .contains("tla-ts: OK 0 · CHANGED 0 · NEW 3 · ERROR 0 · MISSING 0")
    );

    let r = spec(&["--update"]);
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("— expected.json updated"));
    let expected = tmp.path().join("projects/alpha/specs/tla/expected.json");
    let doc: Value = serde_json::from_str(&fs::read_to_string(&expected).unwrap()).unwrap();
    assert_eq!(doc["engine"], "tla-ts");
    assert_eq!(doc["configs"]["Lock.cfg"]["outcome"], "pass");
    assert_eq!(doc["configs"]["Lock-Bad.cfg"]["invariant"], "TypeOK");

    let r = spec(&[]);
    assert_eq!(r.code, 0, "{}", r.stdout);
    assert!(r.stdout.contains("## alpha (2/2 matched)"));

    let r = spec(&["--json", "--only", "Lock"]);
    assert_eq!(r.code, 0);
    let v: Value = serde_json::from_str(&r.stdout).unwrap();
    assert_eq!(v["engine"], "tla-ts");
    assert_eq!(v["summary"]["OK"], 2);
    assert_eq!(v["rows"].as_array().unwrap().len(), 2);
}

#[test]
fn changed_and_missing_configs_fail() {
    let tmp = tempfile::tempdir().unwrap();
    projects(tmp.path());
    let tla = fake_tla(tmp.path());
    write(
        &tmp.path().join("projects/beta/specs/tla/expected.json"),
        r#"{"configs":{"Queue.cfg":{"outcome":"pass","invariant":null,"distinct":99},"Gone.cfg":{"outcome":"pass","invariant":null,"distinct":1}}}"#,
    );
    let r = run(ap(tmp.path())
        .env("TLA_TS", &tla)
        .args(["spec-verify", "beta"]));
    assert_eq!(r.code, 1);
    assert!(
        r.stdout
            .contains("CHANGED Queue.cfg: pass · 4 distinct  (expected pass · 99 distinct)")
    );
    assert!(r.stdout.contains("MISSING beta/Gone.cfg"));
}

#[test]
fn single_project_root_and_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("solo");
    write(&root.join("specs/tla/Solo.cfg"), "");
    let failing = script(
        &tmp.path().join("crash"),
        "echo 'java.lang.Crash: boom'; exit 1",
    );
    let r = run(ap(tmp.path())
        .env("TLA_TS", &failing)
        .args(["spec-verify", "--specs-root"])
        .arg(&root));
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("## solo (0/1 matched)"));
    assert!(
        r.stdout
            .contains("ERROR   Solo.cfg: error java.lang.Crash: boom")
    );
}

#[test]
fn usage_errors_exit_2() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(
        run(ap(tmp.path()).args(["spec-verify", "--engine", "tlc"])).code,
        2
    );
    assert_eq!(
        run(ap(tmp.path()).args(["spec-verify", "--jobs", "0"])).code,
        2
    );
    assert_eq!(run(ap(tmp.path()).args(["spec-verify", "--bogus"])).code, 2);
}
