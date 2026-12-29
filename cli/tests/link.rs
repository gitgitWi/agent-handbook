mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{ap, commit_all, git, git_init, run, write};

struct Fixture {
    _tmp: tempfile::TempDir,
    home: PathBuf,
    root: PathBuf,
}

fn fixture() -> Fixture {
    let tmp = tempfile::tempdir().unwrap();
    let base = fs::canonicalize(tmp.path()).unwrap();
    let home = base.join("home");
    let root = base.join("handbook");
    fs::create_dir_all(&home).unwrap();
    for name in ["planner", "pr-writer"] {
        write(
            &root.join(format!("skills/global/{name}/SKILL.md")),
            "---\nname: x\n---\n",
        );
    }
    write(&root.join("skills/global/not-a-skill/README.md"), "");
    write(
        &root.join("skills/local/dev-ts/SKILL.md"),
        "---\nname: dev-ts\n---\n",
    );
    write(
        &root.join("skills/local/dev-react-web/SKILL.md"),
        "---\nname: dev-react-web\nextends: dev-ts\n---\n",
    );
    Fixture {
        _tmp: tmp,
        home,
        root,
    }
}

impl Fixture {
    fn ap(&self, cwd: &Path) -> std::process::Command {
        let mut cmd = ap(cwd);
        cmd.env("HOME", &self.home);
        cmd
    }

    fn link(&self, args: &[&str]) -> common::Run {
        run(self
            .ap(&self.home)
            .arg("link")
            .arg("--root")
            .arg(&self.root)
            .args(args))
    }
}

fn target_of(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap()
}

#[test]
fn global_links_skills_handbook_and_binary() {
    let f = fixture();
    let r = f.link(&["global"]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    for dir in [".agents/skills", ".claude/skills"] {
        assert_eq!(
            target_of(&f.home.join(dir).join("planner")),
            f.root.join("skills/global/planner")
        );
        assert!(!f.home.join(dir).join("not-a-skill").exists());
    }
    assert!(
        !f.home.join(".codex").exists(),
        "absent harnesses stay absent"
    );
    assert_eq!(target_of(&f.home.join(".agent-handbook")), f.root);
    let bin = f.home.join(".local/bin/ap");
    assert!(bin.is_symlink());
    assert_eq!(target_of(&bin), fs::canonicalize(common::AP).unwrap());

    let again = f.link(&["global"]);
    assert_eq!(again.code, 0);
    assert!(again.stdout.contains("ok symlink"));
    assert!(!again.stdout.contains("\nlink "));
}

#[test]
fn global_harnesses_dry_run_and_force() {
    let f = fixture();
    let r = f.link(&["global", "--dry-run", "--harnesses", "codex,devin"]);
    assert_eq!(r.code, 0);
    assert!(
        r.stdout.lines().all(|l| l.starts_with("DRY ")),
        "{}",
        r.stdout
    );
    assert!(!f.home.join(".agents").exists());

    let r = f.link(&["global", "--harnesses", "codex,devin"]);
    assert_eq!(r.code, 0);
    assert!(f.home.join(".codex/skills/planner").is_symlink());
    assert!(f.home.join(".config/devin/skills/planner").is_symlink());

    let real = f.home.join(".claude/skills/pr-writer");
    fs::remove_file(&real).unwrap();
    fs::create_dir_all(&real).unwrap();
    let r = f.link(&["global"]);
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("is a real file or directory; skip"));
    let r = f.link(&["global", "--force"]);
    assert_eq!(r.code, 0);
    assert!(real.is_symlink());
    assert!(r.stdout.contains("backup "));

    assert_eq!(f.link(&["global", "--harnesses", "vim"]).code, 2);
}

#[test]
fn global_skips_root_that_is_home_clone_and_cleans_legacy_links() {
    let f = fixture();
    let clone = f.home.join(".agent-handbook");
    fs::rename(&f.root, &clone).unwrap();
    let bin = f.home.join(".local/bin");
    fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(clone.join("tools/doc-lint"), bin.join("doc-lint")).unwrap();
    let r = run(f.ap(&f.home).args(["link", "global", "--root"]).arg(&clone));
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(r.stdout.contains(&format!("ok root {}", clone.display())));
    assert!(!bin.join("doc-lint").is_symlink());
    assert!(r.stdout.contains("remove stale link"));
}

#[test]
fn use_links_extends_and_updates_exclude() {
    let f = fixture();
    let repo = f.home.join("repo");
    git_init(&repo);
    let r = run(f
        .ap(&repo)
        .arg("link")
        .arg("--root")
        .arg(&f.root)
        .args(["use", "dev-react-web"]));
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    for h in [".claude/skills", ".agents/skills"] {
        assert_eq!(
            target_of(&repo.join(h).join("dev-ts")),
            f.root.join("skills/local/dev-ts")
        );
        assert!(repo.join(h).join("dev-react-web").is_symlink());
    }
    let exclude = fs::read_to_string(repo.join(".git/info/exclude")).unwrap();
    assert!(exclude.contains("# handbook-managed\n.claude/skills/dev-*\n.agents/skills/dev-*\n"));
    let status = git(&repo, &["status", "--porcelain"]);
    assert!(status.is_empty(), "links are git-excluded: {status}");

    let again = f.link(&["use", "dev-ts", "--dir", repo.to_str().unwrap()]);
    assert!(again.stdout.contains("ok exclude"));

    let r = f.link(&[
        "use",
        "dev-react-web",
        "--dir",
        repo.to_str().unwrap(),
        "--remove",
    ]);
    assert_eq!(r.code, 0);
    assert!(!repo.join(".claude/skills/dev-ts").exists());
    assert_eq!(r.stdout.matches("remove ").count(), 4);
}

