//! `ap test-inventory`: every test in a repository at a git ref, read without a checkout.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::LazyLock;

use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;

use crate::exit;
use crate::util::{clip, literal_regex};

static TEST_FILE: LazyLock<Regex> = LazyLock::new(|| {
    literal_regex(
        r"(\.(test|spec|e2e)\.(ts|tsx|js|mjs)$)|(/test_[^/]*\.py$)|(^test_[^/]*\.py$)|(_test\.py$)|(src/test/.*\.(kt|java)$)",
    )
});
static RUST_TESTS_DIR: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"(^|/)tests/[^/]+\.rs$"));
static PLAN_ID: LazyLock<Regex> = LazyLock::new(|| {
    literal_regex(
        r"K-[a-z]+-\d+|W-[a-z]+-\d+(?:[/_]\d+)?|[0-3][AB]?-[a-z]+(?:-[a-z]+)?-\d+(?:[/_]\d+)?",
    )
});
static TS_TEST: LazyLock<Regex> = LazyLock::new(|| {
    literal_regex(
        r#"^\s*(it|test)((?:\.(?:fails|fail|skip|only|todo|concurrent))*)(\.each\(.*?\))?\(\s*(?:"(.*?)"|'(.*?)'|`(.*?)`)"#,
    )
});
static TS_FAIL_CALL: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"^\s*test\.fail\(\s*(true|false|[a-zA-Z_])"));
static PY_TEST: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"^\s*(async\s+)?def\s+(test_\w+)\s*\("));
static KT_ANNOTATION: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"@(Test|ParameterizedTest)\b"));
static KT_FUN: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"fun\s+`([^`]+)`|fun\s+(\w+)\s*\("));
static KT_DISPLAY: LazyLock<Regex> = LazyLock::new(|| literal_regex(r#"@DisplayName\("(.*?)"\)"#));
static KT_EXPECTED: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r#"@ExpectedToFail\("(.*?)"\)"#));
static KT_INTEGRATION: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"IntegrationTest\.(kt|java)$"));
static RS_TEST_ATTR: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"^\s*#\[(?:[A-Za-z_][\w]*::)*test(?:\(.*\))?\]"));
static RS_ATTR: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"^\s*#\["));
static RS_FN: LazyLock<Regex> = LazyLock::new(|| {
    literal_regex(
        r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+([A-Za-z_]\w*)",
    )
});
static RS_IGNORE: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"^\s*#\[ignore\b"));
static RS_SHOULD_PANIC: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"^\s*#\[should_panic\b"));
static APPBOOT: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"openPage|bootRoot|__root"));

static SIGNALS_TS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"vi\.mock\(",
        r"vi\.fn\(",
        r"vi\.spyOn\(",
        r"vi\.stubGlobal\(",
        r"page\.route\(",
        r"http\.(get|post|put|delete)\(",
    ]
    .into_iter()
    .map(literal_regex)
    .collect()
});
static SIGNALS_PY: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"mock\.patch",
        r"MagicMock",
        r"AsyncMock",
        r"monkeypatch\.setattr",
        r"Fake[A-Z]\w+\(",
    ]
    .into_iter()
    .map(literal_regex)
    .collect()
});
static SIGNALS_KT: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"mockk<",
        r"every \{",
        r"@MockBean",
        r"@MockkBean",
        r"Mockito\.",
        r"WireMock",
    ]
    .into_iter()
    .map(literal_regex)
    .collect()
});
static SIGNALS_RS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"mock!\s*\{",
        r"#\[automock\]",
        r"\bMock[A-Z]\w*::new\(",
        r"MockServer::start",
        r"\.expect_\w+\(",
    ]
    .into_iter()
    .map(literal_regex)
    .collect()
});

