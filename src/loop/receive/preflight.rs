use super::exec::{self, exact_clean_name, run_timed_cmd};
use super::{Receive, ReceiveErr, parse_url, safe_line, valid_key, valid_sha};
use crate::json::J;
use crate::session_state::pid_running;
use crate::{os_from_bytes, path_bytes, quote};
use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub(crate) fn check_whole_id(val: Option<&J>) -> Option<String> {
    let J::Num(raw) = val? else {
        return None;
    };
    let n = raw.parse::<f64>().ok()?;
    if n <= 0.0 || n != n.floor() || n > 9_007_199_254_740_991.0 {
        return None;
    }
    Some(format!("{}", n as u64))
}

pub(super) fn path_same_or_inside(path: &Path, base: &Path) -> bool {
    path == base || path.strip_prefix(base).is_ok()
}

fn state_home(rx: &Receive) -> Result<PathBuf, ReceiveErr> {
    if let Some(val) = env::var_os("XDG_STATE_HOME")
        && !val.is_empty()
    {
        return Ok(PathBuf::from(val));
    }
    if let Some(home) = env::var_os("HOME")
        && !home.is_empty()
    {
        return Ok(PathBuf::from(home).join(".local/state"));
    }
    Err(rx.stop("HOME is not set.", "set HOME, then run receive again", None))
}

fn z_split(data: &[u8]) -> Vec<&[u8]> {
    let mut parts: Vec<&[u8]> = data.split(|b| *b == 0).collect();
    if parts.last() == Some(&b"".as_slice()) {
        parts.pop();
    }
    parts
}

pub(crate) fn path_issue_key(path: &[u8]) -> Option<String> {
    let s = std::str::from_utf8(path).ok()?;
    let key = if let Some(rest) = s
        .strip_prefix(".blt/open/")
        .or_else(|| s.strip_prefix(".blt/closed/"))
    {
        rest.strip_suffix(".md").filter(|k| !k.contains('/'))?
    } else {
        let rest = s.strip_prefix(".blt/docs/")?;
        rest.split('/').next()?
    };
    valid_key(key).then(|| key.to_string())
}

pub(crate) fn paths_overlap(a: &[u8], b: &[u8]) -> bool {
    let b = b.strip_suffix(b"/").unwrap_or(b);
    if a == b {
        return true;
    }
    if let Some(rest) = a.strip_prefix(b)
        && rest.starts_with(b"/")
    {
        return true;
    }
    if let Some(rest) = b.strip_prefix(a)
        && rest.starts_with(b"/")
    {
        return true;
    }
    false
}

pub(crate) fn path_inside_root(path: &[u8], root: &[u8]) -> bool {
    let root = root.strip_suffix(b"/").unwrap_or(root);
    path.len() > root.len() && path.starts_with(root) && path[root.len()] == b'/'
}

fn value_of(path: &Path, key: &str) -> String {
    let Ok(bytes) = fs::read(path) else {
        return String::new();
    };
    let prefix = format!("{key}=");
    let text = String::from_utf8_lossy(&bytes);
    text.lines()
        .filter_map(|line| line.strip_prefix(&prefix))
        .next_back()
        .unwrap_or("")
        .to_string()
}

fn check_cntrl(s: &str) -> bool {
    s.bytes().any(|b| b < 0x20 || b == 0x7f)
}

impl Receive {
    pub(crate) fn is_nested_checkout_root(&self, rel: &[u8]) -> Result<bool, ReceiveErr> {
        let rel = rel.strip_suffix(b"/").unwrap_or(rel);
        if rel.is_empty() {
            return Ok(false);
        }
        let root_path = self.main.join(os_from_bytes(rel));
        let meta = match fs::symlink_metadata(&root_path) {
            Ok(meta) => meta,
            Err(_) => return Ok(false),
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Ok(false);
        }
        if fs::symlink_metadata(root_path.join(".git")).is_err() {
            return Ok(false);
        }
        let Ok(canon_root) = crate::paths::canonical(&root_path) else {
            return Ok(false);
        };
        let out = self.git_run(
            &root_path,
            &[
                OsString::from("rev-parse"),
                OsString::from("--show-toplevel"),
            ],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Ok(false);
        }
        let top_text = String::from_utf8_lossy(&out.stdout);
        let top_line = top_text.trim_end_matches('\n').trim_end_matches('\r');
        let Ok(top_canon) = crate::paths::canonical(Path::new(top_line)) else {
            return Ok(false);
        };
        if top_canon != canon_root {
            return Ok(false);
        }
        let head = self.git_run(
            &root_path,
            &[
                OsString::from("rev-parse"),
                OsString::from("--verify"),
                OsString::from("-q"),
                OsString::from("HEAD^{commit}"),
            ],
            None,
        )?;
        if head.code == 124 {
            return Err(self.timed_out("git"));
        }
        Ok(head.code == 0 && !head.stdout.iter().all(u8::is_ascii_whitespace))
    }

    fn acquire_hold(&mut self) -> Result<(), ReceiveErr> {
        let billet = self.main.join(".blt");
        let command = String::from_utf8_lossy(&self.retry).into_owned();
        match billet::hold::acquire(&billet, &command) {
            Ok(guard) => {
                self.hold = Some(guard);
                Ok(())
            }
            Err(e) => {
                let retry = String::from_utf8_lossy(&self.retry);
                Err(self.stop_bytes(
                    format!(
                        "cannot make the number hold file in {}: {e}",
                        String::from_utf8_lossy(&path_bytes(&billet))
                    )
                    .as_bytes(),
                    format!("fix the cause, then run {retry} again").as_bytes(),
                    None,
                ))
            }
        }
    }

