//! `ap spec-verify`: run TLC configurations and Lean builds against expected.json baselines.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use anyhow::Context;
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::exit;
use crate::util::{self, TempDir, clip, literal_regex};

const TLC_FLAGS: [&str; 7] = ["-tool", "-workers", "1", "-fp", "0", "-lncheck", "final"];
const TLC_TOOL: &str = "http:tla2tools[url=https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar,checksum=sha256:936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88]@1.7.4";
const JAVA_TOOL: &str = "java@temurin-25";
/// Pinned so `expected.json` baselines do not shift with an unannounced checker release.
const TLA_TS_PACKAGE: &str = "tla@0.0.35";
const NPX_WARM_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);

static COUNTS: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"(\d+) states generated, (\d+) distinct states found"));
static INVARIANT: LazyLock<Regex> = LazyLock::new(|| literal_regex(r"Invariant (\w+) is violated"));

/// Discovery: if <root>/specs/tla or <root>/specs/lean exists, <root> is one project.
/// Otherwise <root>/projects/*/specs/{tla,lean} is scanned.
///
/// Engines: tla-ts (default) runs $TLA_TS, else `tla` on PATH, else `npx -y tla@0.0.35`.
/// jvm runs $TLA2TOOLS with $JAVA (or java), else mise-pinned tla2tools@1.7.4 and
/// java@temurin-25.
///
/// Exit: 0 = all matched, 1 = mismatch/new/error/missing, 2 = bad usage or no specs,
/// 3 = missing tool.
#[derive(Debug, clap::Args)]
#[command(verbatim_doc_comment)]
pub struct Args {
    /// Narrow to these project names.
    #[arg(value_name = "PROJECT")]
    pub projects: Vec<String>,
    /// Root to discover specs under (default: current directory).
    #[arg(long, value_name = "DIR")]
    pub specs_root: Option<PathBuf>,
    /// Narrow to config names starting with this prefix (repeatable).
    #[arg(long, value_name = "PREFIX")]
    pub only: Vec<String>,
    /// Model checker engine.
    #[arg(long, value_enum, default_value_t = Engine::TlaTs)]
    pub engine: Engine,
    /// Run `lake build` (and check-audit.sh when present) for Lean spec directories.
    #[arg(long)]
    pub lean: bool,
    /// Rewrite expected.json after an intentional model change.
    #[arg(long)]
    pub update: bool,
    /// List discovered directories and configs only.
    #[arg(long)]
    pub list: bool,
    /// Print one JSON result object.
    #[arg(long)]
    pub json: bool,
    /// Parallel TLC jobs.
    #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u16).range(1..))]
    pub jobs: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Engine {
    TlaTs,
    Jvm,
}

impl Engine {
    fn label(self) -> &'static str {
        match self {
            Self::TlaTs => "tla-ts",
            Self::Jvm => "jvm",
        }
    }

