//! `ap link`: link handbook skills into agent harnesses and repositories.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::time::SystemTime;

use anyhow::Context;
use regex::Regex;
use walkdir::WalkDir;

use crate::exit;
use crate::util::{literal_regex, utc_stamp};

static EXTENDS: LazyLock<Regex> =
    LazyLock::new(|| literal_regex(r"^extends:\s*([A-Za-z0-9_-]+)\s*$"));

const EXCLUDE_PATTERNS: [&str; 2] = [".claude/skills/dev-*", ".agents/skills/dev-*"];
const REPO_HARNESSES: [&str; 2] = [".claude/skills", ".agents/skills"];
const LEGACY_TOOLS: [&str; 7] = [
    "commit-check",
    "doc-lint",
    "md-table-to-list",
    "mermaid-check",
    "spec-verify",
    "test-inventory",
    "handbook-link",
];

/// Root resolution: --root, then $AGENT_PLAYBOOK_ROOT, then the repository that holds this
/// binary (<repo>/cli/target/...), then ~/.agent-handbook, then the plugin root recorded by
/// scripts/ensure-ap.sh, then the current directory. A root must contain skills/global.
///
/// Exit: 0 = done, 1 = warnings or broken links, 2 = bad usage or unknown skill.
#[derive(Debug, clap::Args)]
#[command(verbatim_doc_comment)]
pub struct Args {
    /// Handbook root that holds skills/global and skills/local.
    #[arg(long, global = true, value_name = "PATH")]
    pub root: Option<PathBuf>,
    #[command(subcommand)]
    pub command: LinkCommand,
}

#[derive(Debug, clap::Subcommand)]
pub enum LinkCommand {
    /// Link global skills into every harness and `ap` into ~/.local/bin.
    Global(GlobalArgs),
    /// Link local stack skills (with transitive `extends:`) into one repository.
    Use(UseArgs),
    /// Report broken symlinks in handbook-managed locations.
    Doctor(DoctorArgs),
}

#[derive(Debug, clap::Args)]
pub struct GlobalArgs {
    /// Print what would change and change nothing.
    #[arg(long)]
    pub dry_run: bool,
    /// Back up a real file or directory and replace it with a link.
    #[arg(long)]
    pub force: bool,
    /// Extra harnesses to link even when their skills directory does not exist yet.
    #[arg(long, value_enum, value_delimiter = ',')]
    pub harnesses: Vec<Harness>,
    /// Skip ~/.claude/skills, e.g. when the Claude Code plugin already provides the skills.
    /// Implied when the root is a Claude Code plugin cache directory.
    #[arg(long, verbatim_doc_comment)]
    pub no_claude: bool,
}

#[derive(Debug, clap::Args)]
pub struct UseArgs {
    /// Local skill names, e.g. dev-react-web.
    #[arg(required = true, value_name = "SKILL")]
    pub skills: Vec<String>,
    /// Target repository.
    #[arg(long, value_name = "REPO", default_value = ".")]
    pub dir: PathBuf,
    /// Remove handbook-managed links instead of creating them.
    #[arg(long)]
    pub remove: bool,
    /// Do not touch <git-common-dir>/info/exclude.
    #[arg(long)]
    pub no_exclude: bool,
}

#[derive(Debug, clap::Args)]
pub struct DoctorArgs {
    /// Also check <REPO>/.agents/skills and <REPO>/.claude/skills.
    #[arg(long, value_name = "REPO")]
    pub dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Harness {
    Claude,
    Codex,
    Cursor,
    Devin,
    Antigravity,
}

impl Harness {
    const ALL: [Self; 5] = [
        Self::Claude,
        Self::Codex,
        Self::Cursor,
        Self::Devin,
        Self::Antigravity,
    ];

