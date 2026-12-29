#![allow(
    dead_code,
    reason = "each integration test crate uses a different subset"
)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test fixtures fail loudly on setup errors"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub const AP: &str = env!("CARGO_BIN_EXE_ap");

/// Environment variables that would leak the developer's setup into a test.
const SCRUBBED: [&str; 7] = [
    "AGENT_PLAYBOOK_ROOT",
    "XDG_DATA_HOME",
    "TLA_TS",
    "TLA2TOOLS",
    "JAVA",
    "GIT_DIR",
    "GIT_WORK_TREE",
];

pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl From<Output> for Run {
    fn from(o: Output) -> Self {
        Self {
            code: o.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        }
    }
}

pub fn ap(cwd: &Path) -> Command {
    let mut cmd = Command::new(AP);
    cmd.current_dir(cwd);
    for key in SCRUBBED {
        cmd.env_remove(key);
    }
    isolate_git(&mut cmd);
    cmd
}

pub fn run(cmd: &mut Command) -> Run {
    cmd.output().expect("spawn ap").into()
}

fn isolate_git(cmd: &mut Command) {
    cmd.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid");
}

pub fn git(repo: &Path, args: &[&str]) -> String {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo).args(args);
    isolate_git(&mut cmd);
    let out = cmd.output().expect("spawn git");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub fn git_init(repo: &Path) {
    fs::create_dir_all(repo).unwrap();
    git(repo, &["init", "-q", "-b", "main"]);
    git(repo, &["config", "commit.gpgsign", "false"]);
}

pub fn commit_all(repo: &Path, message: &str) {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "--allow-empty", "-m", message]);
}

pub fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, text).unwrap();
}

/// Write an executable shell script.
pub fn script(path: &Path, body: &str) -> PathBuf {
    write(path, &format!("#!/bin/sh\n{body}\n"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    path.to_path_buf()
}

/// A PATH holding only `bin` plus the system directories needed by sh scripts.
pub fn path_with(bin: &Path) -> String {
    format!("{}:/usr/bin:/bin", bin.display())
}