    fn baseline_name(self) -> &'static str {
        match self {
            Self::TlaTs => "tla-ts",
            Self::Jvm => "JVM TLC 2.19 (tla2tools v1.7.4)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    Pass,
    Violation,
    Deadlock,
    Error,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Violation => "violation",
            Self::Deadlock => "deadlock",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Outcome {
    outcome: Kind,
    #[serde(default)]
    invariant: Option<String>,
    #[serde(default)]
    distinct: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
enum Status {
    #[serde(rename = "OK")]
    Ok,
    #[serde(rename = "CHANGED")]
    Changed,
    #[serde(rename = "NEW")]
    New,
    #[serde(rename = "ERROR")]
    Error,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Changed => "CHANGED",
            Self::New => "NEW",
            Self::Error => "ERROR",
        }
    }
}

#[derive(Debug, Serialize)]
struct Row {
    project: String,
    cfg: String,
    got: Outcome,
    want: Option<Outcome>,
    status: Status,
}

#[derive(Debug, Serialize)]
struct LeanResult {
    project: String,
    dir: String,
    ok: bool,
    lake: i32,
    audit: Option<i32>,
    warnings: usize,
    tail: String,
}

#[derive(Debug, Clone)]
struct SpecDir {
    project: String,
    dir: PathBuf,
}

#[derive(Debug, Clone)]
struct TlaDir {
    spec: SpecDir,
    cfgs: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct ExpectedFile {
    #[serde(default)]
    configs: BTreeMap<String, Outcome>,
}

#[derive(Debug, Serialize)]
struct ExpectedOut<'a> {
    flags: String,
    engine: &'a str,
    configs: &'a BTreeMap<String, Outcome>,
}

pub fn run(args: &Args) -> anyhow::Result<u8> {
    let root = match &args.specs_root {
        Some(r) => r.clone(),
        None => env::current_dir()?,
    };
    let root = fs::canonicalize(&root).unwrap_or(root);
    let tla_dirs = find_tla_dirs(&root, &args.projects)?;
    let lean_dirs = find_lean_dirs(&root, &args.projects);
    if tla_dirs.is_empty() && lean_dirs.is_empty() {
        eprintln!(
            "No formal specs found under {}\n\nRun `ap spec-verify --help` for discovery rules.",
            root.display()
        );
        return Ok(exit::USAGE);
    }
    if args.list {
        for d in &tla_dirs {
            let note = if d.spec.dir.join("expected.json").exists() {
                ""
            } else {
                "\t(no expected.json)"
            };
            println!(
                "{}\t{} cfg\t{}{note}",
                d.spec.project,
                d.cfgs.len(),
                rel(&root, &d.spec.dir)
            );
        }
        for l in &lean_dirs {
            println!("{}\tlean\t{}", l.project, rel(&root, &l.dir));
        }
        return Ok(exit::OK);
    }

    let jobs: Vec<(&TlaDir, &str)> = tla_dirs
        .iter()
        .flat_map(|d| d.cfgs.iter().map(move |c| (d, c.as_str())))
        .filter(|(_, cfg)| args.only.is_empty() || args.only.iter().any(|p| cfg.starts_with(p)))
        .collect();
    let runner = if jobs.is_empty() {
        None
    } else {
        match resolve_runner(args.engine, &root) {
            Ok(r) => Some(r),
            Err(msg) => {
                eprintln!("{msg}");
                return Ok(exit::MISSING_TOOL);
            }
        }
    };
    if args.lean && !lean_dirs.is_empty() && util::which("lake").is_none() {
        eprintln!("lake not found: install Lean 4 (elan) to run --lean");
        return Ok(exit::MISSING_TOOL);
    }

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(usize::from(args.jobs))
        .build()?;
    let results: Vec<Outcome> = match &runner {
        None => Vec::new(),
        Some(runner) => pool.install(|| {
            if jobs.len() > 1 && args.jobs > 1 {
                util::warm_npx(&runner.prefix, NPX_WARM_TIMEOUT);
            }
            jobs.par_iter()
                .map(|(d, cfg)| run_cfg(runner, &d.spec.dir, cfg))
                .collect()
        }),
    };

    let mut rows = Vec::new();
    let mut missing = Vec::new();
    for d in &tla_dirs {
        let want = read_expected(&d.spec.dir)?;
        let mine: Vec<(&str, &Outcome)> = jobs
            .iter()
            .zip(&results)
            .filter(|((jd, _), _)| jd.spec.dir == d.spec.dir)
            .map(|((_, cfg), got)| (*cfg, got))
            .collect();
        for (cfg, got) in &mine {
            let w = want.get(*cfg).cloned();
            rows.push(Row {
                project: d.spec.project.clone(),
                cfg: (*cfg).to_owned(),
                status: status_of(got, w.as_ref()),
                got: (*got).clone(),
                want: w,
            });
        }
        if args.only.is_empty() {
            missing.extend(
                want.keys()
                    .filter(|k| !d.cfgs.contains(k))
                    .map(|k| format!("{}/{k}", d.spec.project)),
            );
        }
        if args.update && !mine.is_empty() {
            let got: BTreeMap<String, Outcome> = mine
                .iter()
                .map(|(c, o)| ((*c).to_owned(), (*o).clone()))
                .collect();
            write_expected(&d.spec.dir, want, got, &d.cfgs, args.engine)?;
        }
    }
    let lean: Vec<LeanResult> = if args.lean {
        lean_dirs.iter().map(|d| build_lean(&root, d)).collect()
    } else {
        Vec::new()
    };
    report(&rows, &missing, &lean, args)?;
    if args.update {
        return Ok(exit::OK);
    }
    let bad = rows.iter().any(|r| r.status != Status::Ok)
        || !missing.is_empty()
        || lean.iter().any(|l| !l.ok);
    Ok(if bad { exit::FINDINGS } else { exit::OK })
}

fn rel(root: &Path, path: &Path) -> String {
    let shown = path.strip_prefix(root).unwrap_or(path);
    shown.display().to_string()
}

fn spec_dirs(root: &Path, projects: &[String], kind: &str) -> Vec<SpecDir> {
    let wanted = |name: &str| projects.is_empty() || projects.iter().any(|p| p == name);
    let single = root.join("specs").join(kind);
    if single.exists() {
        let project = root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        return if wanted(&project) {
            vec![SpecDir {
                project,
                dir: single,
            }]
        } else {
            Vec::new()
        };
    }
    let Ok(entries) = fs::read_dir(root.join("projects")) else {
        return Vec::new();
    };
    let mut dirs: Vec<SpecDir> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let project = e.file_name().to_string_lossy().into_owned();
            let dir = e.path().join("specs").join(kind);
            (wanted(&project) && dir.exists()).then_some(SpecDir { project, dir })
        })
        .collect();
    dirs.sort_by(|a, b| a.project.cmp(&b.project));
    dirs
}