    fn skills_dir(self, home: &Path) -> PathBuf {
        home.join(match self {
            Self::Claude => ".claude/skills",
            Self::Codex => ".codex/skills",
            Self::Cursor => ".cursor/skills",
            Self::Devin => ".config/devin/skills",
            Self::Antigravity => ".gemini/antigravity/skills",
        })
    }
}

#[derive(Debug)]
struct Ctx {
    root: PathBuf,
    home: PathBuf,
    private: PathBuf,
    plugin_dirs: Vec<PathBuf>,
}

pub fn run(args: &Args) -> anyhow::Result<u8> {
    let Some(home) = env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
    else {
        eprintln!("HOME is not set");
        return Ok(exit::USAGE);
    };
    if let LinkCommand::Doctor(a) = &args.command {
        return doctor(&home, a);
    }
    let plugin_dirs = plugin_dirs(&home);
    let sources = RootSources {
        explicit: args.root.clone(),
        env: env::var_os("AGENT_PLAYBOOK_ROOT")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from),
        exe: env::current_exe().ok(),
        home: home.clone(),
        data_dir: data_dir(&home),
        cwd: env::current_dir().ok(),
        plugin_dirs: plugin_dirs.clone(),
    };
    let root = match resolve_root(&sources) {
        Ok(root) => root,
        Err(msg) => {
            eprintln!("{msg}");
            return Ok(exit::USAGE);
        }
    };
    let ctx = Ctx {
        root,
        private: home.join(".agent-handbook-private"),
        home,
        plugin_dirs,
    };
    match &args.command {
        LinkCommand::Global(a) => global(&ctx, a),
        LinkCommand::Use(a) => use_skills(&ctx, a),
        LinkCommand::Doctor(_) => Ok(exit::OK),
    }
}

/// Claude Code plugin directories; a root inside them is a versioned cache copy.
fn plugin_dirs(home: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![home.join(".claude/plugins")];
    if let Some(config) = env::var_os("CLAUDE_CONFIG_DIR").filter(|v| !v.is_empty()) {
        dirs.push(PathBuf::from(config).join("plugins"));
    }
    dirs
}

/// True when `path` resolves inside one of `dirs` (compared after canonicalization).
pub(crate) fn under_any(path: &Path, dirs: &[PathBuf]) -> bool {
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    dirs.iter().any(|d| {
        let d = fs::canonicalize(d).unwrap_or_else(|_| d.clone());
        path.starts_with(d)
    })
}

fn data_dir(home: &Path) -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map_or_else(|| home.join(".local/share"), PathBuf::from)
        .join("agent-playbook")
}

#[derive(Debug, Clone)]
pub(crate) struct RootSources {
    pub explicit: Option<PathBuf>,
    pub env: Option<PathBuf>,
    pub exe: Option<PathBuf>,
    pub home: PathBuf,
    pub data_dir: PathBuf,
    pub cwd: Option<PathBuf>,
    pub plugin_dirs: Vec<PathBuf>,
}

fn is_handbook(dir: &Path) -> bool {
    dir.join("skills/global").is_dir()
}

/// The handbook root, canonicalized. Explicit sources must be valid; fallbacks are probed.
pub(crate) fn resolve_root(s: &RootSources) -> Result<PathBuf, String> {
    for (label, path) in [("--root", &s.explicit), ("AGENT_PLAYBOOK_ROOT", &s.env)] {
        if let Some(path) = path {
            return if is_handbook(path) {
                Ok(fs::canonicalize(path).unwrap_or_else(|_| path.clone()))
            } else {
                Err(format!(
                    "{label} {} does not contain skills/global",
                    path.display()
                ))
            };
        }
    }
    let exe_root = s
        .exe
        .as_ref()
        .and_then(|exe| fs::canonicalize(exe).ok())
        .and_then(|exe| {
            exe.ancestors()
                .skip(1)
                .find(|dir| exe.starts_with(dir.join("cli/target")) && is_handbook(dir))
                .map(Path::to_path_buf)
        });
    let stamped = fs::read_to_string(s.data_dir.join("ap.root"))
        .ok()
        .map(|t| PathBuf::from(t.trim()))
        .filter(|p| !p.as_os_str().is_empty());
    // A ~/.agent-handbook that points into a plugin cache goes stale on plugin update;
    // the fresh plugin root comes from the ap.root stamp instead.
    let home_clone = Some(s.home.join(".agent-handbook")).filter(|p| !under_any(p, &s.plugin_dirs));
    [exe_root, home_clone, stamped, s.cwd.clone()]
    .into_iter()
    .flatten()
    .find(|dir| is_handbook(dir))
    .map(|dir| fs::canonicalize(&dir).unwrap_or(dir))
    .ok_or_else(|| {
        "cannot find the handbook root (a directory with skills/global); pass --root or set AGENT_PLAYBOOK_ROOT".to_owned()
    })
}

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y)
}

