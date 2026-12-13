use super::{Receive, ReceiveErr, clean_name, safe_line, signal_code, valid_sha};
use crate::json::{self, J};
use crate::{is_executable, os_from_bytes, path_bytes};
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static TEMP_SEQ: AtomicUsize = AtomicUsize::new(0);

pub(crate) struct TimedOut {
    pub(crate) code: i32,
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr: Vec<u8>,
}

pub(crate) fn base_temp_root() -> PathBuf {
    let raw = match env::var_os("TMPDIR") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => {
            #[cfg(unix)]
            {
                PathBuf::from("/tmp")
            }
            #[cfg(not(unix))]
            {
                env::temp_dir()
            }
        }
    };
    crate::paths::canonical(&raw).unwrap_or_else(|_| crate::paths::plain(&raw).into_owned())
}

fn rand_suffix() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed) as u128;
    let pid = std::process::id() as u128;
    let mut val = nanos ^ (pid << 16) ^ (seq << 32);
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut s = String::with_capacity(6);
    for _ in 0..6 {
        s.push(ALPHABET[(val % 62) as usize] as char);
        val /= 62;
    }
    s
}

pub(crate) fn unique_dir_in(parent: &Path, prefix: &str) -> io::Result<PathBuf> {
    for _ in 0..1000 {
        let candidate = parent.join(format!("{prefix}{}", rand_suffix()));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(crate::paths::canonical(&candidate).unwrap_or(candidate)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "cannot make a unique directory",
    ))
}

pub(crate) fn make_temp_dir(prefix: &str) -> io::Result<PathBuf> {
    unique_dir_in(&base_temp_root(), prefix)
}

#[cfg(unix)]
fn is_git_env_key(key: &OsStr) -> bool {
    let b = key.as_encoded_bytes();
    b.starts_with(b"GIT_")
        && b.len() > 4
        && b[4..]
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

#[cfg(not(unix))]
fn is_git_env_key(key: &OsStr) -> bool {
    let Some(s) = key.to_str() else {
        return false;
    };
    let upper = s.to_ascii_uppercase();
    upper.starts_with("GIT_")
        && upper.len() > 4
        && upper.as_bytes()[4..]
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

#[cfg(unix)]
fn kill_group(child: &mut Child) {
    use std::ffi::c_int;
    unsafe extern "C" {
        fn kill(pid: c_int, sig: c_int) -> c_int;
    }
    const SIGTERM: c_int = 15;
    const SIGKILL: c_int = 9;
    let pid = child.id() as c_int;
    if pid > 0 {
        unsafe {
            kill(-pid, SIGTERM);
        }
        let grace = Instant::now() + Duration::from_millis(150);
        while Instant::now() < grace {
            if let Ok(Some(_)) = child.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        unsafe {
            kill(-pid, SIGKILL);
        }
    } else {
        let _ = child.kill();
    }
}

#[cfg(windows)]
fn kill_group(child: &mut Child) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let pid = child.id().to_string();
    let _ = Command::new("taskkill")
        .args(["/F", "/T", "/PID", &pid])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    let _ = child.kill();
}

pub(crate) fn run_timed_cmd_until(
    mut cmd: Command,
    timeout: Duration,
    cap: Option<Instant>,
    stdin_bytes: Option<&[u8]>,
    tmp_dir: &Path,
    ignore_signals: bool,
) -> Result<TimedOut, ReceiveErr> {
    if cap.is_some_and(|c| Instant::now() >= c) {
        return Ok(TimedOut {
            code: 124,
            stdout: Vec::new(),
            stderr: Vec::new(),
        });
    }
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let in_path = tmp_dir.join(format!("cmd-{seq}.in"));
    let out_path = tmp_dir.join(format!("cmd-{seq}.out"));
    let err_path = tmp_dir.join(format!("cmd-{seq}.err"));
    if let Some(bytes) = stdin_bytes {
        if fs::write(&in_path, bytes).is_err() {
            return Err(ReceiveErr::Stop(2));
        }
        let Ok(file) = fs::File::open(&in_path) else {
            let _ = fs::remove_file(&in_path);
            return Err(ReceiveErr::Stop(2));
        };
        cmd.stdin(Stdio::from(file));
    } else {
        cmd.stdin(Stdio::null());
    }
    let (Ok(out_f), Ok(err_f)) = (fs::File::create(&out_path), fs::File::create(&err_path)) else {
        let _ = fs::remove_file(&in_path);
        let _ = fs::remove_file(&out_path);
        let _ = fs::remove_file(&err_path);
        return Err(ReceiveErr::Stop(2));
    };
    cmd.stdout(Stdio::from(out_f)).stderr(Stdio::from(err_f));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0000_0200);
    }
    let Ok(mut child) = cmd.spawn() else {
        let _ = fs::remove_file(&in_path);
        let _ = fs::remove_file(&out_path);
        let _ = fs::remove_file(&err_path);
        return Ok(TimedOut {
            code: 127,
            stdout: Vec::new(),
            stderr: Vec::new(),
        });
    };
    let mut deadline = Instant::now() + timeout;
    if let Some(cap_at) = cap
        && cap_at < deadline
    {
        deadline = cap_at;
    }
    let code = loop {
        if !ignore_signals && let Some(sig_code) = signal_code() {
            kill_group(&mut child);
            let _ = child.wait();
            let _ = fs::remove_file(&in_path);
            let _ = fs::remove_file(&out_path);
            let _ = fs::remove_file(&err_path);
            return Err(ReceiveErr::Signal(sig_code));
        }
        match child.try_wait() {
            Ok(Some(status)) => break status.code().unwrap_or(1),
            Ok(None) => {}
            Err(_) => {
                kill_group(&mut child);
                let _ = child.wait();
                break 1;
            }
        }
        if Instant::now() >= deadline {
            kill_group(&mut child);
            let _ = child.wait();
            break 124;
        }
        thread::sleep(Duration::from_millis(5));
    };
    let stdout = fs::read(&out_path).unwrap_or_default();
    let stderr = fs::read(&err_path).unwrap_or_default();
    let _ = fs::remove_file(&in_path);
    let _ = fs::remove_file(&out_path);
    let _ = fs::remove_file(&err_path);
    Ok(TimedOut {
        code,
        stdout,
        stderr,
    })
}