fn find_tla_dirs(root: &Path, projects: &[String]) -> anyhow::Result<Vec<TlaDir>> {
    let mut out = Vec::new();
    for spec in spec_dirs(root, projects, "tla") {
        let mut cfgs: Vec<String> = fs::read_dir(&spec.dir)
            .with_context(|| format!("reading {}", spec.dir.display()))?
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".cfg"))
            .collect();
        cfgs.sort();
        if !cfgs.is_empty() {
            out.push(TlaDir { spec, cfgs });
        }
    }
    Ok(out)
}

fn find_lean_dirs(root: &Path, projects: &[String]) -> Vec<SpecDir> {
    spec_dirs(root, projects, "lean")
        .into_iter()
        .filter(|d| d.dir.join("lakefile.lean").exists() || d.dir.join("lakefile.toml").exists())
        .collect()
}

/// Command prefix for one engine; `Err` carries the missing-tool message.
fn resolve_runner(engine: Engine, root: &Path) -> Result<Runner, String> {
    match engine {
        Engine::TlaTs => resolve_tla_ts().map(|prefix| Runner {
            prefix,
            jvm_tmp: false,
        }),
        Engine::Jvm => resolve_jvm(root).map(|prefix| Runner {
            prefix,
            jvm_tmp: true,
        }),
    }
}

#[derive(Debug, Clone)]
struct Runner {
    prefix: Vec<OsString>,
    jvm_tmp: bool,
}

impl Runner {
    fn command(&self, cfg: &str, module: &str, meta: &Path) -> Vec<OsString> {
        let mut argv = self.prefix.clone();
        if self.jvm_tmp
            && let Some(pos) = argv.iter().position(|a| a == "-cp")
        {
            let mut tmp = OsString::from("-Djava.io.tmpdir=");
            tmp.push(meta);
            argv.insert(pos, tmp);
        }
        argv.extend(TLC_FLAGS.iter().map(OsString::from));
        argv.push("-metadir".into());
        argv.push(meta.as_os_str().to_owned());
        argv.push("-config".into());
        argv.push(cfg.into());
        argv.push(module.into());
        argv
    }
}