/// Make `dst` a symlink to `src`. Returns `false` when a real path blocks it without --force.
fn link(src: &Path, dst: &Path, force: bool, dry: bool) -> anyhow::Result<bool> {
    let src = fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    let prefix = if dry { "DRY " } else { "" };
    if dst.is_symlink() {
        if fs::canonicalize(dst).is_ok_and(|real| real == src) {
            println!("{prefix}ok symlink {} -> {}", dst.display(), src.display());
            return Ok(true);
        }
        println!("{prefix}replace symlink {}", dst.display());
        if !dry {
            fs::remove_file(dst).with_context(|| format!("removing {}", dst.display()))?;
        }
    } else if dst.exists() {
        if !force {
            println!(
                "warning: {} is a real file or directory; skip (use --force to back up and replace)",
                dst.display()
            );
            return Ok(false);
        }
        let mut name = dst.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".bak.{}", utc_stamp(SystemTime::now())));
        let backup = dst.with_file_name(name);
        println!("{prefix}backup {} -> {}", dst.display(), backup.display());
        if !dry {
            fs::rename(dst, &backup).with_context(|| format!("backing up {}", dst.display()))?;
        }
    }
    println!("{prefix}link {} -> {}", dst.display(), src.display());
    if !dry {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        symlink(&src, dst)?;
    }
    Ok(true)
}

fn symlink(src: &Path, dst: &Path) -> anyhow::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(src, dst)
            .with_context(|| format!("linking {} -> {}", dst.display(), src.display()))
    }
    #[cfg(not(unix))]
    {
        anyhow::bail!(
            "symlinks are only supported on unix: {} -> {}",
            dst.display(),
            src.display()
        )
    }
}

fn skill_dirs(base: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(base) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.join("SKILL.md").exists())
        .collect();
    dirs.sort();
    dirs
}

fn global(ctx: &Ctx, a: &GlobalArgs) -> anyhow::Result<u8> {
    let mut ok = true;
    let prefix = if a.dry_run { "DRY " } else { "" };
    let handbook = ctx.home.join(".agent-handbook");
    let plugin_root = under_any(&ctx.root, &ctx.plugin_dirs);
    if plugin_root {
        println!(
            "{prefix}skip {}: root {} is a plugin cache directory that changes on plugin update",
            handbook.display(),
            ctx.root.display()
        );
    } else if !handbook.is_symlink() && same_file(&handbook, &ctx.root) {
        println!("{prefix}ok root {}", handbook.display());
    } else {
        ok &= link(&ctx.root, &handbook, a.force, a.dry_run)?;
    }
    let mut targets = vec![ctx.home.join(".agents/skills")];
    if a.no_claude || plugin_root {
        println!(
            "{prefix}skip {}: Claude skills come from the plugin or --no-claude",
            Harness::Claude.skills_dir(&ctx.home).display()
        );
    } else {
        targets.push(Harness::Claude.skills_dir(&ctx.home));
    }
    targets.extend(
        Harness::ALL
            .into_iter()
            .filter(|h| *h != Harness::Claude)
            .map(|h| (h, h.skills_dir(&ctx.home)))
            .filter(|(h, dir)| a.harnesses.contains(h) || dir.exists())
            .map(|(_, dir)| dir),
    );
    let public = skill_dirs(&ctx.root.join("skills/global"));
    let private = skill_dirs(&ctx.private.join("skills/global"));
    for target in &targets {
        for src in public.iter().chain(&private) {
            let Some(name) = src.file_name() else {
                continue;
            };
            ok &= link(src, &target.join(name), a.force, a.dry_run)?;
        }
    }
    ok &= link_self(ctx, a)?;
    remove_legacy_tool_links(&ctx.home.join(".local/bin"), a.dry_run)?;
    Ok(if ok { exit::OK } else { exit::FINDINGS })
}