/// Lists every test at a git ref: file, line, level, marker, plan id, and name, plus a
/// per-file stand-in signal count. Files are read with `git show <ref>:<path>`, so it is
/// safe on a main or bare clone.
///
/// Levels are guessed from path and content: e2e = path under e2e/ or *.e2e.*;
/// integration = 'integration' in the path, *IntegrationTest.kt/java, @SpringBootTest,
/// Testcontainers, or a Rust tests/*.rs file; everything else = unit. `appboot` marks a TS
/// unit/integration file that re-imports the app (vi.resetModules + page/route boot).
///
/// Markers: fails (vitest it.fails, Playwright test.fail, JUnit @ExpectedToFail), xfail
/// (pytest), skip, todo, disabled (JUnit @Disabled), ignore (Rust #[ignore]),
/// should_panic (Rust #[should_panic]).
///
/// Exit: 0 = success, 2 = bad usage or git error.
#[derive(Debug, clap::Args)]
#[command(verbatim_doc_comment)]
pub struct Args {
    /// Repository directory.
    pub repo: PathBuf,
    /// Git ref to read, e.g. origin/feature-branch.
    #[arg(long = "ref", value_name = "REF", default_value = "HEAD")]
    pub git_ref: String,
    /// Only test files whose path matches this regex.
    #[arg(long, value_name = "REGEX")]
    pub path: Option<String>,
    /// Only tests whose name or docstring carries a plan id (1A-web-09/1, K-web-14, ...).
    #[arg(long)]
    pub ids_only: bool,
    /// Output format.
    #[arg(long, value_enum, default_value_t = Format::Md)]
    pub format: Format,
    /// Print the per-file table only.
    #[arg(long)]
    pub files: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    Md,
    Tsv,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lang {
    Ts,
    Py,
    Kt,
    Rs,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Found {
    line: usize,
    name: String,
    marker: &'static str,
    doc: String,
}

#[derive(Debug, Clone, Serialize)]
struct FileRow {
    file: String,
    level: &'static str,
    tests: usize,
    lines: usize,
    stand_in_signals: usize,
    appboot: bool,
}

#[derive(Debug, Clone, Serialize)]
struct TestRow {
    file: String,
    line: usize,
    level: &'static str,
    marker: &'static str,
    id: String,
    name: String,
}

#[derive(Debug, Serialize)]
struct Report<'a> {
    #[serde(rename = "ref")]
    git_ref: &'a str,
    files: &'a [FileRow],
    tests: &'a [TestRow],
}

struct GitError(String);

/// One test file's summary row and its test rows.
type Analysed = (FileRow, Vec<TestRow>);

pub fn run(args: &Args) -> anyhow::Result<u8> {
    let filter = match args.path.as_deref().map(Regex::new).transpose() {
        Ok(rx) => rx,
        Err(err) => {
            eprintln!("usage error: invalid --path regex: {err}");
            return Ok(exit::USAGE);
        }
    };
    if args.git_ref.starts_with('-') {
        eprintln!(
            "usage error: --ref must not start with '-': {}",
            args.git_ref
        );
        return Ok(exit::USAGE);
    }
    let listing = match git(args, &["ls-tree", "-r", "-z", "--name-only", &args.git_ref]) {
        Ok(out) => out,
        Err(GitError(msg)) => {
            eprintln!("{msg}");
            return Ok(exit::USAGE);
        }
    };
    let paths: Vec<&str> = listing
        .split('\0')
        .filter(|p| !p.is_empty())
        .filter(|p| TEST_FILE.is_match(p) || p.ends_with(".rs"))
        .filter(|p| filter.as_ref().is_none_or(|rx| rx.is_match(p)))
        .collect();

    let analysed: Result<Vec<Option<Analysed>>, GitError> = paths
        .par_iter()
        .map(|path| {
            let text = git(args, &["show", &format!("{}:{path}", args.git_ref)])?;
            Ok(analyse(path, &text, args.ids_only))
        })
        .collect();
    let analysed = match analysed {
        Ok(a) => a,
        Err(GitError(msg)) => {
            eprintln!("{msg}");
            return Ok(exit::USAGE);
        }
    };
    let mut files = Vec::new();
    let mut tests = Vec::new();
    for (file, found) in analysed.into_iter().flatten() {
        files.push(file);
        tests.extend(found);
    }
    let mut out = std::io::stdout().lock();
    render(&mut out, args, &mut files, &mut tests)?;
    Ok(exit::OK)
}

fn git(args: &Args, git_args: &[&str]) -> Result<String, GitError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(&args.repo)
        .args(git_args)
        .output()
        .map_err(|e| GitError(format!("✖ git {}: {e}", git_args.join(" "))))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(GitError(format!(
            "✖ git {}: {}",
            git_args.join(" "),
            clip(stderr.trim(), 200)
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn lang_of(path: &str) -> Lang {
    if [".ts", ".tsx", ".js", ".mjs"]
        .iter()
        .any(|e| path.ends_with(e))
    {
        Lang::Ts
    } else if path.ends_with(".py") {
        Lang::Py
    } else if path.ends_with(".rs") {
        Lang::Rs
    } else {
        Lang::Kt
    }
}

fn level_of(path: &str, text: &str, lang: Lang) -> &'static str {
    let low = path.to_lowercase();
    if low.contains("/e2e/") || low.starts_with("e2e/") || low.contains(".e2e.") {
        return "e2e";
    }
    let rust_integration =
        lang == Lang::Rs && (RUST_TESTS_DIR.is_match(path) || text.contains("testcontainers"));
    if low.contains("integration")
        || KT_INTEGRATION.is_match(path)
        || text.contains("@SpringBootTest")
        || text.contains("Testcontainers")
        || rust_integration
    {
        return "integration";
    }
    "unit"
}

/// First plan id in `text`, honouring the `(?<![\w-])` boundary the pattern cannot express.
fn plan_id(text: &str) -> Option<String> {
    let mut start = 0;
    while let Some(m) = PLAN_ID.find_at(text, start) {
        let prev = text[..m.start()].chars().next_back();
        if !prev.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            return Some(m.as_str().replace('_', "/"));
        }
        start = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

fn analyse(path: &str, text: &str, ids_only: bool) -> Option<Analysed> {
    let lang = lang_of(path);
    let lines: Vec<&str> = text.lines().collect();
    if lang == Lang::Rs
        && !RUST_TESTS_DIR.is_match(path)
        && !lines.iter().any(|l| RS_TEST_ATTR.is_match(l))
    {
        return None;
    }
    let found = match lang {
        Lang::Ts => ts_tests(&lines),
        Lang::Py => py_tests(&lines),
        Lang::Kt => kt_tests(&lines),
        Lang::Rs => rs_tests(&lines),
    };
    let level = level_of(path, text, lang);
    let signals = match lang {
        Lang::Ts => &*SIGNALS_TS,
        Lang::Py => &*SIGNALS_PY,
        Lang::Kt => &*SIGNALS_KT,
        Lang::Rs => &*SIGNALS_RS,
    };
    let stand_in_signals = signals.iter().map(|rx| rx.find_iter(text).count()).sum();
    let appboot = lang == Lang::Ts
        && level != "e2e"
        && text.contains("vi.resetModules")
        && APPBOOT.is_match(text);
    let tests: Vec<TestRow> = found
        .into_iter()
        .filter_map(|t| {
            let id = plan_id(&t.name).or_else(|| plan_id(&t.doc));
            if ids_only && id.is_none() {
                return None;
            }
            let name = if t.doc.is_empty() {
                t.name
            } else {
                format!("{} — {}", t.name, clip(&t.doc, 120))
            };
            Some(TestRow {
                file: path.to_owned(),
                line: t.line,
                level,
                marker: t.marker,
                id: id.unwrap_or_default(),
                name,
            })
        })
        .collect();
    if ids_only && tests.is_empty() {
        return None;
    }
    let file = FileRow {
        file: path.to_owned(),
        level,
        tests: tests.len(),
        lines: lines.len(),
        stand_in_signals,
        appboot,
    };
    Some((file, tests))
}

fn ts_tests(lines: &[&str]) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if let Some(c) = TS_TEST.captures(line) {
            let mods = c.get(2).map_or("", |m| m.as_str());
            let marker = if mods.contains(".fails") || mods.contains(".fail") {
                "fails"
            } else if mods.contains(".skip") {
                "skip"
            } else if mods.contains(".todo") {
                "todo"
            } else {
                ""
            };
            let name = (4..=6).find_map(|g| c.get(g)).map_or("", |m| m.as_str());
            out.push(Found {
                line: i + 1,
                name: name.to_owned(),
                marker,
                doc: String::new(),
            });
        } else if TS_FAIL_CALL.is_match(line)
            && let Some(last) = out.last_mut()
            && last.marker.is_empty()
        {
            last.marker = "fails";
        }
    }
    out
}

fn py_tests(lines: &[&str]) -> Vec<Found> {
    let mut out = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        let Some(c) = PY_TEST.captures(line) else {
            continue;
        };
        let deco = lines[idx.saturating_sub(5)..idx].join(" ");
        let marker = if deco.contains("mark.xfail") {
            "xfail"
        } else if deco.contains("mark.skip") {
            "skip"
        } else {
            ""
        };
        let mut doc = String::new();
        for next in lines.iter().skip(idx + 1).take(4) {
            let s = next.trim();
            if s.starts_with("\"\"\"") || s.starts_with("'''") {
                doc = s
                    .trim_matches(|c| c == '"' || c == '\'' || c == ' ')
                    .to_owned();
                break;
            }
            let continues = s.ends_with('(') || s.ends_with(',') || s.ends_with(')');
            if !s.is_empty() && !continues && !s.starts_with('#') && !s.starts_with(')') {
                break;
            }
        }
        out.push(Found {
            line: idx + 1,
            name: c.get(2).map_or("", |m| m.as_str()).to_owned(),
            marker,
            doc,
        });
    }
    out
}

fn kt_tests(lines: &[&str]) -> Vec<Found> {
    let mut out = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        if !KT_ANNOTATION.is_match(line) {
            continue;
        }
        let window = &lines[idx.saturating_sub(3)..(idx + 7).min(lines.len())];
        let marker = if window.iter().any(|w| w.contains("@ExpectedToFail")) {
            "fails"
        } else if window.iter().any(|w| w.contains("@Disabled")) {
            "disabled"
        } else {
            ""
        };
        let mut doc = String::new();
        let mut why = String::new();
        for w in window {
            if let Some(c) = KT_DISPLAY.captures(w) {
                doc = c[1].to_owned();
            }
            if let Some(c) = KT_EXPECTED.captures(w) {
                why = c[1].to_owned();
            }
        }
        if !why.is_empty() && plan_id(&doc).is_none() {
            doc = if doc.is_empty() {
                why
            } else {
                format!("{doc} · {why}")
            };
        }
        let fun = lines
            .iter()
            .enumerate()
            .skip(idx)
            .take(7)
            .find_map(|(j, l)| KT_FUN.captures(l).map(|c| (j, c)));
        if let Some((j, c)) = fun {
            let name = c.get(1).or_else(|| c.get(2)).map_or("", |m| m.as_str());
            out.push(Found {
                line: j + 1,
                name: name.to_owned(),
                marker,
                doc,
            });
        }
    }
    out
}