#[test]
fn use_refuses_tracked_and_real_paths() {
    let f = fixture();
    let repo = f.home.join("repo");
    git_init(&repo);
    write(&repo.join(".claude/skills/dev-ts/SKILL.md"), "team copy\n");
    commit_all(&repo, "chore: team skill");
    fs::create_dir_all(repo.join(".agents/skills/dev-ts")).unwrap();
    let r = f.link(&[
        "use",
        "dev-ts",
        "--dir",
        repo.to_str().unwrap(),
        "--no-exclude",
    ]);
    assert_eq!(r.code, 1);
    assert!(
        r.stdout
            .contains("warning: .claude/skills/dev-ts is git-tracked; skip")
    );
    assert!(r.stdout.contains("is a real file or directory; skip"));
    assert!(
        !repo.join(".git/info/exclude").exists()
            || !fs::read_to_string(repo.join(".git/info/exclude"))
                .unwrap()
                .contains("handbook-managed")
    );

    let r = f.link(&["use", "dev-ts", "--dir", repo.to_str().unwrap(), "--remove"]);
    assert!(r.stdout.contains("skip non-handbook path"));
    assert!(repo.join(".claude/skills/dev-ts/SKILL.md").exists());
}

#[test]
fn use_usage_errors() {
    let f = fixture();
    let r = f.link(&["use", "dev-nope", "--dir", f.home.to_str().unwrap()]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("unknown local skill: dev-nope"));
    assert_eq!(
        f.link(&["use", "dev-ts", "--dir", "/nonexistent/repo"])
            .code,
        2
    );
    assert_eq!(f.link(&["use"]).code, 2);
    let r = f.link(&["use", "dev-ts", "--dir", f.home.to_str().unwrap()]);
    assert_eq!(r.code, 1, "not a git repository is a warning");
    assert!(r.stdout.contains("warning: not a git repository"));
}

#[test]
fn doctor_reports_broken_links() {
    let f = fixture();
    let clean = run(f.ap(&f.home).args(["link", "doctor"]));
    assert_eq!(clean.code, 0);
    assert_eq!(clean.stdout.trim(), "doctor: 0 broken symlink(s)");

    let skills = f.home.join(".claude/skills");
    fs::create_dir_all(&skills).unwrap();
    std::os::unix::fs::symlink(f.home.join("gone"), skills.join("gone")).unwrap();
    let repo = f.home.join("repo");
    fs::create_dir_all(repo.join(".agents/skills")).unwrap();
    std::os::unix::fs::symlink(f.home.join("gone2"), repo.join(".agents/skills/dev-x")).unwrap();
    let r = run(f.ap(&f.home).args(["link", "doctor", "--dir"]).arg(&repo));
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains(&format!(
        "broken symlink: {}",
        skills.join("gone").display()
    )));
    assert!(r.stdout.contains("dev-x"));
    assert!(r.stdout.contains("doctor: 2 broken symlink(s)"));
}

#[test]
fn root_resolution_from_env_and_failure() {
    let f = fixture();
    let repo = f.home.join("repo");
    git_init(&repo);
    let r = run(f
        .ap(&repo)
        .env("AGENT_PLAYBOOK_ROOT", &f.root)
        .args(["link", "use", "dev-ts"]));
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let r = run(f
        .ap(&repo)
        .env("AGENT_PLAYBOOK_ROOT", &repo)
        .args(["link", "use", "dev-ts"]));
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("AGENT_PLAYBOOK_ROOT"));
    let r = run(f.ap(&repo).args(["link", "use", "dev-ts"]));
    let in_repo_build = fs::canonicalize(common::AP)
        .unwrap()
        .components()
        .any(|c| c.as_os_str() == "cli");
    if !in_repo_build {
        assert_eq!(r.code, 2);
    }
}

#[test]
fn global_from_plugin_cache_root_skips_home_clone_and_claude() {
    let f = fixture();
    let cached = f
        .home
        .join(".claude/plugins/cache/agent-handbook/handbook/1.1.0");
    fs::create_dir_all(cached.parent().unwrap()).unwrap();
    fs::rename(&f.root, &cached).unwrap();
    let r = run(f
        .ap(&f.home)
        .args(["link", "global", "--root"])
        .arg(&cached));
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(!f.home.join(".agent-handbook").exists());
    assert!(!f.home.join(".claude/skills").exists());
    assert!(f.home.join(".agents/skills/planner").is_symlink());
    assert!(r.stdout.contains("is a plugin cache directory"));
}

#[test]
fn global_no_claude_skips_claude_skills() {
    let f = fixture();
    let r = f.link(&["global", "--no-claude"]);
    assert_eq!(r.code, 0);
    assert!(!f.home.join(".claude/skills").exists());
    assert!(f.home.join(".agents/skills/planner").is_symlink());
}