fn link_self(ctx: &Ctx, a: &GlobalArgs) -> anyhow::Result<bool> {
    let Ok(exe) = env::current_exe().and_then(fs::canonicalize) else {
        return Ok(true);
    };
    let dst = ctx.home.join(".local/bin/ap");
    if same_file(&dst, &exe) {
        let prefix = if a.dry_run { "DRY " } else { "" };
        println!("{prefix}ok ap {}", dst.display());
        return Ok(true);
    }
    link(&exe, &dst, a.force, a.dry_run)
}

/// Remove broken links left by the retired script tools (tools/* and scripts/handbook-link).
fn remove_legacy_tool_links(bin: &Path, dry: bool) -> anyhow::Result<()> {
    for name in LEGACY_TOOLS {
        let path = bin.join(name);
        let Ok(target) = fs::read_link(&path) else {
            continue;
        };
        let target_text = target.to_string_lossy();
        let legacy =
            target_text.contains("/tools/") || target_text.ends_with("scripts/handbook-link");
        if legacy && !path.exists() {
            println!(
                "{}remove stale link {}",
                if dry { "DRY " } else { "" },
                path.display()
            );
            if !dry {
                fs::remove_file(&path).with_context(|| format!("removing {}", path.display()))?;
            }
        }
    }
    Ok(())
}

fn git(repo: &Path, args: &[&str]) -> Option<std::process::Output> {
    Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .ok()
}

fn tracked(repo: &Path, rel: &str) -> bool {
    git(repo, &["ls-files", "--error-unmatch", rel]).is_some_and(|o| o.status.success())
}

fn local_skill(ctx: &Ctx, name: &str) -> Option<PathBuf> {
    [
        ctx.root.join("skills/local"),
        ctx.private.join("skills/local"),
    ]
    .into_iter()
    .map(|base| base.join(name))
    .find(|p| p.join("SKILL.md").exists())
}

/// `extends:` value from the SKILL.md front matter.
pub(crate) fn extends_of(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    lines
        .take_while(|l| l.trim_end() != "---")
        .find_map(|l| EXTENDS.captures(l).map(|c| c[1].to_owned()))
}