/// Rust: `#[test]`, `#[tokio::test]`, and other `#[<path>::test]` attributes; the marker
/// comes from `#[ignore]` or `#[should_panic]` in the same attribute block; `///` doc
/// comments above the block become the doc text.
fn rs_tests(lines: &[&str]) -> Vec<Found> {
    let mut out = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        if !RS_TEST_ATTR.is_match(line) {
            continue;
        }
        let mut top = idx;
        while top > 0 && RS_ATTR.is_match(lines[top - 1]) {
            top -= 1;
        }
        let Some(fn_idx) = (idx + 1..lines.len().min(idx + 12))
            .find(|&j| RS_FN.is_match(lines[j]) || !RS_ATTR.is_match(lines[j]))
            .filter(|&j| RS_FN.is_match(lines[j]))
        else {
            continue;
        };
        let attrs = &lines[top..fn_idx];
        let marker = if attrs.iter().any(|l| RS_IGNORE.is_match(l)) {
            "ignore"
        } else if attrs.iter().any(|l| RS_SHOULD_PANIC.is_match(l)) {
            "should_panic"
        } else {
            ""
        };
        let mut doc_lines = Vec::new();
        let mut j = top;
        while j > 0 {
            let Some(text) = lines[j - 1].trim().strip_prefix("///") else {
                break;
            };
            doc_lines.push(text.trim());
            j -= 1;
        }
        doc_lines.reverse();
        let name = RS_FN
            .captures(lines[fn_idx])
            .and_then(|c| c.get(1))
            .map_or("", |m| m.as_str());
        out.push(Found {
            line: fn_idx + 1,
            name: name.to_owned(),
            marker,
            doc: doc_lines.join(" ").trim().to_owned(),
        });
    }
    out
}