pub(crate) fn run_timed_cmd(
    cmd: Command,
    timeout: Duration,
    stdin_bytes: Option<&[u8]>,
    tmp_dir: &Path,
    ignore_signals: bool,
) -> Result<TimedOut, ReceiveErr> {
    run_timed_cmd_until(cmd, timeout, None, stdin_bytes, tmp_dir, ignore_signals)
}

impl Receive {
    pub(crate) fn joined_path(&self) -> OsString {
        env::join_paths(&self.path_dirs).unwrap_or_default()
    }

    pub(crate) fn find_tool(&self, name: &str) -> Option<PathBuf> {
        for dir in &self.path_dirs {
            #[cfg(unix)]
            let candidate = dir.join(name);
            #[cfg(windows)]
            let candidate = dir.join(format!("{name}.exe"));
            if is_executable(&candidate) {
                return std::path::absolute(&candidate)
                    .map(|p| crate::paths::plain(&p).into_owned())
                    .ok();
            }
        }
        None
    }

    fn apply_clean_tool_env(&self, cmd: &mut Command) {
        for (key, _) in env::vars_os() {
            if is_git_env_key(&key) || key == OsStr::new("BLT_DIR") {
                cmd.env_remove(key);
            }
        }
        cmd.env("PATH", self.joined_path())
            .env("GIT_ATTR_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_CONFIG_COUNT", self.git_confs.len().to_string());
        for (i, (k, v)) in self.git_confs.iter().enumerate() {
            cmd.env(format!("GIT_CONFIG_KEY_{i}"), k)
                .env(format!("GIT_CONFIG_VALUE_{i}"), v);
        }
    }

    pub(crate) fn build_tool_cmd(&self, tool: &str, cwd: &Path) -> Result<Command, ReceiveErr> {
        let Some(exe) = self.find_tool(tool) else {
            return Err(self.stop(
                &format!("{tool} is required but not installed"),
                &format!(
                    "install {tool}, then run {} again",
                    String::from_utf8_lossy(&self.retry)
                ),
                None,
            ));
        };
        let mut cmd = Command::new(exe);
        cmd.current_dir(crate::paths::plain(cwd).as_ref());
        self.apply_clean_tool_env(&mut cmd);
        Ok(cmd)
    }

    pub(crate) fn git_run(
        &self,
        dir: &Path,
        args: &[OsString],
        stdin_bytes: Option<&[u8]>,
    ) -> Result<TimedOut, ReceiveErr> {
        let mut cmd = self.build_tool_cmd("git", dir)?;
        cmd.arg("-C")
            .arg(crate::paths::plain(dir).as_ref())
            .args(args);
        run_timed_cmd_until(
            cmd,
            Duration::from_secs(120),
            self.deadline,
            stdin_bytes,
            &self.tmp,
            self.ignore_signals,
        )
    }

