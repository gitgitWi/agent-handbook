use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use regex::Regex;

/// Compile a pattern that is a string literal in this crate.
#[expect(
    clippy::expect_used,
    reason = "only called with literal patterns; every pattern is exercised by unit tests"
)]
pub(crate) fn literal_regex(pattern: &'static str) -> Regex {
    Regex::new(pattern).expect("literal regex must compile")
}

/// First `max` characters of `text`, counted in Unicode scalar values.
pub(crate) fn clip(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Find an executable by name on `PATH`, or check a path that contains a separator.
pub(crate) fn which(name: impl AsRef<OsStr>) -> Option<PathBuf> {
    let name = name.as_ref();
    let candidate = Path::new(name);
    if candidate.components().count() > 1 {
        return is_executable(candidate).then(|| candidate.to_path_buf());
    }
    env::split_paths(&env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|path| is_executable(path))
}

pub(crate) fn is_executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// A temporary directory removed on drop unless `keep` is set.
#[derive(Debug)]
pub(crate) struct TempDir {
    path: PathBuf,
    keep: bool,
}

impl TempDir {
    pub(crate) fn new(prefix: &str) -> io::Result<Self> {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let base = env::temp_dir();
        loop {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = base.join(format!("{prefix}-{}-{nanos}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path, keep: false }),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        }
    }

    pub(crate) fn keep(&mut self) {
        self.keep = true;
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

/// Outcome of waiting on a child process with a deadline.
#[derive(Debug)]
pub(crate) enum Waited {
    Exited(ExitStatus),
    TimedOut,
}

/// Put a command in its own process group so a timeout can stop its whole tree.
pub(crate) fn own_process_group(cmd: &mut Command) -> &mut Command {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd
}

/// Poll `child` until it exits or `timeout` elapses; on timeout, kill its process group.
pub(crate) fn wait_with_timeout(child: &mut Child, timeout: Duration) -> io::Result<Waited> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Waited::Exited(status));
        }
        if Instant::now() >= deadline {
            kill_tree(child);
            let _ = child.wait();
            return Ok(Waited::TimedOut);
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn kill_tree(child: &mut Child) {
    #[cfg(unix)]
    {
        let group = format!("-{}", child.id());
        let _ = Command::new("kill")
            .args(["-KILL", "--", &group])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    let _ = child.kill();
}

/// Run an `npx -y <package>` command prefix once with `--version`, so parallel jobs share a
/// warm npm cache instead of racing to install the same package. No-op for other programs.
pub(crate) fn warm_npx(prefix: &[OsString], timeout: Duration) {
    let Some((program, rest)) = prefix.split_first() else {
        return;
    };
    if Path::new(program).file_name() != Some(OsStr::new("npx")) {
        return;
    }
    let mut cmd = Command::new(program);
    cmd.args(rest)
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    if let Ok(mut child) = own_process_group(&mut cmd).spawn() {
        let _ = wait_with_timeout(&mut child, timeout);
    }
}

/// UTC timestamp as `YYYYmmddHHMMSS`, used for backup suffixes.
pub(crate) fn utc_stamp(now: SystemTime) -> String {
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rem = secs % 86_400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}{m:02}{d:02}{:02}{:02}{:02}",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Days since 1970-01-01 to a proleptic Gregorian date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let month = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_counts_characters_not_bytes() {
        assert_eq!(clip("가나다라", 2), "가나");
        assert_eq!(clip("ab", 5), "ab");
    }

    #[test]
    fn utc_stamp_formats_known_instants() {
        assert_eq!(utc_stamp(UNIX_EPOCH), "19700101000000");
        let t = UNIX_EPOCH + Duration::from_secs(1_709_210_096);
        assert_eq!(utc_stamp(t), "20240229123456");
    }

    #[test]
    fn temp_dir_is_removed_unless_kept() {
        let dir = TempDir::new("ap-test").unwrap();
        let path = dir.path().to_path_buf();
        assert!(path.is_dir());
        drop(dir);
        assert!(!path.exists());

        let mut kept = TempDir::new("ap-test").unwrap();
        kept.keep();
        let path = kept.path().to_path_buf();
        drop(kept);
        assert!(path.is_dir());
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn which_finds_sh_and_rejects_missing() {
        assert!(which("sh").is_some());
        assert!(which("definitely-not-a-real-binary-ap").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn warm_npx_runs_only_for_npx() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new("ap-warm").unwrap();
        let log = dir.path().join("log");
        let body = format!("#!/bin/sh\necho \"$0 $*\" >> '{}'\n", log.display());
        for name in ["npx", "mmdc"] {
            let path = dir.path().join(name);
            fs::write(&path, &body).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let npx = vec![
            dir.path().join("npx").into_os_string(),
            "-y".into(),
            "pkg@1".into(),
        ];
        warm_npx(&npx, Duration::from_secs(5));
        warm_npx(
            &[dir.path().join("mmdc").into_os_string()],
            Duration::from_secs(5),
        );
        let logged = fs::read_to_string(&log).unwrap();
        assert_eq!(logged.lines().count(), 1);
        assert!(logged.trim_end().ends_with("npx -y pkg@1 --version"));
    }

    #[cfg(unix)]
    #[test]
    fn wait_with_timeout_kills_hung_process() {
        let mut cmd = Command::new("sleep");
        cmd.arg("30");
        let mut child = own_process_group(&mut cmd).spawn().unwrap();
        let start = Instant::now();
        let waited = wait_with_timeout(&mut child, Duration::from_millis(200)).unwrap();
        assert!(matches!(waited, Waited::TimedOut));
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}