/// Tests with a plan id first (by id), then the rest, each by file and line.
fn test_order(t: &TestRow) -> (&str, &str, usize) {
    let id = if t.id.is_empty() { "~" } else { t.id.as_str() };
    (id, t.file.as_str(), t.line)
}

fn render(
    out: &mut impl Write,
    args: &Args,
    files: &mut [FileRow],
    tests: &mut [TestRow],
) -> anyhow::Result<()> {
    if args.format == Format::Json {
        let report = Report {
            git_ref: &args.git_ref,
            files,
            tests: if args.files { &[] } else { tests },
        };
        let mut ser = serde_json::Serializer::with_formatter(
            &mut *out,
            serde_json::ser::PrettyFormatter::with_indent(b" "),
        );
        report.serialize(&mut ser)?;
        writeln!(out)?;
        return Ok(());
    }
    let md = args.format == Format::Md;
    let row = |out: &mut dyn Write, cells: &[String]| -> std::io::Result<()> {
        let escaped: Vec<String> = cells.iter().map(|c| c.replace('|', "\\|")).collect();
        if md {
            writeln!(out, "| {} |", escaped.join(" | "))
        } else {
            writeln!(out, "{}", escaped.join("\t"))
        }
    };
    let head = |out: &mut dyn Write, cols: &[&str]| -> std::io::Result<()> {
        let cols: Vec<String> = cols.iter().map(|c| (*c).to_owned()).collect();
        row(out, &cols)?;
        if md {
            row(out, &vec!["---".to_owned(); cols.len()])?;
        }
        Ok(())
    };
    if md {
        let mut by_level: BTreeMap<&str, usize> = BTreeMap::new();
        for t in tests.iter() {
            *by_level.entry(t.level).or_default() += 1;
        }
        let levels: Vec<String> = by_level.iter().map(|(l, n)| format!("{l} {n}")).collect();
        let expected_fail = tests
            .iter()
            .filter(|t| matches!(t.marker, "fails" | "xfail"))
            .count();
        writeln!(
            out,
            "ref `{}` · test files {} · tests {} ({}) · expected-fail {expected_fail}\n",
            args.git_ref,
            files.len(),
            tests.len(),
            levels.join(", ")
        )?;
    }
    head(
        out,
        &[
            "file",
            "level",
            "tests",
            "lines",
            "stand-in signals",
            "appboot",
        ],
    )?;
    files.sort_by(|a, b| a.file.cmp(&b.file));
    for f in files.iter() {
        row(
            out,
            &[
                f.file.clone(),
                f.level.to_owned(),
                f.tests.to_string(),
                f.lines.to_string(),
                f.stand_in_signals.to_string(),
                if f.appboot { "yes" } else { "" }.to_owned(),
            ],
        )?;
    }
    if args.files {
        return Ok(());
    }
    writeln!(out)?;
    head(out, &["id", "level", "marker", "name", "file:line"])?;
    tests.sort_by(|a, b| test_order(a).cmp(&test_order(b)));
    for t in tests.iter() {
        row(
            out,
            &[
                t.id.clone(),
                t.level.to_owned(),
                t.marker.to_owned(),
                t.name.clone(),
                format!("{}:{}", t.file, t.line),
            ],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_id_requires_left_boundary() {
        assert_eq!(
            plan_id("covers 1A-web-09/1 flow").as_deref(),
            Some("1A-web-09/1")
        );
        assert_eq!(plan_id("K-web-14").as_deref(), Some("K-web-14"));
        assert_eq!(
            plan_id("auth 1B-auth-01_1").as_deref(),
            Some("1B-auth-01/1")
        );
        assert_eq!(plan_id("x1A-web-09"), None);
        assert_eq!(plan_id("pre-1A-web-09"), None);
        assert_eq!(plan_id("no id here"), None);
    }

    #[test]
    fn ts_markers_and_names() {
        let src = [
            "it('plain 1A-web-01', () => {",
            "  test.fails(\"broken\", () => {})",
            "test.skip(`later`, () => {})",
            "test.todo('someday')",
            "test.each([1, 2])('each %d', (n) => {})",
            "test('pw', async () => {",
            "  test.fail(true, 'known bug')",
        ];
        let found = ts_tests(&src);
        let got: Vec<(&str, &str)> = found.iter().map(|f| (f.name.as_str(), f.marker)).collect();
        assert_eq!(
            got,
            vec![
                ("plain 1A-web-01", ""),
                ("broken", "fails"),
                ("later", "skip"),
                ("someday", "todo"),
                ("each %d", ""),
                ("pw", "fails"),
            ]
        );
    }

    #[test]
    fn python_markers_and_docstrings() {
        let src = [
            "@pytest.mark.xfail(reason='x')",
            "def test_a():",
            "    \"\"\"K-api-3 checks a\"\"\"",
            "",
            "",
            "",
            "",
            "@pytest.mark.skip",
            "async def test_b(",
            "    client,",
            "):",
            "    pass",
        ];
        let found = py_tests(&src);
        assert_eq!(found.len(), 2);
        assert_eq!(
            (found[0].marker, found[0].doc.as_str()),
            ("xfail", "K-api-3 checks a")
        );
        assert_eq!(
            (found[1].name.as_str(), found[1].marker),
            ("test_b", "skip")
        );
    }

    #[test]
    fn kotlin_display_name_and_expected_to_fail() {
        let src = [
            "@Test",
            "@DisplayName(\"login works\")",
            "@ExpectedToFail(\"1A-auth-13/1: pending\")",
            "fun `logs in`() {",
            "}",
            "@Disabled",
            "@ParameterizedTest",
            "fun plain() {",
        ];
        let found = kt_tests(&src);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 4);
        assert_eq!(found[0].marker, "fails");
        assert_eq!(found[0].doc, "login works · 1A-auth-13/1: pending");
        assert_eq!(
            (found[1].name.as_str(), found[1].marker),
            ("plain", "disabled")
        );
    }

    #[test]
    fn rust_tests_with_markers_and_docs() {
        let src = [
            "#[cfg(test)]",
            "mod tests {",
            "    /// K-cli-1 parses args",
            "    #[test]",
            "    fn parses() {}",
            "    #[test]",
            "    #[ignore = \"slow\"]",
            "    fn slow() {}",
            "    #[should_panic(expected = \"boom\")]",
            "    #[test]",
            "    fn panics() {}",
            "    #[tokio::test(flavor = \"multi_thread\")]",
            "    async fn runs_async() {}",
            "    #[test]",
            "    let not_a_fn = 1;",
            "}",
        ];
        let found = rs_tests(&src);
        let got: Vec<(usize, &str, &str)> = found
            .iter()
            .map(|f| (f.line, f.name.as_str(), f.marker))
            .collect();
        assert_eq!(
            got,
            vec![
                (5, "parses", ""),
                (8, "slow", "ignore"),
                (11, "panics", "should_panic"),
                (13, "runs_async", ""),
            ]
        );
        assert_eq!(found[0].doc, "K-cli-1 parses args");
    }

    #[test]
    fn rust_files_without_tests_are_skipped_outside_tests_dir() {
        assert!(analyse("src/lib.rs", "fn main() {}\n", false).is_none());
        let (file, tests) = analyse("tests/cli.rs", "fn helper() {}\n", false).unwrap();
        assert_eq!((file.level, tests.len()), ("integration", 0));
        let (file, tests) = analyse("src/a.rs", "#[test]\nfn t() {}\n", false).unwrap();
        assert_eq!((file.level, tests.len()), ("unit", 1));
    }

    #[test]
    fn levels_and_appboot() {
        assert_eq!(level_of("web/e2e/login.spec.ts", "", Lang::Ts), "e2e");
        assert_eq!(level_of("a.e2e.ts", "", Lang::Ts), "e2e");
        assert_eq!(
            level_of("src/test/FooIntegrationTest.kt", "", Lang::Kt),
            "integration"
        );
        assert_eq!(
            level_of("src/test/Foo.kt", "@SpringBootTest", Lang::Kt),
            "integration"
        );
        assert_eq!(level_of("src/a.test.ts", "", Lang::Ts), "unit");
        let text = "vi.resetModules()\nawait openPage('/')\nit('x', () => {})\nvi.mock('a')\n";
        let (file, _) = analyse("src/a.test.ts", text, false).unwrap();
        assert!(file.appboot);
        assert_eq!(file.stand_in_signals, 1);
    }

    #[test]
    fn ids_only_drops_files_without_ids() {
        assert!(analyse("a.test.ts", "it('x', () => {})\n", true).is_none());
        let (file, tests) = analyse("a.test.ts", "it('W-ui-2 x', () => {})\n", true).unwrap();
        assert_eq!((file.tests, tests[0].id.as_str()), (1, "W-ui-2"));
    }
}