    pub(crate) fn preflight(&mut self) -> Result<(), ReceiveErr> {
        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        for tool in ["git", "blt", "gh"] {
            if self.find_tool(tool).is_some() {
                continue;
            }
            if tool == "gh" {
                return Err(self.stop(
                    "gh is required but not installed",
                    "install gh: https://cli.github.com/",
                    None,
                ));
            }
            return Err(self.stop(
                &format!("{tool} is required but not installed"),
                &format!("install {tool}, then run {retry} again"),
                None,
            ));
        }
        let top = self.git_out(
            &cwd,
            "git rev-parse --show-toplevel",
            &["rev-parse".into(), "--show-toplevel".into()],
        )?;
        self.main = crate::paths::canonical(Path::new(&top)).map_err(|_| ReceiveErr::Stop(2))?;
        let main_dir = self.main.clone();
        let gd = self.git_out(
            &main_dir,
            "git rev-parse --git-dir",
            &["rev-parse".into(), "--git-dir".into()],
        )?;
        let gd = crate::paths::canonical(main_dir.join(&gd)).map_err(|_| ReceiveErr::Stop(2))?;
        let common = self.git_out(
            &main_dir,
            "git rev-parse --git-common-dir",
            &["rev-parse".into(), "--git-common-dir".into()],
        )?;
        self.common =
            crate::paths::canonical(main_dir.join(&common)).map_err(|_| ReceiveErr::Stop(2))?;
        if gd != self.common {
            return Err(self.stop(
                "receive runs in the main checkout, not in a linked worktree.",
                &format!("cd to the main checkout, then run {retry} again"),
                None,
            ));
        }
        self.acquire_hold()?;
        let url_out = self.git_run(
            &main_dir,
            &["config".into(), "--get".into(), "remote.origin.url".into()],
            None,
        )?;
        if url_out.code != 0 {
            return Err(self.stop(
                "there is no remote origin.",
                &format!("point origin at the upstream repository, then run {retry} again"),
                None,
            ));
        }
        self.origin_url = String::from_utf8_lossy(&url_out.stdout)
            .trim_end_matches('\n')
            .to_string();
        let Some((host, repo)) = parse_url(&self.origin_url) else {
            return Err(self.stop(
                "origin is not a GitHub URL that receive can use.",
                "use https://HOST/OWNER/REPO, git@HOST:OWNER/REPO or ssh://git@HOST/OWNER/REPO as the url of origin",
                None,
            ));
        };
        self.host = host;
        self.repo = repo;
        self.require_gh(
            "auth status",
            &["auth", "status", "--hostname", "github.com"],
        )?;
        self.require_gh("auth git-credential", &["auth", "git-credential"])?;
        self.require_gh(
            "api",
            &[
                "api",
                "--hostname",
                "github.com",
                "--paginate",
                "--method",
                "GET",
                "-f",
                "key=value",
                "-F",
                "number=1",
            ],
        )?;
        self.require_gh(
            "pr checkout",
            &["pr", "checkout", "--repo", "owner/repo", "--detach"],
        )?;
        self.require_gh(
            "pr comment",
            &["pr", "comment", "--repo", "owner/repo", "--body", "text"],
        )?;
        self.require_gh(
            "pr merge",
            &[
                "pr",
                "merge",
                "--repo",
                "owner/repo",
                "--rebase",
                "--match-head-commit",
                "sha",
            ],
        )?;
        let auth = self.gh_run(
            &main_dir,
            &[
                "auth".into(),
                "status".into(),
                "--hostname".into(),
                self.host.clone().into(),
            ],
            &[],
        )?;
        if auth.code == 124 {
            return Err(self.timed_out("gh"));
        }
        if auth.code != 0 {
            return Err(self.stop(
                &format!("gh is not logged in on {}.", self.host),
                "gh auth login",
                None,
            ));
        }
        let host = self.host.clone();
        self.git_conf(
            &format!("credential.https://{host}.helper"),
            "!gh auth git-credential",
        );
        let heads = self.git_run(
            &main_dir,
            &[
                "ls-remote".into(),
                "--symref".into(),
                "origin".into(),
                "HEAD".into(),
            ],
            None,
        )?;
        if heads.code == 124 {
            return Err(self.timed_out("git"));
        }
        if heads.code != 0 {
            return Err(self.stop(
                &format!("git ls-remote origin failed: {}", safe_line(&heads.stderr)),
                &format!("fix the cause (access to origin), then run {retry} again"),
                None,
            ));
        }
        let mut base_ref = String::new();
        let mut tip = String::new();
        for line in String::from_utf8_lossy(&heads.stdout).lines() {
            if let Some((f1, f2)) = line.split_once('\t')
                && f2 == "HEAD"
            {
                if let Some(name) = f1.strip_prefix("ref: refs/heads/") {
                    base_ref = name.to_string();
                } else {
                    tip = f1.to_string();
                }
            }
        }
        if !self.safe_ref(&base_ref)? || !valid_sha(&tip) {
            return Err(self.stop(
                "cannot tell the default branch of origin.",
                &format!("check the remote origin, then run {retry} again"),
                None,
            ));
        }
        self.base_name = base_ref;
        let branch = self.git_out(
            &main_dir,
            "git symbolic-ref HEAD",
            &[
                "symbolic-ref".into(),
                "-q".into(),
                "--short".into(),
                "HEAD".into(),
            ],
        )?;
        if branch != self.base_name {
            return Err(self.stop(
                &format!(
                    "receive runs on {}, the default branch of origin; this checkout is on {branch}.",
                    self.base_name
                ),
                &format!(
                    "git switch {}, then run {retry} again",
                    String::from_utf8_lossy(&quote(self.base_name.as_bytes(), false))
                ),
                None,
            ));
        }
        self.disable_filters(&main_dir)?;
        self.check_main_operation()?;
        self.check_main_changes(None, None)?;
        self.check_main_sessions()?;
        if let Some(fpid) = self.fork_tool_pid() {
            return Err(self.stop(
                &format!("a fork tool runs in this repository (process {fpid}); the base must not move under it."),
                &format!("wait for it, then run {retry} again"),
                None,
            ));
        }
        let lock = self.common.join("blt-loop-receive.lock");
        let mut create_lock = true;
        if lock.is_dir() {
            let pid_file = lock.join(".pid");
            let stale = fs::symlink_metadata(&pid_file)
                .is_ok_and(|m| m.file_type().is_file() && !m.file_type().is_symlink())
                && fs::read(&pid_file).is_ok_and(|data| {
                    let pid = data.split(|b| *b == b'\n').next().unwrap_or(&[]);
                    let pid = pid.strip_suffix(b"\r").unwrap_or(pid);
                    !pid.is_empty() && pid.iter().all(u8::is_ascii_digit) && !pid_running(pid)
                })
                && fs::read_dir(&lock).is_ok_and(|entries| {
                    entries.flatten().all(|entry| entry.file_name() == ".pid")
                });
            if stale {
                let _ = fs::remove_dir_all(&lock);
            } else {
                create_lock = false;
            }
        }
        if create_lock {
            match fs::create_dir(&lock) {
                Ok(()) => {}
                Err(_) if lock.is_dir() => {
                    return Err(self.stop(
                        "another blt-loop receive runs in this repository.",
                        &format!("wait for it, then run {retry} again"),
                        None,
                    ));
                }
                Err(_) => {
                    return Err(self.stop_bytes(
                        format!(
                            "cannot make the lock {}",
                            String::from_utf8_lossy(&path_bytes(&lock))
                        )
                        .as_bytes(),
                        format!("fix the cause, then run {retry} again").as_bytes(),
                        None,
                    ));
                }
            }
            if fs::write(lock.join(".pid"), std::process::id().to_string()).is_err() {
                let _ = fs::remove_dir_all(&lock);
                return Err(self.stop_bytes(
                    format!(
                        "cannot make the lock {}",
                        String::from_utf8_lossy(&path_bytes(&lock))
                    )
                    .as_bytes(),
                    format!("fix the cause, then run {retry} again").as_bytes(),
                    None,
                ));
            }
            self.lock = Some(lock);
        } else {
            return Err(self.stop(
                "another blt-loop receive runs in this repository.",
                &format!("wait for it, then run {retry} again"),
                None,
            ));
        }
        self.cleanup_stale_worktrees()?;
        let fetch = self.git_run(
            &main_dir,
            &[
                "fetch".into(),
                "--no-tags".into(),
                "--no-recurse-submodules".into(),
                "origin".into(),
                format!("refs/heads/{}", self.base_name).into(),
            ],
            None,
        )?;
        if fetch.code == 124 {
            return Err(self.timed_out("git"));
        }
        if fetch.code != 0 {
            return Err(self.stop(
                &format!("git fetch origin failed: {}", safe_line(&fetch.stderr)),
                &format!("fix the cause (access to origin), then run {retry} again"),
                None,
            ));
        }
        let fetched = self.git_out(
            &main_dir,
            "git rev-parse FETCH_HEAD",
            &["rev-parse".into(), "FETCH_HEAD".into()],
        )?;
        if fetched != tip {
            return Err(self.stop(
                &format!(
                    "{} on origin moved while receive looked at it.",
                    self.base_name
                ),
                &format!("run {retry} again"),
                None,
            ));
        }
        self.base = fetched;
        self.main_tip = self.git_out(
            &main_dir,
            "git rev-parse HEAD",
            &["rev-parse".into(), "HEAD".into()],
        )?;
        if !self.git_ok(
            &main_dir,
            &[
                "merge-base".into(),
                "--is-ancestor".into(),
                self.main_tip.clone().into(),
                self.base.clone().into(),
            ],
        )? {
            return Err(self.stop(
                &format!(
                    "{} has commits that are not on origin, or it diverged from it.",
                    self.base_name
                ),
                &format!("bring the checkout in line with origin, then run {retry} again"),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn check_main_operation(&self) -> Result<(), ReceiveErr> {
        let op = if self.common.join("MERGE_HEAD").exists() {
            "merge"
        } else if self.common.join("CHERRY_PICK_HEAD").exists() {
            "cherry-pick"
        } else if self.common.join("REVERT_HEAD").exists() {
            "revert"
        } else if self.common.join("sequencer/todo").exists() {
            let todo = fs::read(self.common.join("sequencer/todo")).unwrap_or_default();
            let first_word = todo
                .split(|b| *b == b'\n')
                .next()
                .unwrap_or(&[])
                .split(|b| *b == b' ')
                .next()
                .unwrap_or(&[]);
            match first_word {
                b"pick" => "cherry-pick",
                b"revert" => "revert",
                _ => "cherry-pick or revert",
            }
        } else if self.common.join("rebase-apply/applying").exists() {
            "git am"
        } else {
            return Ok(());
        };
        if self.merged {
            let mut next = format!("finish or stop the local {op}, then ").into_bytes();
            next.extend_from_slice(&self.ff_line());
            return Err(self.ff_stop(&format!("a local {op} is in progress."), Some(&next)));
        }
        let retry = String::from_utf8_lossy(&self.retry);
        Err(self.stop(
            &format!("a local {op} is in progress."),
            &format!("finish or stop the local {op}, then run {retry} again"),
            None,
        ))
    }

    pub(crate) fn show_local_issue(&self, dir: &Path, key: &str) -> Result<bool, ReceiveErr> {
        let out = self.blt_in(dir, &dir.join(".blt"), &["show", key, "--json"])?;
        if out.code != 0 {
            return Ok(false);
        }
        let Some(vals) = crate::json::stream(&out.stdout) else {
            return Ok(false);
        };
        Ok(vals.len() == 1 && vals[0].get("key").is_some_and(|k| k.is(key)))
    }

    fn check_issue_blob(&self, rel: &str, blob: &str) -> Result<bool, ReceiveErr> {
        let dir = exec::unique_dir_in(&self.tmp, "issue.").map_err(|_| ReceiveErr::Stop(2))?;
        let Some((parent, _)) = rel.rsplit_once('/') else {
            return Ok(false);
        };
        if fs::create_dir_all(dir.join(parent)).is_err()
            || fs::write(dir.join(".blt/memory.md"), b"").is_err()
            || fs::write(dir.join(".blt/config.json"), b"{\"prefix\":\"B\"}\n").is_err()
        {
            return Ok(false);
        }
        let out = self.git_run(
            &self.main,
            &["cat-file".into(), "blob".into(), blob.into()],
            None,
        )?;
        if out.code != 0 || fs::write(dir.join(rel), &out.stdout).is_err() {
            return Ok(false);
        }
        let key = rel
            .rsplit('/')
            .next()
            .unwrap_or("")
            .strip_suffix(".md")
            .unwrap_or("");
        self.show_local_issue(&dir, key)
    }

    fn check_staged_issue(&self, rel: &str) -> Result<bool, ReceiveErr> {
        let out = self.git_run(
            &self.main,
            &["ls-files".into(), "--stage".into(), "--".into(), rel.into()],
            None,
        )?;
        if out.code != 0 {
            return Ok(false);
        }
        let line = String::from_utf8_lossy(&out.stdout);
        if !(line.starts_with("100644 ") || line.starts_with("100755 ")) {
            return Ok(false);
        }
        let Some(blob) = line.split_whitespace().nth(1) else {
            return Ok(false);
        };
        self.check_issue_blob(rel, blob)
    }

    fn check_deleted_issue(&self, rel: &str) -> Result<bool, ReceiveErr> {
        let out = self.git_run(
            &self.main,
            &["ls-tree".into(), "HEAD".into(), "--".into(), rel.into()],
            None,
        )?;
        if out.code != 0 {
            return Ok(false);
        }
        let line = String::from_utf8_lossy(&out.stdout);
        let rest = line
            .strip_prefix("100644 blob ")
            .or_else(|| line.strip_prefix("100755 blob "));
        let Some(rest) = rest else {
            return Ok(false);
        };
        let blob = rest.split_whitespace().next().unwrap_or("");
        self.check_issue_blob(rel, blob)
    }

    fn main_changes_stop(&self, ff: bool) -> ReceiveErr {
        let msg = format!("{} has changes that are not committed.", self.base_name);
        if ff {
            let mut next = b"commit or stash them, then ".to_vec();
            next.extend_from_slice(&self.ff_line());
            return self.ff_stop(&msg, Some(&next));
        }
        let retry = String::from_utf8_lossy(&self.retry);
        self.stop(
            &msg,
            &format!("commit or stash them, then run {retry} again"),
            None,
        )
    }

    pub(crate) fn check_main_changes(
        &self,
        pr_range: Option<(&str, &str)>,
        main_range: Option<(&str, &str)>,
    ) -> Result<(), ReceiveErr> {
        self.check_main_changes_with(pr_range, main_range, false)
    }

    pub(crate) fn check_main_changes_with(
        &self,
        pr_range: Option<(&str, &str)>,
        main_range: Option<(&str, &str)>,
        ff: bool,
    ) -> Result<(), ReceiveErr> {
        let stop_msg = |what: &str| -> ReceiveErr {
            if ff {
                let mut next = b"commit or stash them, then ".to_vec();
                next.extend_from_slice(&self.ff_line());
                self.ff_stop(what, Some(&next))
            } else {
                self.stop(
                    what,
                    &format!(
                        "commit or stash them, then run {} again",
                        String::from_utf8_lossy(&self.retry)
                    ),
                    None,
                )
            }
        };
        let status_out = self.git_run(
            &self.main,
            &[
                "status".into(),
                "--porcelain=v1".into(),
                "-z".into(),
                "--untracked-files=all".into(),
                "--no-renames".into(),
                "--ignore-submodules=none".into(),
            ],
            None,
        )?;
        if status_out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if status_out.code != 0 {
            return Err(stop_msg("git status failed."));
        }
        if status_out.stdout.is_empty() {
            return Ok(());
        }
        let diff_paths = |range: Option<(&str, &str)>| -> Result<Vec<Vec<u8>>, ReceiveErr> {
            let Some((a, b)) = range else {
                return Ok(Vec::new());
            };
            let out = self.git_run(
                &self.main,
                &[
                    "diff".into(),
                    "--name-only".into(),
                    "--no-ext-diff".into(),
                    "--no-textconv".into(),
                    "--no-renames".into(),
                    "-z".into(),
                    a.into(),
                    b.into(),
                    "--".into(),
                ],
                None,
            )?;
            if out.code == 124 {
                return Err(self.timed_out("git"));
            }
            if out.code != 0 {
                return Err(stop_msg("git diff failed."));
            }
            Ok(z_split(&out.stdout)
                .into_iter()
                .map(|p| p.to_vec())
                .collect())
        };
        let pr_paths = diff_paths(pr_range)?;
        let main_paths = diff_paths(main_range)?;
        let pr_keys: BTreeSet<String> = pr_paths.iter().filter_map(|p| path_issue_key(p)).collect();
        let all_paths: Vec<Vec<u8>> = pr_paths.into_iter().chain(main_paths).collect();
        let hold_rel = format!(".blt/{}", billet::hold::FILE);
        let local: Vec<Vec<u8>> = z_split(&status_out.stdout)
            .into_iter()
            .filter(|entry| entry.get(3..) != Some(hold_rel.as_bytes()))
            .map(<[u8]>::to_vec)
            .collect();
        if local.is_empty() {
            return Ok(());
        }
        let mut nested_paths: BTreeSet<Vec<u8>> = BTreeSet::new();
        for entry in &local {
            if entry.len() < 4 {
                return Err(self.main_changes_stop(ff));
            }
            let xy = &entry[..2];
            if matches!(xy, b"DD" | b"AU" | b"UD" | b"UA" | b"DU" | b"AA" | b"UU") {
                return Err(self.main_changes_stop(ff));
            }
            let path = &entry[3..];
            if path == b".blt/loop.json" {
                if all_paths.iter().any(|p| paths_overlap(p, path)) {
                    return Err(self.main_changes_stop(ff));
                }
                continue;
            }
            let key = path_issue_key(path);
            let nested =
                xy == b"??" && path.ends_with(b"/") && self.is_nested_checkout_root(path)?;
            if nested {
                if key.as_ref().is_some_and(|key| pr_keys.contains(key)) {
                    return Err(self.main_changes_stop(ff));
                }
                let overlap = all_paths.iter().any(|p| paths_overlap(p, path));
                if overlap
                    && !all_paths
                        .iter()
                        .all(|p| !paths_overlap(p, path) || path_inside_root(p, path))
                {
                    return Err(self.main_changes_stop(ff));
                }
                nested_paths.insert(path.to_vec());
                continue;
            }
            let Some(key) = key else {
                return Err(self.main_changes_stop(ff));
            };
            if pr_keys.contains(&key) || all_paths.iter().any(|p| paths_overlap(p, path)) {
                return Err(self.main_changes_stop(ff));
            }
        }
        let mut deleted_issues = std::collections::BTreeMap::new();
        for entry in &local {
            let xy = entry.get(..2).unwrap_or_default();
            let path = &entry[3..];
            if nested_paths.contains(path) {
                continue;
            }
            if matches!(xy, b"D " | b" D" | b"MD" | b"TD")
                && (path.starts_with(b".blt/open/") || path.starts_with(b".blt/closed/"))
                && let Some(key) = path_issue_key(path)
                && let Ok(s) = std::str::from_utf8(path)
            {
                deleted_issues.insert(key, s.to_string());
            }
        }
        let mut checks: BTreeSet<String> = BTreeSet::new();
        for entry in &local {
            let xy = entry.get(..2).unwrap_or_default();
            let path = &entry[3..];
            if path == b".blt/loop.json" || nested_paths.contains(path) {
                continue;
            }
            if (xy.starts_with(b"A")
                || xy.starts_with(b" A")
                || xy.starts_with(b"??")
                || path.starts_with(b".blt/docs/"))
                && let Some(key) = path_issue_key(path)
            {
                if matches!(xy, b"D " | b" D" | b"MD" | b"TD")
                    && let Some(del_path) = deleted_issues.get(&key)
                {
                    checks.insert(format!("HEAD:{del_path}"));
                } else {
                    checks.insert(key);
                }
            }
            if xy.starts_with(b"A")
                && !path.starts_with(b".blt/docs/")
                && let Ok(s) = std::str::from_utf8(path)
            {
                checks.insert(s.to_string());
            }
        }
        for item in checks {
            let ok = if let Some(rel) = item.strip_prefix("HEAD:") {
                self.check_deleted_issue(rel)?
            } else if item.starts_with(".blt/") {
                self.check_staged_issue(&item)?
            } else {
                self.show_local_issue(&self.main, &item)?
            };
            if !ok {
                return Err(self.main_changes_stop(ff));
            }
        }
        Ok(())
    }

    pub(crate) fn find_running_session_key(&self) -> Result<Option<String>, ReceiveErr> {
        let out = self.git_run(
            &self.main,
            &["hash-object".into(), "--stdin".into()],
            Some(&path_bytes(&self.main)),
        )?;
        let hash_text = String::from_utf8_lossy(&out.stdout);
        let rs_hash = hash_text.trim().get(..16).unwrap_or("");
        if out.code != 0 || rs_hash.len() != 16 {
            return Ok(None);
        }
        let root = state_home(self)?.join("blt-loop").join(rs_hash);
        let Ok(keys) = fs::read_dir(&root) else {
            return Ok(None);
        };
        for kd in keys.flatten() {
            let kdir = kd.path();
            let sessions_dir = kdir.join("sessions");
            if !sessions_dir.is_dir() {
                continue;
            }
            let Ok(sessions) = fs::read_dir(&sessions_dir) else {
                continue;
            };
            for sd in sessions.flatten() {
                let sdir = sd.path();
                if !sdir.is_dir() || !sdir.join("info").is_file() || sdir.join("exit").exists() {
                    continue;
                }
                let pid_bytes = fs::read(sdir.join("pid")).unwrap_or_default();
                let pid_line = pid_bytes.split(|b| *b == b'\n').next().unwrap_or(&[]);
                let pid_line = pid_line.strip_suffix(b"\r").unwrap_or(pid_line);
                if !pid_line.is_empty()
                    && pid_line.iter().all(u8::is_ascii_digit)
                    && !pid_running(pid_line)
                {
                    continue;
                }
                let key_name = kd.file_name().to_string_lossy().into_owned();
                let worktree = value_of(&sdir.join("info"), "worktree");
                if valid_key(&key_name)
                    && key_name != self.contract_key
                    && (worktree.starts_with('/') || Path::new(&worktree).is_absolute())
                    && let Ok(checkout) = crate::paths::canonical(Path::new(&worktree))
                    && checkout != self.main
                    && checkout.join(".git").is_file()
                {
                    continue;
                }
                return Ok(Some(key_name));
            }
        }
        Ok(None)
    }

    pub(crate) fn check_main_sessions(&self) -> Result<(), ReceiveErr> {
        if let Some(key_name) = self.find_running_session_key()? {
            let retry = String::from_utf8_lossy(&self.retry);
            return Err(self.stop(
                &format!(
                    "a blt-loop session runs for {key_name}: the base must not move under it."
                ),
                &format!("wait for it, then run {retry} again"),
                None,
            ));
        }
        Ok(())
    }

    fn fork_tool_pid(&self) -> Option<String> {
        let data = fs::read(self.common.join("blt-loop-fork/.pid")).ok()?;
        let line = data.split(|b| *b == b'\n').next().unwrap_or(&[]);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() || !line.iter().all(u8::is_ascii_digit) || !pid_running(line) {
            return None;
        }
        String::from_utf8(line.to_vec()).ok()
    }

    fn check_pr(&mut self, value: &J) -> Result<(), ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let unexpected = || {
            self.stop(
                "GitHub returned unexpected pull request data.",
                &format!("run {retry} again"),
                None,
            )
        };
        if value.fields().is_none() {
            return Err(unexpected());
        }
        let n_num = self.number.parse::<f64>().ok();
        let pr_num_ok = value.get("number").and_then(J::num) == n_num && n_num.is_some();
        let state_ok = value.get("state").is_some_and(|s| s.is("open"));
        let merged_ok = matches!(value.get("merged"), Some(J::Bool(false)));
        if !(pr_num_ok && state_ok && merged_ok) {
            return Err(self.stop(
                &format!("pull request {} is not an open pull request.", self.number),
                &format!(
                    "run {} with an open pull request number",
                    String::from_utf8_lossy(&self.retry_cmd("N"))
                ),
                None,
            ));
        }
        let base = value.get("base");
        let base_repo = base.and_then(|b| b.get("repo"));
        if !base_repo
            .and_then(|r| r.get("full_name"))
            .is_some_and(|name| name.is(&self.repo))
        {
            return Err(self.stop(
                &format!(
                    "pull request {} does not target {}.",
                    self.number, self.repo
                ),
                &format!(
                    "run {} with a pull request to this repository",
                    String::from_utf8_lossy(&self.retry_cmd("N"))
                ),
                None,
            ));
        }
        let Some(base_id) = check_whole_id(base_repo.and_then(|r| r.get("id"))) else {
            return Err(unexpected());
        };
        let base_ref = base.and_then(|b| b.get("ref"));
        if !base_ref.is_some_and(|r| r.is(&self.base_name)) {
            let shown = match base_ref {
                Some(J::Str(s)) => s.clone(),
                Some(other) => other.tojson(),
                None => "null".to_string(),
            };
            return Err(self.stop(
                &format!(
                    "pull request {} targets {shown}, not {}.",
                    self.number, self.base_name
                ),
                &format!(
                    "run {} with a pull request to {}",
                    String::from_utf8_lossy(&self.retry_cmd("N")),
                    self.base_name
                ),
                None,
            ));
        }
        let head = value.get("head");
        let head_repo = head.and_then(|h| h.get("repo"));
        if !matches!(head_repo.and_then(|r| r.get("fork")), Some(J::Bool(true))) {
            return Err(self.stop(
                &format!("pull request {} is not from a fork.", self.number),
                &format!(
                    "run {} with a pull request from a fork",
                    String::from_utf8_lossy(&self.retry_cmd("N"))
                ),
                None,
            ));
        }
        let Some(fork_name) = head_repo.and_then(|r| r.get("full_name")).and_then(J::str) else {
            return Err(unexpected());
        };
        if !exact_clean_name(fork_name) || fork_name == self.repo {
            return Err(unexpected());
        }
        let Some(fork_id) = check_whole_id(head_repo.and_then(|r| r.get("id"))) else {
            return Err(unexpected());
        };
        if fork_id == base_id {
            return Err(unexpected());
        }
        let Some(head_ref) = head.and_then(|h| h.get("ref")).and_then(J::str) else {
            return Err(unexpected());
        };
        if check_cntrl(head_ref) {
            return Err(unexpected());
        }
        if !self.safe_ref(head_ref)? {
            return Err(self.stop(
                &format!(
                    "the head branch of pull request {} has a name that receive cannot use.",
                    self.number
                ),
                "a person reviews the pull request by hand",
                None,
            ));
        }
        let Some(head_sha) = head.and_then(|h| h.get("sha")).and_then(J::str) else {
            return Err(unexpected());
        };
        if !valid_sha(head_sha) {
            return Err(unexpected());
        }
        let can_edit = match value.get("maintainer_can_modify") {
            Some(J::Bool(b)) => *b,
            _ => return Err(unexpected()),
        };
        let Some(title) = value.get("title").and_then(J::str) else {
            return Err(unexpected());
        };
        let Some(created_at) = value.get("created_at").and_then(J::str) else {
            return Err(unexpected());
        };
        let body = match value.get("body") {
            Some(J::Null) => "",
            Some(J::Str(s)) => s.as_str(),
            _ => return Err(unexpected()),
        };
        let merge_commit_sha = match value.get("merge_commit_sha") {
            Some(J::Null) => String::new(),
            Some(J::Str(s)) if valid_sha(s) => s.clone(),
            _ => return Err(unexpected()),
        };
        self.now_base_id = base_id;
        self.now_fork_name = fork_name.to_string();
        self.now_fork_id = fork_id;
        self.now_ref = head_ref.to_string();
        self.now_sha = head_sha.to_string();
        self.now_can_edit = can_edit;
        self.now_title = title.as_bytes().to_vec();
        self.now_body = body.as_bytes().to_vec();
        self.now_created_at = created_at.to_string();
        self.now_merge_commit_sha = merge_commit_sha;
        Ok(())
    }

    pub(crate) fn read_pr(&mut self) -> Result<(), ReceiveErr> {
        let ep = format!("repos/{}/pulls/{}", self.repo, self.number);
        let (_, value) = self.gh_api(&ep, &[])?;
        self.check_pr(&value)?;
        self.base_id = self.now_base_id.clone();
        self.fork_name = self.now_fork_name.clone();
        self.fork_id = self.now_fork_id.clone();
        self.fork_ref = self.now_ref.clone();
        self.head = self.now_sha.clone();
        self.can_edit = self.now_can_edit;
        self.pr_title = self.now_title.clone();
        self.pr_body = self.now_body.clone();
        Ok(())
    }

    pub(crate) fn local_init(&mut self) -> Result<(), ReceiveErr> {
        let payload = format!(
            "{}\0{}\0{}\0{}\0{}\0{}\0",
            self.host, self.base_id, self.base_name, self.number, self.fork_id, self.fork_ref
        );
        let out = self.git_run(
            &self.main,
            &["hash-object".into(), "--stdin".into()],
            Some(payload.as_bytes()),
        )?;
        let scope = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if out.code != 0 || !valid_sha(&scope) {
            return Err(self.stop(
                "cannot make the receive state key.",
                &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                None,
            ));
        }
        let dir = self.common.join("blt-loop-receive").join(scope);
        if !dir.is_dir() {
            if fs::create_dir_all(&dir).is_err() {
                return Err(self.stop_bytes(
                    format!(
                        "cannot make the receive state directory {}.",
                        String::from_utf8_lossy(&path_bytes(&dir))
                    )
                    .as_bytes(),
                    format!(
                        "fix the cause, then run {} again",
                        String::from_utf8_lossy(&self.retry)
                    )
                    .as_bytes(),
                    None,
                ));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
            }
        }
        self.local = dir;
        Ok(())
    }

    pub(crate) fn read_head_origin(&self) -> String {
        let p = self.local.join(format!("pushed-{}", self.head));
        let val = fs::read_to_string(p).unwrap_or_default();
        let trimmed = val.trim_end_matches('\n');
        if valid_sha(trimmed) {
            trimmed.to_string()
        } else {
            self.head.clone()
        }
    }

    pub(crate) fn check_remote(&self) -> Result<(), ReceiveErr> {
        self.check_origin()?;
        let remote = self.remote_base()?;
        if remote != self.base {
            return Err(self.stop(
                &format!("{} on origin moved during the run.", self.base_name),
                &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn check_live_pr(&mut self, value: &J) -> Result<(), ReceiveErr> {
        self.check_pr(value)?;
        let retry = String::from_utf8_lossy(&self.retry);
        if self.now_base_id != self.base_id {
            return Err(self.stop(
                &format!(
                    "the base of pull request {} moved during the run.",
                    self.number
                ),
                &format!("run {retry} again"),
                None,
            ));
        }
        if self.now_fork_id != self.fork_id
            || self.now_fork_name != self.fork_name
            || self.now_ref != self.fork_ref
        {
            return Err(self.stop(
                &format!(
                    "the head of pull request {} changed during the run.",
                    self.number
                ),
                &format!("run {retry} again"),
                None,
            ));
        }
        if self.contract_key.is_empty()
            && (self.now_title != self.contract_title || self.now_body != self.contract_body)
        {
            return Err(self.stop(
                &format!(
                    "the title or text of pull request {} changed during the run.",
                    self.number
                ),
                &format!("run {retry} again"),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn recheck(&mut self, expected_sha: &str) -> Result<(), ReceiveErr> {
        self.check_remote()?;
        let ep = format!("repos/{}/pulls/{}", self.repo, self.number);
        let (_, value) = self.gh_api(&ep, &[])?;
        self.check_live_pr(&value)?;
        if self.now_sha != expected_sha {
            return Err(self.stop(
                &format!(
                    "the head of pull request {} moved during the run.",
                    self.number
                ),
                &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn fork_remote_ok(&self, expected: &str) -> Result<(), ReceiveErr> {
        let dir = self.wt.as_deref().unwrap_or(&self.main);
        let url = format!("https://{}/{}.git", self.host, self.fork_name);
        let ref_spec = format!("refs/heads/{}", self.fork_ref);
        let out = self.git_run(
            dir,
            &["ls-remote".into(), url.into(), ref_spec.clone().into()],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!(
                    "git ls-remote of the fork failed: {}",
                    safe_line(&out.stderr)
                ),
                &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                None,
            ));
        }
        let mut actual = String::new();
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if let Some((s, r)) = line.split_once('\t')
                && r == ref_spec
            {
                actual = s.to_string();
            }
        }
        if actual != expected {
            return Err(self.stop(
                &format!("the fork branch moved to {actual} outside this run."),
                &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn merge_settings(&self, expected_head: &str) -> Result<(), ReceiveErr> {
        const QUERY: &str = "query($owner:String!,$repo:String!,$number:Int!){repository(owner:$owner,name:$repo){rebaseMergeAllowed viewerPermission pullRequest(number:$number){headRefOid isDraft isMergeQueueEnabled isInMergeQueue autoMergeRequest{enabledAt}}}}";
        let (owner, repo_name) = self.repo.split_once('/').ok_or(ReceiveErr::Stop(2))?;
        let out = self.gh_api_raw(
            "graphql",
            &[
                "-f",
                &format!("query={QUERY}"),
                "-f",
                &format!("owner={owner}"),
                "-f",
                &format!("repo={repo_name}"),
                "-F",
                &format!("number={}", self.number),
            ],
        )?;
        if out.code == 124 {
            return Err(self.timed_out("gh"));
        }
        let retry = String::from_utf8_lossy(&self.retry);
        if out.code != 0 {
            return Err(self.stop(
                &format!(
                    "the GitHub API call for merge settings failed: {}",
                    safe_line(&out.stderr)
                ),
                &format!("fix the cause, then run {retry} again"),
                None,
            ));
        }
        let unexpected = || {
            self.stop(
                "GitHub returned unexpected merge settings data.",
                &format!("run {retry} again"),
                None,
            )
        };
        let Some(vals) = crate::json::stream(&out.stdout) else {
            return Err(unexpected());
        };
        if vals.len() != 1 {
            return Err(unexpected());
        }
        let repo_obj = vals[0].get("data").and_then(|d| d.get("repository"));
        let Some(repo_obj) = repo_obj else {
            return Err(unexpected());
        };
        let pr_obj = repo_obj.get("pullRequest");
        if repo_obj.fields().is_none()
            || pr_obj.and_then(J::fields).is_none()
            || !repo_obj.has("rebaseMergeAllowed")
            || !repo_obj.has("viewerPermission")
            || pr_obj.is_none_or(|p| {
                !p.has("headRefOid")
                    || !p.has("isDraft")
                    || !p.has("isMergeQueueEnabled")
                    || !p.has("isInMergeQueue")
                    || !p.has("autoMergeRequest")
            })
        {
            return Err(unexpected());
        }
        let pr_obj = pr_obj.unwrap();
        if !matches!(repo_obj.get("rebaseMergeAllowed"), Some(J::Bool(true))) {
            return Err(self.stop(
                &format!("the repository {} does not allow rebase merges.", self.repo),
                &format!("turn on rebase merges on GitHub, then run {retry} again"),
                None,
            ));
        }
        let perm_ok = repo_obj
            .get("viewerPermission")
            .and_then(J::str)
            .is_some_and(|p| matches!(p, "WRITE" | "MAINTAIN" | "ADMIN"));
        if !perm_ok {
            return Err(self.stop(
                &format!("you cannot merge pull requests on {}.", self.repo),
                &format!("get write access to {}, then run {retry} again", self.repo),
                None,
            ));
        }
        if !pr_obj
            .get("headRefOid")
            .is_some_and(|s| s.is(expected_head))
        {
            return Err(self.stop(
                &format!(
                    "the head of pull request {} moved during the run.",
                    self.number
                ),
                &format!("run {retry} again"),
                None,
            ));
        }
        if !matches!(pr_obj.get("isDraft"), Some(J::Bool(false))) {
            return Err(self.stop(
                &format!("pull request {} is a draft.", self.number),
                &format!("mark it ready for review, then run {retry} again"),
                None,
            ));
        }
        if !matches!(pr_obj.get("isMergeQueueEnabled"), Some(J::Bool(false))) {
            return Err(self.stop(
                &format!(
                    "pull request {} uses a merge queue; receive never merges into it.",
                    self.number
                ),
                "a person merges the pull request by hand",
                None,
            ));
        }
        if !matches!(pr_obj.get("isInMergeQueue"), Some(J::Bool(false))) {
            return Err(self.stop(
                &format!(
                    "pull request {} is in the merge queue; receive never merges it.",
                    self.number
                ),
                "a person merges the pull request by hand",
                None,
            ));
        }
        if !matches!(pr_obj.get("autoMergeRequest"), Some(J::Null)) {
            return Err(self.stop(
                &format!(
                    "auto-merge is set on pull request {}; receive never merges it.",
                    self.number
                ),
                &format!("turn off auto-merge, then run {retry} again"),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn workflow_id(&mut self) -> Result<(), ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let (_, val) = self.gh_api(
            &format!("repos/{}/actions/workflows/ci.yml", self.repo),
            &[],
        )?;
        let bad = || {
            self.stop(
                &format!(
                    "the ci.yml workflow of {} is not what receive expects.",
                    self.repo
                ),
                "a person checks the ci setup of the repository",
                None,
            )
        };
        if val.fields().is_none()
            || !val
                .get("path")
                .is_some_and(|p| p.is(".github/workflows/ci.yml"))
            || !val.get("state").is_some_and(|s| s.is("active"))
        {
            return Err(bad());
        }
        let Some(wi_id) = check_whole_id(val.get("id")) else {
            return Err(bad());
        };
        if let Some(prev) = &self.workflow_id
            && prev != &wi_id
        {
            return Err(self.stop(
                "the ci.yml workflow changed during the run.",
                &format!("run {retry} again"),
                None,
            ));
        }
        self.workflow_id = Some(wi_id);
        Ok(())
    }

    fn setup_workspace(&mut self) -> Result<(), ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let rw_root = state_home(self)?.join("blt-loop/receive");
        if !rw_root.is_dir() && fs::create_dir_all(&rw_root).is_ok() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&rw_root, fs::Permissions::from_mode(0o700));
            }
        }
        if !rw_root.is_dir() {
            return Err(self.stop_bytes(
                format!(
                    "cannot make the state directory {}.",
                    String::from_utf8_lossy(&path_bytes(&rw_root))
                )
                .as_bytes(),
                format!("fix the cause, then run {retry} again").as_bytes(),
                None,
            ));
        }
        let rw_real = crate::paths::canonical(&rw_root)
            .unwrap_or_else(|_| crate::paths::plain(&rw_root).into_owned());
        if path_same_or_inside(&rw_real, &self.main) {
            return Err(self.stop_bytes(
                format!(
                    "the state directory {} is inside the checkout {}.",
                    String::from_utf8_lossy(&path_bytes(&rw_real)),
                    String::from_utf8_lossy(&path_bytes(&self.main))
                )
                .as_bytes(),
                format!("set XDG_STATE_HOME outside the checkout, then run {retry} again")
                    .as_bytes(),
                None,
            ));
        }
        let prefix = format!("blt-loop-pr-{}-", self.number);
        let work = exec::unique_dir_in(&rw_root, &prefix).map_err(|_| {
            self.stop_bytes(
                format!(
                    "cannot make a workspace in {}.",
                    String::from_utf8_lossy(&path_bytes(&rw_root))
                )
                .as_bytes(),
                format!("fix the cause, then run {retry} again").as_bytes(),
                None,
            )
        })?;
        if fs::write(work.join(".receive"), b"").is_err() {
            return Err(self.stop_bytes(
                format!(
                    "cannot mark the workspace {}.",
                    String::from_utf8_lossy(&path_bytes(&work))
                )
                .as_bytes(),
                format!("fix the cause, then run {retry} again").as_bytes(),
                None,
            ));
        }
        self.wt = Some(work.join("pr"));
        self.work = Some(work);
        Ok(())
    }

    pub(crate) fn checkout_exact_head(&mut self) -> Result<(), ReceiveErr> {
        self.setup_workspace()?;
        let wt = self.wt.clone().unwrap();
        let wt_arg = os_from_bytes(&path_bytes(&wt));
        let main_dir = self.main.clone();
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let out = self.git_run(
            &main_dir,
            &[
                "worktree".into(),
                "add".into(),
                "--detach".into(),
                "--no-checkout".into(),
                wt_arg,
                self.base.clone().into(),
            ],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop_bytes(
                format!(
                    "cannot make a worktree in {}: {}",
                    String::from_utf8_lossy(&path_bytes(self.work.as_ref().unwrap())),
                    safe_line(&out.stderr)
                )
                .as_bytes(),
                format!("fix the cause, then run {retry} again").as_bytes(),
                None,
            ));
        }
        self.wt_made = true;
        self.disable_filters(&wt)?;
        let gh_out = self.gh_run(
            &wt,
            &[
                "pr".into(),
                "checkout".into(),
                self.number.clone().into(),
                "--repo".into(),
                format!("{}/{}", self.host, self.repo).into(),
                "--detach".into(),
            ],
            &[],
        )?;
        if gh_out.code == 124 {
            return Err(self.timed_out("gh"));
        }
        if gh_out.code != 0 {
            return Err(self.stop(
                &format!("gh pr checkout failed: {}", safe_line(&gh_out.stderr)),
                &format!("fix the cause, then run {retry} again"),
                None,
            ));
        }
        let head = self.git_out(
            &wt,
            "git rev-parse HEAD",
            &["rev-parse".into(), "HEAD".into()],
        )?;
        if head != self.head {
            return Err(self.stop(
                &format!(
                    "the checkout shows {head}, not the pull request head {}.",
                    self.head
                ),
                &format!("run {retry} again"),
                None,
            ));
        }
        if self.git_ok(&wt, &["symbolic-ref".into(), "-q".into(), "HEAD".into()])? {
            return Err(self.stop(
                "the pull request checkout is not detached.",
                &format!("run {retry} again"),
                None,
            ));
        }
        println!("Worktree: {}", String::from_utf8_lossy(&path_bytes(&wt)));
        Ok(())
    }

    pub(crate) fn run_timed_in_dir(
        &self,
        cmd: Command,
        timeout: Duration,
        stdin_bytes: Option<&[u8]>,
    ) -> Result<exec::TimedOut, ReceiveErr> {
        run_timed_cmd(cmd, timeout, stdin_bytes, &self.tmp, self.ignore_signals)
    }

    pub(crate) fn command_in(&self, tool: &str, dir: &Path) -> Result<Command, ReceiveErr> {
        self.build_tool_cmd(tool, dir)
    }
}

#[cfg(test)]
mod tests {
    use super::path_same_or_inside;
    use std::path::Path;

    #[test]
    fn path_same_or_inside_respects_component_boundaries() {
        let main = Path::new("/work/repo");
        assert!(path_same_or_inside(Path::new("/work/repo"), main));
        assert!(path_same_or_inside(
            Path::new("/work/repo/state/blt-loop/receive"),
            main
        ));
        assert!(!path_same_or_inside(
            Path::new("/work/repo-state/blt-loop/receive"),
            main
        ));
        assert!(!path_same_or_inside(Path::new("/work/repo-state"), main));
        assert!(!path_same_or_inside(
            Path::new("/work/other/blt-loop/receive"),
            main
        ));
    }
}