    pub(crate) fn git_in_dir(&self, dir: &Path, args: &[OsString]) -> Result<TimedOut, ReceiveErr> {
        let mut cmd = self.build_tool_cmd("git", dir)?;
        cmd.args(args);
        run_timed_cmd_until(
            cmd,
            Duration::from_secs(120),
            self.deadline,
            None,
            &self.tmp,
            self.ignore_signals,
        )
    }

    pub(crate) fn git_status(&self, dir: &Path, args: &[OsString]) -> Result<i32, ReceiveErr> {
        let out = self.git_run(dir, args, None)?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        Ok(out.code)
    }

    pub(crate) fn git_ok(&self, dir: &Path, args: &[OsString]) -> Result<bool, ReceiveErr> {
        Ok(self.git_status(dir, args)? == 0)
    }

    pub(crate) fn git_out(
        &self,
        dir: &Path,
        what: &str,
        args: &[String],
    ) -> Result<String, ReceiveErr> {
        let os_args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let out = self.git_run(dir, &os_args, None)?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!("{what} failed: {}", safe_line(&out.stderr)),
                &format!(
                    "fix the cause, then run {} again",
                    String::from_utf8_lossy(&self.retry)
                ),
                None,
            ));
        }
        let s = String::from_utf8_lossy(&out.stdout);
        Ok(s.trim_end_matches('\n').to_string())
    }

    pub(crate) fn gh_run(
        &self,
        dir: &Path,
        args: &[OsString],
        extra_env: &[(&str, &str)],
    ) -> Result<TimedOut, ReceiveErr> {
        let mut cmd = self.build_tool_cmd("gh", dir)?;
        cmd.args(args);
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        run_timed_cmd_until(
            cmd,
            Duration::from_secs(120),
            self.deadline,
            None,
            &self.tmp,
            self.ignore_signals,
        )
    }

    pub(crate) fn gh_api_raw(&self, endpoint: &str, args: &[&str]) -> Result<TimedOut, ReceiveErr> {
        let mut full = vec![
            OsString::from("api"),
            OsString::from("--hostname"),
            OsString::from(&self.host),
        ];
        full.extend(args.iter().map(OsString::from));
        full.push(OsString::from(endpoint));
        let dir = if self.main.as_os_str().is_empty() {
            env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        } else {
            self.main.clone()
        };
        self.gh_run(&dir, &full, &[])
    }

    pub(crate) fn gh_api(&self, endpoint: &str, args: &[&str]) -> Result<(Vec<u8>, J), ReceiveErr> {
        let out = self.gh_api_raw(endpoint, args)?;
        if out.code == 124 {
            return Err(self.timed_out("gh"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!(
                    "the GitHub API call for {endpoint} failed: {}",
                    safe_line(&out.stderr)
                ),
                &format!(
                    "fix the cause, then run {} again",
                    String::from_utf8_lossy(&self.retry)
                ),
                None,
            ));
        }
        let Some(mut values) = json::stream(&out.stdout) else {
            return Err(self.stop(
                &format!("GitHub returned data that is not JSON for {endpoint}."),
                &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                None,
            ));
        };
        if values.len() != 1 {
            return Err(self.stop(
                &format!("GitHub returned data that is not JSON for {endpoint}."),
                &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                None,
            ));
        }
        Ok((out.stdout, values.remove(0)))
    }

    pub(crate) fn gh_api_paginate(
        &self,
        endpoint: &str,
        args: &[&str],
    ) -> Result<Vec<u8>, ReceiveErr> {
        let mut full = Vec::with_capacity(args.len() + 1);
        full.push("--paginate");
        full.extend_from_slice(args);
        let out = self.gh_api_raw(endpoint, &full)?;
        if out.code == 124 {
            return Err(self.timed_out("gh"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!(
                    "the GitHub API call for {endpoint} failed: {}",
                    safe_line(&out.stderr)
                ),
                &format!(
                    "fix the cause, then run {} again",
                    String::from_utf8_lossy(&self.retry)
                ),
                None,
            ));
        }
        Ok(out.stdout)
    }

    pub(crate) fn gh_api_pages(&self, endpoint: &str, args: &[&str]) -> Result<Vec<J>, ReceiveErr> {
        let raw = self.gh_api_paginate(endpoint, args)?;
        parse_json_pages(&raw).map_err(|kind| {
            let retry = String::from_utf8_lossy(&self.retry);
            if kind == "json" {
                self.stop(
                    &format!("GitHub returned data that is not JSON for {endpoint}."),
                    &format!("run {retry} again"),
                    None,
                )
            } else {
                self.stop(
                    &format!("GitHub returned unexpected data for {endpoint}."),
                    &format!("run {retry} again"),
                    None,
                )
            }
        })
    }

    pub(crate) fn blt_in(
        &self,
        dir: &Path,
        blt_dir: &Path,
        args: &[&str],
    ) -> Result<TimedOut, ReceiveErr> {
        let mut cmd = self.build_tool_cmd("blt", dir)?;
        cmd.env("BLT_DIR", os_from_bytes(&path_bytes(blt_dir)))
            .args(args);
        run_timed_cmd_until(
            cmd,
            Duration::from_secs(120),
            self.deadline,
            None,
            &self.tmp,
            self.ignore_signals,
        )
    }

    pub(crate) fn gh_supports(&self, feature: &str, args: &[&str]) -> Result<bool, ReceiveErr> {
        let mut full: Vec<OsString> = args.iter().map(OsString::from).collect();
        full.push(OsString::from("--help"));
        let out = self.gh_run(
            &self.main,
            &full,
            &[
                ("GH_PAGER", "cat"),
                ("GH_FORCE_TTY", ""),
                ("NO_COLOR", "1"),
                ("LC_ALL", "C"),
            ],
        )?;
        if out.code != 0 {
            return Ok(false);
        }
        let mut merged = out.stdout;
        merged.extend_from_slice(&out.stderr);
        let usage = format!("  gh {feature} ");
        Ok(merged.split(|b| *b == b'\n').any(|line| {
            line.strip_prefix(usage.as_bytes())
                .and_then(|rest| rest.first())
                .is_some_and(|b| matches!(b, b'<' | b'[' | b'{'))
        }))
    }

    pub(crate) fn gh_version(&self) -> Result<String, ReceiveErr> {
        let out = self.gh_run(
            &self.main,
            &[OsString::from("--version")],
            &[("LC_ALL", "C")],
        )?;
        let line = String::from_utf8_lossy(&out.stdout);
        let first = line.lines().next().unwrap_or("");
        if first.is_empty() {
            Ok("gh (version not found)".to_string())
        } else {
            Ok(first.to_string())
        }
    }

    pub(crate) fn require_gh(&self, feature: &str, args: &[&str]) -> Result<(), ReceiveErr> {
        if self.gh_supports(feature, args)? {
            return Ok(());
        }
        let version = self.gh_version()?;
        Err(self.stop(
            &format!("{version} does not support the gh {feature} options that receive needs."),
            &format!(
                "update gh, then run {} again",
                String::from_utf8_lossy(&self.retry)
            ),
            None,
        ))
    }

    pub(crate) fn disable_filters(&mut self, dir: &Path) -> Result<(), ReceiveErr> {
        let out = self.git_run(
            dir,
            &[
                "config".into(),
                "--name-only".into(),
                "--get-regexp".into(),
                "^filter\\..+\\.(clean|smudge|process|required)$".into(),
            ],
            None,
        )?;
        if out.code == 1 {
            return Ok(());
        }
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!("git config failed: {}", safe_line(&out.stderr)),
                &format!(
                    "fix the cause, then run {} again",
                    String::from_utf8_lossy(&self.retry)
                ),
                None,
            ));
        }
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        for key in text.lines() {
            if key.is_empty() {
                continue;
            }
            let Some(rest) = key.strip_prefix("filter.") else {
                continue;
            };
            let Some((name, _)) = rest.rsplit_once('.') else {
                continue;
            };
            if self.filternames.insert(name.to_string()) {
                self.git_conf(&format!("filter.{name}.clean"), "");
                self.git_conf(&format!("filter.{name}.smudge"), "");
                self.git_conf(&format!("filter.{name}.process"), "");
                self.git_conf(&format!("filter.{name}.required"), "false");
            }
        }
        Ok(())
    }

    pub(crate) fn origin_unchanged(&self) -> Result<bool, ReceiveErr> {
        let out = self.git_run(
            &self.main,
            &["config".into(), "--get".into(), "remote.origin.url".into()],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        let now = String::from_utf8_lossy(&out.stdout)
            .trim_end_matches('\n')
            .to_string();
        Ok(out.code == 0 && now == self.origin_url)
    }

    pub(crate) fn check_origin(&self) -> Result<(), ReceiveErr> {
        if !self.origin_unchanged()? {
            return Err(self.stop(
                "the url of origin changed during the run.",
                &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn remote_base(&self) -> Result<String, ReceiveErr> {
        let ref_spec = format!("refs/heads/{}", self.base_name);
        let out = self.git_run(
            &self.main,
            &["ls-remote".into(), "origin".into(), ref_spec.clone().into()],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!("git ls-remote origin failed: {}", safe_line(&out.stderr)),
                &format!(
                    "fix the cause (access to origin), then run {} again",
                    String::from_utf8_lossy(&self.retry)
                ),
                None,
            ));
        }
        let mut sha = None;
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if let Some((s, r)) = line.split_once('\t')
                && r == ref_spec
                && valid_sha(s)
            {
                sha = Some(s.to_string());
            }
        }
        sha.ok_or_else(|| {
            self.stop(
                &format!("origin has no branch {}.", self.base_name),
                &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                None,
            )
        })
    }

    pub(crate) fn safe_ref(&self, ref_name: &str) -> Result<bool, ReceiveErr> {
        if ref_name.is_empty() || ref_name.bytes().any(|b| b < 0x20 || b == 0x7f) {
            return Ok(false);
        }
        self.git_ok(
            &self.main,
            &[
                "check-ref-format".into(),
                format!("refs/heads/{ref_name}").into(),
            ],
        )
    }

    pub(crate) fn local_write(&self, name: &str, content: &[u8]) -> io::Result<()> {
        if name.is_empty()
            || name.starts_with('.')
            || name.contains("..")
            || name.contains('/')
            || name.contains('\\')
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "bad record name",
            ));
        }
        for _ in 0..1000 {
            let tmp = self.local.join(format!(".record.{}", rand_suffix()));
            match OpenOptions::new().write(true).create_new(true).open(&tmp) {
                Ok(mut f) => {
                    if let Err(e) = f.write_all(content).and_then(|()| f.flush()) {
                        drop(f);
                        let _ = fs::remove_file(&tmp);
                        return Err(e);
                    }
                    drop(f);
                    if let Err(e) = fs::rename(&tmp, self.local.join(name)) {
                        let _ = fs::remove_file(&tmp);
                        return Err(e);
                    }
                    return Ok(());
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "cannot make local temp file",
        ))
    }
}