/// Requested skills plus their transitive `extends:` parents, parents first.
fn resolve_skills(ctx: &Ctx, names: &[String]) -> Result<Vec<(String, PathBuf)>, String> {
    fn visit(
        ctx: &Ctx,
        name: &str,
        seen: &mut HashSet<String>,
        out: &mut Vec<(String, PathBuf)>,
    ) -> Result<(), String> {
        if !seen.insert(name.to_owned()) {
            return Ok(());
        }
        let path = local_skill(ctx, name).ok_or_else(|| name.to_owned())?;
        let text = fs::read_to_string(path.join("SKILL.md")).unwrap_or_default();
        if let Some(parent) = extends_of(&text) {
            visit(ctx, &parent, seen, out)?;
        }
        out.push((name.to_owned(), path));
        Ok(())
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for name in names {
        visit(ctx, name, &mut seen, &mut out)?;
    }
    Ok(out)
}

fn is_handbook_link(ctx: &Ctx, path: &Path) -> bool {
    let Ok(target) = fs::read_link(path) else {
        return false;
    };
    let real = fs::canonicalize(path).unwrap_or_else(|_| target.clone());
    let private = fs::canonicalize(&ctx.private).unwrap_or_else(|_| ctx.private.clone());
    [&real, &target]
        .iter()
        .any(|p| p.starts_with(&ctx.root) || p.starts_with(&private) || p.starts_with(&ctx.private))
}

fn use_skills(ctx: &Ctx, a: &UseArgs) -> anyhow::Result<u8> {
    let Ok(repo) = fs::canonicalize(&a.dir) else {
        eprintln!("missing repo dir: {}", a.dir.display());
        return Ok(exit::USAGE);
    };
    let skills = match resolve_skills(ctx, &a.skills) {
        Ok(s) => s,
        Err(name) => {
            eprintln!("unknown local skill: {name}");
            return Ok(exit::USAGE);
        }
    };
    let mut ok = true;
    for harness in REPO_HARNESSES {
        let base = repo.join(harness);
        for (name, src) in &skills {
            let dst = base.join(name);
            let rel = format!("{harness}/{name}");
            if a.remove {
                if dst.is_symlink() && is_handbook_link(ctx, &dst) {
                    println!("remove {}", dst.display());
                    fs::remove_file(&dst).with_context(|| format!("removing {}", dst.display()))?;
                } else if dst.exists() || dst.is_symlink() {
                    println!("skip non-handbook path {}", dst.display());
                }
                continue;
            }
            if tracked(&repo, &rel) {
                println!("warning: {rel} is git-tracked; skip");
                ok = false;
                continue;
            }
            if dst.exists() && !dst.is_symlink() {
                println!(
                    "warning: {} is a real file or directory; skip",
                    dst.display()
                );
                ok = false;
                continue;
            }
            if dst.is_symlink() {
                fs::remove_file(&dst).with_context(|| format!("removing {}", dst.display()))?;
            }
            fs::create_dir_all(&base).with_context(|| format!("creating {}", base.display()))?;
            let src = fs::canonicalize(src).unwrap_or_else(|_| src.clone());
            symlink(&src, &dst)?;
            println!("link {} -> {}", dst.display(), src.display());
        }
    }
    if !a.remove && !a.no_exclude {
        ok &= ensure_exclude(&repo)?;
    }
    Ok(if ok { exit::OK } else { exit::FINDINGS })
}

fn exclude_path(repo: &Path) -> Option<PathBuf> {
    let out = git(repo, &["rev-parse", "--git-common-dir"]).filter(|o| o.status.success())?;
    let common = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    let common = if common.is_absolute() {
        common
    } else {
        let joined = repo.join(common);
        fs::canonicalize(&joined).unwrap_or(joined)
    };
    Some(common.join("info/exclude"))
}

fn ensure_exclude(repo: &Path) -> anyhow::Result<bool> {
    let Some(path) = exclude_path(repo) else {
        println!("warning: not a git repository: {}", repo.display());
        return Ok(false);
    };
    let old = fs::read_to_string(&path).unwrap_or_default();
    let missing: Vec<&str> = EXCLUDE_PATTERNS
        .into_iter()
        .filter(|p| !old.lines().any(|l| l == *p))
        .collect();
    if missing.is_empty() {
        println!("ok exclude {}", path.display());
        return Ok(true);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("opening {}", path.display()))?;
    write!(file, "\n# handbook-managed\n{}\n", missing.join("\n"))?;
    println!("update exclude {}", path.display());
    Ok(true)
}

fn broken_links(root: &Path) -> Vec<PathBuf> {
    if root.is_symlink() && !root.exists() {
        return vec![root.to_path_buf()];
    }
    if !root.exists() {
        return Vec::new();
    }
    WalkDir::new(root)
        .follow_links(false)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !(e.file_type().is_dir()
                    && matches!(
                        e.file_name().to_str(),
                        Some(".git" | "node_modules" | "target")
                    ))
        })
        .filter_map(Result::ok)
        .filter(|e| e.path_is_symlink() && !e.path().exists())
        .map(walkdir::DirEntry::into_path)
        .collect()
}