fn resolve_tla_ts() -> Result<Vec<OsString>, String> {
    if let Some(bin) = env::var_os("TLA_TS").filter(|v| !v.is_empty()) {
        return util::which(&bin)
            .map(|p| vec![p.into_os_string()])
            .ok_or_else(|| {
                format!(
                    "tla-ts not found: TLA_TS={} is not an executable on PATH",
                    bin.to_string_lossy()
                )
            });
    }
    if let Some(tla) = util::which("tla") {
        return Ok(vec![tla.into_os_string()]);
    }
    if let Some(npx) = util::which("npx") {
        return Ok(vec![
            npx.into_os_string(),
            "-y".into(),
            TLA_TS_PACKAGE.into(),
        ]);
    }
    Err("tla-ts not found: set TLA_TS, put `tla` on PATH (npm i -g tla), or install Node.js for npx; or use --engine jvm".into())
}

fn resolve_jvm(root: &Path) -> Result<Vec<OsString>, String> {
    let java_env = env::var_os("JAVA").filter(|v| !v.is_empty());
    let (jar, java) = if let Some(jar) = env::var_os("TLA2TOOLS").filter(|v| !v.is_empty()) {
        (
            PathBuf::from(jar),
            java_env.unwrap_or_else(|| "java".into()),
        )
    } else {
        let missing = || {
            format!(
                "TLC not found: set TLA2TOOLS and JAVA, or run mise install {JAVA_TOOL} '<tla2tools>' first"
            )
        };
        if util::which("mise").is_none() {
            return Err(missing());
        }
        let mise = |args: &[&str]| -> String {
            Command::new("mise")
                .args(args)
                .current_dir(root)
                .env("MISE_CEILING_PATHS", root)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
                .unwrap_or_default()
        };
        let jar_dir = mise(&["where", TLC_TOOL]);
        let java = match java_env {
            Some(j) => j,
            None => OsString::from(mise(&["which", "java", "--tool", JAVA_TOOL])),
        };
        if jar_dir.is_empty() || java.is_empty() {
            return Err(missing());
        }
        (Path::new(&jar_dir).join("tla2tools.jar"), java)
    };
    if util::which(&java).is_none() {
        return Err(format!(
            "java not found: {} is not executable",
            java.to_string_lossy()
        ));
    }
    Ok(vec![
        java,
        "-Xmx2g".into(),
        "-cp".into(),
        jar.into_os_string(),
        "tlc2.TLC".into(),
    ])
}

fn module_of(cfg: &str) -> &str {
    let head = cfg.split('-').next().unwrap_or(cfg);
    head.strip_suffix(".cfg").unwrap_or(head)
}

fn run_cfg(runner: &Runner, dir: &Path, cfg: &str) -> Outcome {
    let meta = match TempDir::new("ap-tlc") {
        Ok(m) => m,
        Err(err) => return error_outcome(format!("cannot create metadir: {err}")),
    };
    let argv = runner.command(cfg, module_of(cfg), meta.path());
    let Some((program, rest)) = argv.split_first() else {
        return error_outcome("empty runner".into());
    };
    match Command::new(program).args(rest).current_dir(dir).output() {
        Ok(out) => {
            let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&out.stderr));
            parse_tlc(&text, out.status.code().unwrap_or(1))
        }
        Err(err) => parse_tlc(&err.to_string(), 127),
    }
}

fn error_outcome(msg: String) -> Outcome {
    Outcome {
        outcome: Kind::Error,
        invariant: Some(msg),
        distinct: None,
    }
}

