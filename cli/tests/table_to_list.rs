mod common;

use std::fs;

use common::{ap, run, write};

const DOC: &str = "# T\n\n| cmd | meaning |\n| --- | --- |\n| `a \\| b` | pipe |\n\n```\n| x | y |\n| --- | --- |\n```\n";
const CONVERTED: &str = "# T\n\n- `a | b` — pipe\n\n```\n| x | y |\n| --- | --- |\n```\n";

#[test]
fn rewrites_in_place_and_reports_count() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("a.md");
    write(&file, DOC);
    write(&tmp.path().join("b.md"), "no tables\n");
    let r = run(ap(tmp.path()).args(["table-to-list", "a.md", "b.md"]));
    assert_eq!(r.code, 0);
    assert_eq!(
        r.stdout,
        "a.md: 1 table(s) → lists\nb.md: 0 table(s) → lists\n"
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), CONVERTED);
}

#[test]
fn dry_run_prints_and_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("a.md");
    write(&file, DOC);
    for flag in ["-n", "--dry-run"] {
        let r = run(ap(tmp.path()).args(["table-to-list", flag, "a.md"]));
        assert_eq!(r.code, 0);
        assert_eq!(r.stdout, CONVERTED);
        assert_eq!(fs::read_to_string(&file).unwrap(), DOC);
    }
}

#[test]
fn missing_file_exits_2_before_writing() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("a.md");
    write(&file, DOC);
    let r = run(ap(tmp.path()).args(["table-to-list", "a.md", "nope.md"]));
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("missing file: nope.md"));
    assert_eq!(fs::read_to_string(&file).unwrap(), DOC);
    assert_eq!(run(ap(tmp.path()).arg("table-to-list")).code, 2);
}