fn doctor(home: &Path, a: &DoctorArgs) -> anyhow::Result<u8> {
    let mut roots = vec![
        home.join(".agent-handbook"),
        home.join(".agents/skills"),
        home.join(".claude/skills"),
        home.join(".local/bin"),
    ];
    if let Some(dir) = &a.dir {
        let repo = fs::canonicalize(dir).unwrap_or_else(|_| dir.clone());
        roots.extend(REPO_HARNESSES.iter().map(|h| repo.join(h)));
    }
    let broken: Vec<PathBuf> = roots.iter().flat_map(|r| broken_links(r)).collect();
    for path in &broken {
        println!("broken symlink: {}", path.display());
    }
    println!("doctor: {} broken symlink(s)", broken.len());
    Ok(if broken.is_empty() {
        exit::OK
    } else {
        exit::FINDINGS
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn handbook(dir: &Path) {
        fs::create_dir_all(dir.join("skills/global")).unwrap();
    }

    fn sources(home: &Path) -> RootSources {
        RootSources {
            explicit: None,
            env: None,
            exe: None,
            home: home.to_path_buf(),
            data_dir: home.join("data"),
            cwd: None,
            plugin_dirs: vec![home.join(".claude/plugins")],
        }
    }

    #[test]
    fn extends_only_reads_front_matter() {
        assert_eq!(
            extends_of("---\nname: a\nextends: dev-ts\n---\nbody").as_deref(),
            Some("dev-ts")
        );
        assert_eq!(extends_of("---\nname: a\n---\nextends: dev-ts\n"), None);
        assert_eq!(extends_of("no front matter\nextends: dev-ts\n"), None);
    }

    #[test]
    fn root_prefers_explicit_then_env() {
        let tmp = tempfile::tempdir().unwrap();
        let a = tmp.path().join("a");
        let b = tmp.path().join("b");
        handbook(&a);
        handbook(&b);
        let mut s = sources(tmp.path());
        s.env = Some(b.clone());
        assert_eq!(resolve_root(&s).unwrap(), fs::canonicalize(&b).unwrap());
        s.explicit = Some(a.clone());
        assert_eq!(resolve_root(&s).unwrap(), fs::canonicalize(&a).unwrap());
        s.explicit = Some(tmp.path().join("missing"));
        assert!(resolve_root(&s).is_err());
    }

    #[test]
    fn root_from_executable_inside_repo_target() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("repo");
        handbook(&repo);
        let exe = repo.join("cli/target/release/ap");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, "").unwrap();
        let mut s = sources(tmp.path());
        s.exe = Some(exe);
        assert_eq!(resolve_root(&s).unwrap(), fs::canonicalize(&repo).unwrap());
    }

    #[test]
    fn installed_binary_does_not_misresolve_to_home() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        handbook(&home);
        let exe = home.join(".local/bin/ap");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, "").unwrap();
        let mut s = sources(&home);
        s.exe = Some(exe);
        assert!(
            resolve_root(&s).is_err(),
            "HOME is not a repo root just because it holds skills/global"
        );

        let clone = home.join(".agent-handbook");
        handbook(&clone);
        assert_eq!(resolve_root(&s).unwrap(), fs::canonicalize(&clone).unwrap());
    }

    #[test]
    fn root_from_stamp_then_cwd() {
        let tmp = tempfile::tempdir().unwrap();
        let plugin = tmp.path().join("plugin");
        let cwd = tmp.path().join("cwd");
        handbook(&plugin);
        handbook(&cwd);
        let mut s = sources(tmp.path());
        s.cwd = Some(cwd.clone());
        assert_eq!(resolve_root(&s).unwrap(), fs::canonicalize(&cwd).unwrap());
        fs::create_dir_all(&s.data_dir).unwrap();
        fs::write(
            s.data_dir.join("ap.root"),
            format!("{}\n", plugin.display()),
        )
        .unwrap();
        assert_eq!(
            resolve_root(&s).unwrap(),
            fs::canonicalize(&plugin).unwrap()
        );
    }

    #[test]
    fn link_replaces_symlink_and_respects_force() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        let other = tmp.path().join("other");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&other).unwrap();
        let dst = tmp.path().join("out/dst");
        assert!(link(&src, &dst, false, false).unwrap());
        assert_eq!(
            fs::canonicalize(&dst).unwrap(),
            fs::canonicalize(&src).unwrap()
        );
        assert!(link(&other, &dst, false, false).unwrap());
        assert_eq!(
            fs::canonicalize(&dst).unwrap(),
            fs::canonicalize(&other).unwrap()
        );

        let real = tmp.path().join("real");
        fs::create_dir_all(&real).unwrap();
        assert!(!link(&src, &real, false, false).unwrap());
        assert!(!real.is_symlink());
        assert!(
            link(&src, &real, true, true).unwrap(),
            "dry run reports success"
        );
        assert!(!real.is_symlink(), "dry run changes nothing");
        assert!(link(&src, &real, true, false).unwrap());
        assert!(real.is_symlink());
        let backups = fs::read_dir(tmp.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().starts_with("real.bak."))
            .count();
        assert_eq!(backups, 1);
    }

    #[test]
    fn legacy_links_are_removed_only_when_broken() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let live = tmp.path().join("repo/tools/doc-lint");
        fs::create_dir_all(live.parent().unwrap()).unwrap();
        fs::write(&live, "").unwrap();
        symlink(&live, &bin.join("doc-lint")).unwrap();
        symlink(
            &tmp.path().join("gone/tools/spec-verify"),
            &bin.join("spec-verify"),
        )
        .unwrap();
        symlink(
            &tmp.path().join("gone/elsewhere"),
            &bin.join("commit-check"),
        )
        .unwrap();
        remove_legacy_tool_links(&bin, false).unwrap();
        assert!(bin.join("doc-lint").is_symlink());
        assert!(!bin.join("spec-verify").is_symlink());
        assert!(
            bin.join("commit-check").is_symlink(),
            "not a handbook tools/ link"
        );
    }

    #[test]
    fn home_clone_pointing_into_plugin_cache_is_ignored() {
        let tmp = tempfile::tempdir().unwrap();
        let home = fs::canonicalize(tmp.path()).unwrap();
        let cache = home.join(".claude/plugins/cache/agent-handbook/handbook");
        let old = cache.join("1.0.0");
        let new = cache.join("1.1.0");
        handbook(&old);
        handbook(&new);
        symlink(&old, &home.join(".agent-handbook")).unwrap();
        let s = sources(&home);
        fs::create_dir_all(&s.data_dir).unwrap();
        fs::write(s.data_dir.join("ap.root"), format!("{}\n", new.display())).unwrap();
        assert_eq!(resolve_root(&s).unwrap(), new);
    }

    #[test]
    fn handbook_link_match_is_path_prefix_not_substring() {
        let tmp = tempfile::tempdir().unwrap();
        let base = fs::canonicalize(tmp.path()).unwrap();
        let root = base.join("handbook");
        fs::create_dir_all(root.join("skills/local/dev-ts")).unwrap();
        let foreign = base.join("my-agent-handbook-fork/dev-ts");
        fs::create_dir_all(&foreign).unwrap();
        let ctx = Ctx {
            root: root.clone(),
            home: base.clone(),
            private: base.join(".agent-handbook-private"),
            plugin_dirs: Vec::new(),
        };
        symlink(&root.join("skills/local/dev-ts"), &base.join("ours")).unwrap();
        symlink(&foreign, &base.join("theirs")).unwrap();
        symlink(&root.join("skills/local/gone"), &base.join("broken-ours")).unwrap();
        assert!(is_handbook_link(&ctx, &base.join("ours")));
        assert!(is_handbook_link(&ctx, &base.join("broken-ours")));
        assert!(!is_handbook_link(&ctx, &base.join("theirs")));
    }
}