pub(crate) fn parse_tlc(out: &str, code: i32) -> Outcome {
    let distinct = COUNTS
        .captures_iter(out)
        .last()
        .and_then(|c| c[2].parse().ok());
    let outcome = |kind, invariant: Option<&str>| Outcome {
        outcome: kind,
        invariant: invariant.map(str::to_owned),
        distinct,
    };
    if let Some(c) = INVARIANT.captures(out) {
        return outcome(Kind::Violation, Some(&c[1]));
    }
    if out.contains("Deadlock reached") {
        return outcome(Kind::Deadlock, None);
    }
    if out.contains("Temporal properties were violated") {
        return outcome(Kind::Violation, Some("temporal"));
    }
    if code == 0 && out.contains("No error has been found") {
        return outcome(Kind::Pass, None);
    }
    let last = out.trim().lines().last().unwrap_or("?");
    outcome(Kind::Error, Some(&clip(last, 200)))
}

fn status_of(got: &Outcome, want: Option<&Outcome>) -> Status {
    match want {
        _ if got.outcome == Kind::Error => Status::Error,
        None => Status::New,
        Some(w) if w == got => Status::Ok,
        Some(_) => Status::Changed,
    }
}

fn read_expected(dir: &Path) -> anyhow::Result<BTreeMap<String, Outcome>> {
    let path = dir.join("expected.json");
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let parsed: ExpectedFile =
        serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    Ok(parsed.configs)
}

fn write_expected(
    dir: &Path,
    want: BTreeMap<String, Outcome>,
    got: BTreeMap<String, Outcome>,
    cfgs: &[String],
    engine: Engine,
) -> anyhow::Result<()> {
    let present: BTreeSet<&str> = cfgs.iter().map(String::as_str).collect();
    let mut configs: BTreeMap<String, Outcome> = want
        .into_iter()
        .filter(|(k, _)| present.contains(k.as_str()))
        .collect();
    configs.extend(got.into_iter().filter(|(_, o)| o.outcome != Kind::Error));
    let flags = TLC_FLAGS.join(" ");
    let doc = ExpectedOut {
        flags: format!("{flags} (no -deadlock)"),
        engine: engine.baseline_name(),
        configs: &configs,
    };
    let path = dir.join("expected.json");
    fs::write(&path, to_json(&doc)? + "\n").with_context(|| format!("writing {}", path.display()))
}

fn to_json(value: &impl Serialize) -> anyhow::Result<String> {
    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(
        &mut buf,
        serde_json::ser::PrettyFormatter::with_indent(b" "),
    );
    value.serialize(&mut ser)?;
    Ok(String::from_utf8(buf)?)
}

fn build_lean(root: &Path, d: &SpecDir) -> LeanResult {
    let capture = |cmd: &mut Command| -> (i32, String) {
        match cmd.current_dir(&d.dir).output() {
            Ok(o) => {
                let mut text = String::from_utf8_lossy(&o.stdout).into_owned();
                text.push_str(&String::from_utf8_lossy(&o.stderr));
                (o.status.code().unwrap_or(1), text)
            }
            Err(err) => (127, err.to_string()),
        }
    };
    let (lake, lake_out) = capture(Command::new("lake").arg("build"));
    let audit = d
        .dir
        .join("check-audit.sh")
        .exists()
        .then(|| capture(Command::new("bash").arg("check-audit.sh")));
    let warnings = lake_out.lines().filter(|l| l.contains("warning:")).count();
    let ok = lake == 0 && audit.as_ref().is_none_or(|(code, _)| *code == 0);
    let all = format!(
        "{lake_out}{}",
        audit.as_ref().map_or("", |(_, out)| out.as_str())
    );
    let lines: Vec<&str> = all.trim().lines().collect();
    let tail = lines[lines.len().saturating_sub(3)..].join(" | ");
    LeanResult {
        project: d.project.clone(),
        dir: rel(root, &d.dir),
        ok,
        lake,
        audit: audit.map(|(code, _)| code),
        warnings,
        tail,
    }
}

fn describe(o: Option<&Outcome>) -> String {
    let Some(o) = o else {
        return "none".into();
    };
    let kind = o.outcome.label();
    let inv = o
        .invariant
        .as_deref()
        .map_or(String::new(), |i| format!(" {i}"));
    let distinct = o.distinct.map_or("?".into(), |d| d.to_string());
    format!("{kind}{inv} · {distinct} distinct")
}