pub(crate) fn exact_clean_name(s: &str) -> bool {
    clean_name(s)
}

pub(crate) fn parse_json_pages(raw: &[u8]) -> Result<Vec<J>, &'static str> {
    let Some(values) = json::stream(raw) else {
        return Err("json");
    };
    if values.is_empty() || !values.iter().all(|v| v.arr().is_some()) {
        return Err("unexpected");
    }
    let mut out = Vec::new();
    for val in values {
        if let J::Arr(items) = val {
            out.extend(items);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{base_temp_root, parse_json_pages};

    #[cfg(unix)]
    #[test]
    fn timeout_kills_process_group_and_cleans_stdio() {
        use super::{make_temp_dir, run_timed_cmd};
        use std::path::PathBuf;
        use std::process::Command;
        use std::time::{Duration, Instant};

        let dir = make_temp_dir("blt-timeout-test-").unwrap();
        let pid_file = dir.join("child.pid");
        let cmd_str = format!("sleep 30 &\necho $! > \"{}\"\nwait", pid_file.display());
        let mut cmd = Command::new("sh");
        cmd.args(["-c", &cmd_str]);
        let start = Instant::now();
        let out = run_timed_cmd(cmd, Duration::from_millis(200), None, &dir, false).unwrap();
        assert_eq!(out.code, 124);
        assert!(start.elapsed() < Duration::from_secs(5));
        let pid_text = std::fs::read_to_string(&pid_file).unwrap();
        let gpid: i32 = pid_text.trim().parse().unwrap();
        unsafe extern "C" {
            fn kill(pid: std::ffi::c_int, sig: std::ffi::c_int) -> std::ffi::c_int;
        }
        std::thread::sleep(Duration::from_millis(50));
        assert_ne!(unsafe { kill(gpid, 0) }, 0, "grandchild should be dead");
        let remaining: Vec<PathBuf> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("cmd-"))
            })
            .collect();
        assert!(remaining.is_empty(), "temp stdio leaked: {remaining:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn temp_root_uses_valid_path() {
        assert!(!base_temp_root().as_os_str().is_empty());
    }

    #[test]
    fn apply_clean_tool_env_sets_git_options_and_find_tool_is_plain() {
        use super::super::{Mode, Receive};
        use super::is_git_env_key;
        use std::ffi::{OsStr, OsString};
        use std::fs::{self, File};
        use std::path::PathBuf;
        use std::process::Command;

        assert!(is_git_env_key(OsStr::new("GIT_DIR")));
        assert!(is_git_env_key(OsStr::new("GIT_CONFIG_PARAMETERS")));
        assert!(!is_git_env_key(OsStr::new("GIT_")));
        assert!(!is_git_env_key(OsStr::new("HOME")));

        let dir = super::make_temp_dir("blt-exec-test-").unwrap();
        let tool_name = if cfg!(windows) { "tool.exe" } else { "tool" };
        let tool_path = dir.join(tool_name);
        File::create(&tool_path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&tool_path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let mut rx = Receive::new(
            b"blt-loop".to_vec(),
            b"blt-loop".to_vec(),
            b"blt-loop receive 7 --audit-only".to_vec(),
            "7".to_string(),
            Mode::AuditOnly,
            vec![dir.clone()],
            dir.clone(),
        );
        rx.git_conf(
            "credential.https://github.com.helper",
            "!gh auth git-credential",
        );
        rx.git_conf("filter.lfs.clean", "");
        let found = rx.find_tool("tool").expect("tool found");
        assert!(found.is_absolute());
        assert_eq!(found, crate::paths::plain(&found).as_ref());
        assert!(!found.to_string_lossy().starts_with(r"\\?\"));

        let mut cmd = Command::new(&found);
        rx.apply_clean_tool_env(&mut cmd);
        let envs: Vec<(OsString, Option<OsString>)> = cmd
            .get_envs()
            .map(|(k, v)| (k.to_os_string(), v.map(OsStr::to_os_string)))
            .collect();
        let get = |k: &str| {
            envs.iter()
                .rev()
                .find(|(ek, _)| ek == OsStr::new(k))
                .map(|(_, ev)| ev.clone())
        };
        assert_eq!(get("GIT_ATTR_NOSYSTEM"), Some(Some(OsString::from("1"))));
        assert_eq!(get("GIT_TERMINAL_PROMPT"), Some(Some(OsString::from("0"))));
        assert_eq!(get("GIT_OPTIONAL_LOCKS"), Some(Some(OsString::from("0"))));
        let expected = [
            ("core.hooksPath", "/dev/null"),
            ("core.fsmonitor", "false"),
            ("submodule.recurse", "false"),
            ("fetch.recurseSubmodules", "false"),
            ("push.recurseSubmodules", "no"),
            ("push.followTags", "false"),
            ("rebase.autoStash", "false"),
            ("merge.autoStash", "false"),
            ("rebase.autoSquash", "false"),
            ("rebase.updateRefs", "false"),
            ("rerere.enabled", "false"),
            ("commit.gpgsign", "false"),
            ("merge.verifySignatures", "false"),
            ("protocol.ext.allow", "never"),
            ("core.attributesFile", "/dev/null"),
            (
                "credential.https://github.com.helper",
                "!gh auth git-credential",
            ),
            ("filter.lfs.clean", ""),
        ];
        assert_eq!(
            get("GIT_CONFIG_COUNT"),
            Some(Some(OsString::from(expected.len().to_string())))
        );
        for (i, (k, v)) in expected.iter().enumerate() {
            assert_eq!(
                get(&format!("GIT_CONFIG_KEY_{i}")),
                Some(Some(OsString::from(k)))
            );
            assert_eq!(
                get(&format!("GIT_CONFIG_VALUE_{i}")),
                Some(Some(OsString::from(v)))
            );
        }
        assert_eq!(get("GIT_CONFIG_KEY_17"), None);
        let _: PathBuf = found;
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_json_pages_rejects_empty_and_non_arrays() {
        assert_eq!(parse_json_pages(b"not-json"), Err("json"));
        assert_eq!(parse_json_pages(b""), Err("unexpected"));
        assert_eq!(parse_json_pages(b"{}"), Err("unexpected"));
        assert_eq!(parse_json_pages(b"[1]{}"), Err("unexpected"));
        assert_eq!(parse_json_pages(b"[1][2]").unwrap().len(), 2);
    }
}