fn report(
    rows: &[Row],
    missing: &[String],
    lean: &[LeanResult],
    args: &Args,
) -> anyhow::Result<()> {
    let count = |s: Status| rows.iter().filter(|r| r.status == s).count();
    if args.json {
        let summary = serde_json::json!({
            "OK": count(Status::Ok),
            "CHANGED": count(Status::Changed),
            "NEW": count(Status::New),
            "ERROR": count(Status::Error),
            "MISSING": missing.len(),
        });
        let doc = serde_json::json!({
            "engine": args.engine.label(),
            "summary": summary,
            "rows": rows,
            "missing": missing,
            "lean": lean,
        });
        println!("{}", to_json(&doc)?);
        return Ok(());
    }
    let mut projects: Vec<&str> = Vec::new();
    for r in rows {
        if !projects.contains(&r.project.as_str()) {
            projects.push(&r.project);
        }
    }
    for project in projects {
        let mine: Vec<&Row> = rows.iter().filter(|r| r.project == project).collect();
        let ok = mine.iter().filter(|r| r.status == Status::Ok).count();
        println!("\n## {project} ({ok}/{} matched)", mine.len());
        for r in mine.iter().filter(|r| r.status != Status::Ok) {
            let want = r.want.as_ref().map_or(String::new(), |w| {
                format!("  (expected {})", describe(Some(w)))
            });
            println!(
                "{:<7} {}: {}{want}",
                r.status.label(),
                r.cfg,
                describe(Some(&r.got))
            );
        }
    }
    for m in missing {
        println!("MISSING {m}: listed in expected.json but the config file is missing");
    }
    for l in lean {
        let audit = l.audit.map_or(String::new(), |a| format!(" audit={a}"));
        let tail = if l.ok {
            String::new()
        } else {
            format!("  {}", l.tail)
        };
        println!(
            "LEAN    {}: {} lake={}{audit} warnings={}{tail}",
            l.project,
            if l.ok { "OK" } else { "FAIL" },
            l.lake,
            l.warnings
        );
    }
    println!(
        "\n{}: OK {} · CHANGED {} · NEW {} · ERROR {} · MISSING {}{}",
        args.engine.label(),
        count(Status::Ok),
        count(Status::Changed),
        count(Status::New),
        count(Status::Error),
        missing.len(),
        if args.update {
            " — expected.json updated"
        } else {
            ""
        }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass(distinct: u64) -> Outcome {
        Outcome {
            outcome: Kind::Pass,
            invariant: None,
            distinct: Some(distinct),
        }
    }

    #[test]
    fn parses_tlc_outcomes() {
        let ok = "10 states generated, 4 distinct states found\nModel checking completed. No error has been found.";
        assert_eq!(parse_tlc(ok, 0), pass(4));
        assert_eq!(parse_tlc(ok, 1).outcome, Kind::Error);
        let inv = parse_tlc(
            "Error: Invariant TypeOK is violated.\n3 states generated, 2 distinct states found",
            12,
        );
        assert_eq!(
            (inv.outcome, inv.invariant.as_deref(), inv.distinct),
            (Kind::Violation, Some("TypeOK"), Some(2))
        );
        assert_eq!(
            parse_tlc("Error: Deadlock reached.", 11).outcome,
            Kind::Deadlock
        );
        let temporal = parse_tlc("Error: Temporal properties were violated.", 13);
        assert_eq!(temporal.invariant.as_deref(), Some("temporal"));
        let err = parse_tlc("boom\nlast line\n", 1);
        assert_eq!(
            (err.outcome, err.invariant.as_deref()),
            (Kind::Error, Some("last line"))
        );
    }

    #[test]
    fn statuses() {
        assert_eq!(status_of(&pass(1), None), Status::New);
        assert_eq!(status_of(&pass(1), Some(&pass(1))), Status::Ok);
        assert_eq!(status_of(&pass(1), Some(&pass(2))), Status::Changed);
        assert_eq!(
            status_of(&error_outcome("x".into()), Some(&pass(1))),
            Status::Error
        );
    }

    #[test]
    fn module_names_come_from_cfg_prefix() {
        assert_eq!(module_of("Lock.cfg"), "Lock");
        assert_eq!(module_of("Lock-small.cfg"), "Lock");
    }

    #[test]
    fn runner_command_shapes() {
        let meta = Path::new("/tmp/meta");
        let tla = Runner {
            prefix: vec!["tla".into()],
            jvm_tmp: false,
        };
        let argv: Vec<String> = tla
            .command("A-x.cfg", "A", meta)
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            argv.join(" "),
            "tla -tool -workers 1 -fp 0 -lncheck final -metadir /tmp/meta -config A-x.cfg A"
        );
        let jvm = Runner {
            prefix: vec![
                "java".into(),
                "-Xmx2g".into(),
                "-cp".into(),
                "t.jar".into(),
                "tlc2.TLC".into(),
            ],
            jvm_tmp: true,
        };
        let argv: Vec<String> = jvm
            .command("A.cfg", "A", meta)
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(
            argv.join(" ")
                .starts_with("java -Xmx2g -Djava.io.tmpdir=/tmp/meta -cp t.jar tlc2.TLC -tool")
        );
    }

    #[test]
    fn discovery_shapes() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("projects/b/specs/tla")).unwrap();
        fs::create_dir_all(root.join("projects/a/specs/tla")).unwrap();
        fs::create_dir_all(root.join("projects/c/specs/lean")).unwrap();
        fs::write(root.join("projects/a/specs/tla/M.cfg"), "").unwrap();
        fs::write(root.join("projects/b/specs/tla/M.cfg"), "").unwrap();
        fs::write(root.join("projects/c/specs/lean/lakefile.toml"), "").unwrap();
        let tla = find_tla_dirs(root, &[]).unwrap();
        let names: Vec<&str> = tla.iter().map(|d| d.spec.project.as_str()).collect();
        assert_eq!(names, vec!["a", "b"]);
        assert_eq!(find_tla_dirs(root, &["b".into()]).unwrap().len(), 1);
        assert_eq!(find_lean_dirs(root, &[]).len(), 1);

        fs::create_dir_all(root.join("specs/tla")).unwrap();
        fs::write(root.join("specs/tla/S.cfg"), "").unwrap();
        let single = find_tla_dirs(root, &[]).unwrap();
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].cfgs, vec!["S.cfg"]);
    }

    #[test]
    fn update_keeps_present_and_drops_removed_configs() {
        let tmp = tempfile::tempdir().unwrap();
        let mut want = BTreeMap::new();
        want.insert("Old.cfg".to_owned(), pass(1));
        want.insert("Keep.cfg".to_owned(), pass(2));
        let mut got = BTreeMap::new();
        got.insert("New.cfg".to_owned(), pass(3));
        let cfgs = vec!["Keep.cfg".to_owned(), "New.cfg".to_owned()];
        got.insert("Keep.cfg".to_owned(), error_outcome("crashed".into()));
        write_expected(tmp.path(), want, got, &cfgs, Engine::TlaTs).unwrap();
        let read = read_expected(tmp.path()).unwrap();
        assert_eq!(read.keys().collect::<Vec<_>>(), vec!["Keep.cfg", "New.cfg"]);
        assert_eq!(
            read["Keep.cfg"],
            pass(2),
            "an ERROR run keeps the previous baseline"
        );
        let text = fs::read_to_string(tmp.path().join("expected.json")).unwrap();
        assert!(text.starts_with("{\n \"flags\": \"-tool -workers 1 -fp 0 -lncheck final (no -deadlock)\",\n \"engine\": \"tla-ts\","));
        assert!(text.ends_with("}\n"));
    }
}
