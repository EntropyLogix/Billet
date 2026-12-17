mod audit;
mod candidate;
mod contract;
mod exec;
mod list;
mod preflight;
mod take;

use crate::issue;
use crate::json::J;
use crate::{os_from_bytes, path_bytes, quote};
use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

#[cfg(unix)]
static RECEIVED_SIGNAL: AtomicU8 = AtomicU8::new(0);

#[cfg(unix)]
extern "C" fn handle_signal(sig: std::ffi::c_int) {
    RECEIVED_SIGNAL.store(sig as u8, Ordering::Relaxed);
}

struct Signals {
    #[cfg(unix)]
    prior: [(std::ffi::c_int, usize); 3],
}

impl Signals {
    #[cfg(unix)]
    fn install() -> Signals {
        unsafe extern "C" {
            fn signal(sig: std::ffi::c_int, handler: usize) -> usize;
        }
        RECEIVED_SIGNAL.store(0, Ordering::Relaxed);
        let mut prior = [(0, 0usize); 3];
        for (idx, sig) in [1, 2, 15].into_iter().enumerate() {
            prior[idx] = (sig, unsafe {
                signal(sig, handle_signal as *const () as usize)
            });
        }
        Signals { prior }
    }

    #[cfg(not(unix))]
    fn install() -> Signals {
        Signals {}
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            unsafe extern "C" {
                fn signal(sig: std::ffi::c_int, handler: usize) -> usize;
            }
            for (sig, handler) in self.prior {
                unsafe { signal(sig, handler) };
            }
        }
    }
}

pub(crate) fn signal_code() -> Option<u8> {
    #[cfg(unix)]
    {
        let got = RECEIVED_SIGNAL.load(Ordering::Relaxed);
        (got != 0).then(|| got.saturating_add(128))
    }
    #[cfg(not(unix))]
    {
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Take,
    NoAudit,
    AuditOnly,
}

#[derive(Debug)]
pub(crate) enum ReceiveErr {
    Stop(u8),
    Signal(u8),
}

impl ReceiveErr {
    fn code(self) -> u8 {
        match self {
            ReceiveErr::Stop(c) | ReceiveErr::Signal(c) => c,
        }
    }
}

pub(crate) struct Receive {
    pub(crate) loop_name: Vec<u8>,
    pub(crate) cmd: Vec<u8>,
    pub(crate) retry: Vec<u8>,
    pub(crate) number: String,
    pub(crate) mode: Mode,
    pub(crate) path_dirs: Vec<PathBuf>,
    pub(crate) git_confs: Vec<(String, String)>,
    pub(crate) filternames: BTreeSet<String>,
    pub(crate) tmp: PathBuf,
    pub(crate) main: PathBuf,
    pub(crate) common: PathBuf,
    pub(crate) lock: Option<PathBuf>,
    pub(crate) hold: Option<billet::hold::Guard>,
    pub(crate) work: Option<PathBuf>,
    pub(crate) wt: Option<PathBuf>,
    pub(crate) wt_made: bool,
    pub(crate) reports: bool,
    pub(crate) ignore_signals: bool,
    pub(crate) origin_url: String,
    pub(crate) host: String,
    pub(crate) repo: String,
    pub(crate) base_name: String,
    pub(crate) base: String,
    pub(crate) main_tip: String,
    pub(crate) base_id: String,
    pub(crate) fork_name: String,
    pub(crate) fork_id: String,
    pub(crate) fork_ref: String,
    pub(crate) head: String,
    pub(crate) can_edit: bool,
    pub(crate) pr_title: Vec<u8>,
    pub(crate) pr_body: Vec<u8>,
    pub(crate) now_base_id: String,
    pub(crate) now_fork_name: String,
    pub(crate) now_fork_id: String,
    pub(crate) now_ref: String,
    pub(crate) now_sha: String,
    pub(crate) now_can_edit: bool,
    pub(crate) now_title: Vec<u8>,
    pub(crate) now_body: Vec<u8>,
    pub(crate) now_created_at: String,
    pub(crate) now_merge_commit_sha: String,
    pub(crate) local: PathBuf,
    pub(crate) merge_base: String,
    pub(crate) audit_base: String,
    pub(crate) candidate: String,
    pub(crate) workflow_changed: bool,
    pub(crate) workflow_id: Option<String>,
    pub(crate) contract_key: String,
    pub(crate) contract_one_key: String,
    pub(crate) contract_source: String,
    pub(crate) contract_issue_path: String,
    pub(crate) contract_issue_id: String,
    pub(crate) contract_title: Vec<u8>,
    pub(crate) contract_body: Vec<u8>,
    pub(crate) contract_title1: Vec<u8>,
    pub(crate) contract_body1: Vec<u8>,
    pub(crate) contract_txt: Vec<u8>,
    pub(crate) contract_hash: String,
    pub(crate) head_origin: String,
    pub(crate) patch: String,
    pub(crate) audit_record: Option<J>,
    pub(crate) cache_date: String,
    pub(crate) accepted: bool,
    pub(crate) audit_fresh: bool,
    pub(crate) round_dir: Option<PathBuf>,
    pub(crate) lead_out: Vec<u8>,
    pub(crate) diff: Vec<u8>,
    pub(crate) base_numbers: Vec<(String, u64)>,
    pub(crate) base_max: u64,
    pub(crate) issue_path: String,
    pub(crate) issue_mode: String,
    pub(crate) report_owner_path: Option<PathBuf>,
    pub(crate) report_commits_path: Option<PathBuf>,
    pub(crate) agy_settings_path: Option<PathBuf>,
    pub(crate) deadline: Option<Instant>,
    pub(crate) ci_unclear: bool,
    pub(crate) approved_runs: BTreeSet<String>,
    pub(crate) merged: bool,
    pub(crate) merge_sha: String,
    pub(crate) audit_line: String,
    pub(crate) steps: Vec<crate::text::steps::Step>,
    pub(crate) current_step: usize,
}

impl Drop for Receive {
    fn drop(&mut self) {
        self.cleanup();
    }
}

impl Receive {
    pub(crate) fn new(
        loop_name: Vec<u8>,
        cmd: Vec<u8>,
        retry: Vec<u8>,
        number: String,
        mode: Mode,
        path_dirs: Vec<PathBuf>,
        tmp: PathBuf,
    ) -> Receive {
        let mut rx = Receive {
            loop_name,
            cmd,
            retry,
            number,
            mode,
            path_dirs,
            git_confs: Vec::new(),
            filternames: BTreeSet::new(),
            tmp,
            main: PathBuf::new(),
            common: PathBuf::new(),
            lock: None,
            hold: None,
            work: None,
            wt: None,
            wt_made: false,
            reports: false,
            ignore_signals: false,
            origin_url: String::new(),
            host: String::new(),
            repo: String::new(),
            base_name: String::new(),
            base: String::new(),
            main_tip: String::new(),
            base_id: String::new(),
            fork_name: String::new(),
            fork_id: String::new(),
            fork_ref: String::new(),
            head: String::new(),
            can_edit: false,
            pr_title: Vec::new(),
            pr_body: Vec::new(),
            now_base_id: String::new(),
            now_fork_name: String::new(),
            now_fork_id: String::new(),
            now_ref: String::new(),
            now_sha: String::new(),
            now_can_edit: false,
            now_title: Vec::new(),
            now_body: Vec::new(),
            now_created_at: String::new(),
            now_merge_commit_sha: String::new(),
            local: PathBuf::new(),
            merge_base: String::new(),
            audit_base: String::new(),
            candidate: String::new(),
            workflow_changed: false,
            workflow_id: None,
            contract_key: String::new(),
            contract_one_key: String::new(),
            contract_source: String::new(),
            contract_issue_path: String::new(),
            contract_issue_id: String::new(),
            contract_title: Vec::new(),
            contract_body: Vec::new(),
            contract_title1: Vec::new(),
            contract_body1: Vec::new(),
            contract_txt: Vec::new(),
            contract_hash: String::new(),
            head_origin: String::new(),
            patch: String::new(),
            audit_record: None,
            cache_date: String::new(),
            accepted: false,
            audit_fresh: false,
            round_dir: None,
            lead_out: Vec::new(),
            diff: Vec::new(),
            base_numbers: Vec::new(),
            base_max: 0,
            issue_path: String::new(),
            issue_mode: String::new(),
            report_owner_path: None,
            report_commits_path: None,
            agy_settings_path: None,
            deadline: None,
            ci_unclear: false,
            approved_runs: BTreeSet::new(),
            merged: false,
            merge_sha: String::new(),
            audit_line: String::new(),
            steps: Vec::new(),
            current_step: 0,
        };
        for (k, v) in [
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
        ] {
            rx.git_conf(k, v);
        }
        rx
    }

    pub(crate) fn git_conf(&mut self, key: &str, val: &str) {
        self.git_confs.push((key.to_string(), val.to_string()));
    }

    fn start_steps(&mut self, steps: Vec<crate::text::steps::Step>) {
        crate::text::steps::print_list(&steps);
        self.steps = steps;
        self.current_step = 0;
        if let Some(step) = self.steps.first() {
            println!("{}", crate::text::steps::line(0, self.steps.len(), step));
        }
    }

    pub(crate) fn begin_step(&mut self, index: usize) {
        if index >= self.steps.len() || index == self.current_step {
            return;
        }
        self.current_step = index;
        let step = &self.steps[index];
        println!(
            "{}",
            crate::text::steps::line(index, self.steps.len(), step)
        );
    }

    pub(crate) fn stopped_line(&self) -> Option<String> {
        let step = self.steps.get(self.current_step)?;
        Some(crate::text::steps::stopped(
            self.current_step,
            self.steps.len(),
            step,
        ))
    }

    fn write_stopped(&self, err: &mut impl Write) {
        if let Some(line) = self.stopped_line() {
            let _ = writeln!(err, "{line}");
        }
    }

    pub(crate) fn retry_cmd(&self, n: &str) -> Vec<u8> {
        let mut out = self.cmd.clone();
        out.extend_from_slice(b" receive ");
        out.extend_from_slice(n.as_bytes());
        if self.mode == Mode::AuditOnly {
            out.extend_from_slice(b" --audit-only");
        }
        out
    }

    pub(crate) fn stop(&self, msg: &str, next: &str, verdict: Option<&str>) -> ReceiveErr {
        let v = verdict.unwrap_or("not merged");
        let mut err = io::stderr().lock();
        let _ = writeln!(err, "blt-loop: {msg}");
        self.write_stopped(&mut err);
        let _ = writeln!(err, "Verdict: {v}");
        let _ = writeln!(err, "Next: {next}");
        ReceiveErr::Stop(2)
    }

    pub(crate) fn stop_bytes(&self, msg: &[u8], next: &[u8], verdict: Option<&str>) -> ReceiveErr {
        let v = verdict.unwrap_or("not merged");
        let mut err = io::stderr().lock();
        let _ = err.write_all(b"blt-loop: ");
        let _ = err.write_all(msg);
        let _ = err.write_all(b"\n");
        self.write_stopped(&mut err);
        let _ = writeln!(err, "Verdict: {v}");
        let _ = err.write_all(b"Next: ");
        let _ = err.write_all(next);
        let _ = err.write_all(b"\n");
        ReceiveErr::Stop(2)
    }

    pub(crate) fn timed_out(&self, tool: &str) -> ReceiveErr {
        let next = format!("run {} again", String::from_utf8_lossy(&self.retry));
        if self.deadline.is_some() {
            return self.stop(
                &format!(
                    "ci for the head of pull request {} did not finish in time.",
                    self.number
                ),
                &format!("wait for ci, then {next}"),
                None,
            );
        }
        self.stop(&format!("{tool} did not answer in time."), &next, None)
    }

    pub(crate) fn check_sig(&self) -> Result<(), ReceiveErr> {
        if let Some(code) = signal_code() {
            return Err(ReceiveErr::Signal(code));
        }
        Ok(())
    }

    pub(crate) fn cleanup(&mut self) {
        self.ignore_signals = true;
        self.deadline = None;
        if self.lock.is_some() {
            let _ = self.prune_old_reports();
        }
        if self.wt_made
            && !self.reports
            && let Some(wt) = self.wt.clone()
        {
            let dir = if self.main.as_os_str().is_empty() {
                Path::new("/")
            } else {
                &self.main
            };
            let wt_arg = os_from_bytes(&path_bytes(&wt));
            if self
                .git_status(
                    dir,
                    &[
                        OsString::from("worktree"),
                        OsString::from("remove"),
                        OsString::from("--force"),
                        wt_arg,
                    ],
                )
                .is_ok_and(|rc| rc == 0)
            {
                self.wt_made = false;
            }
        }
        if (self.reports || !self.wt_made)
            && let Some(work) = self.work.clone()
        {
            let _ = fs::remove_file(work.join(".receive"));
        }
        if !self.reports
            && !self.wt_made
            && let Some(work) = self.work.take()
        {
            let _ = fs::remove_dir_all(work);
        }
        if !self.tmp.as_os_str().is_empty() {
            let _ = fs::remove_dir_all(&self.tmp);
        }
        if let Some(lock) = self.lock.take() {
            let _ = fs::remove_dir_all(lock);
        }
        if let Some(hold) = self.hold.take() {
            drop(hold);
        }
    }

    fn execute(&mut self) -> Result<u8, ReceiveErr> {
        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let first_loop = crate::config::read_loop_file(&cwd, "");
        let first_wait = if first_loop.problems.is_empty() {
            extract_ci_wait_seconds(first_loop.value.as_ref())
        } else {
            1800
        };
        self.start_steps(step_plan(self.mode, first_wait));
        self.preflight()?;
        let lf = crate::config::read_loop_file(&self.main, "");
        if !lf.problems.is_empty() {
            let path_text = String::from_utf8_lossy(&lf.path);
            let probs = String::from_utf8_lossy(&lf.problems);
            let loop_s = String::from_utf8_lossy(&self.loop_name);
            let mut err = io::stderr().lock();
            let _ = writeln!(err, "blt-loop: the loop file {path_text} is not valid:");
            let _ = writeln!(err, "{probs}");
            self.write_stopped(&mut err);
            let _ = writeln!(err, "Verdict: not merged");
            let _ = writeln!(
                err,
                "Next: the person runs {loop_s} config, or corrects the file by hand"
            );
            return Err(ReceiveErr::Stop(2));
        }
        let ci_wait_secs = extract_ci_wait_seconds(lf.value.as_ref());
        self.read_pr()?;
        self.local_init()?;
        println!(
            "Pull request: #{} ({}:{} -> {}:{})",
            self.number, self.fork_name, self.fork_ref, self.repo, self.base_name
        );
        self.checkout_exact_head()?;
        let merge_base = self.git_out(
            &self.wt.clone().unwrap(),
            "git merge-base",
            &["merge-base".into(), self.base.clone(), self.head.clone()],
        )?;
        self.merge_base = merge_base.clone();
        self.read_contract(&merge_base, &self.head.clone())?;
        self.check_main_changes(Some((&merge_base, &self.head.clone())), None)?;
        self.check_main_sessions()?;
        self.contract_hash = self.compute_contract_hash()?;
        self.head_origin = self.read_head_origin();
        self.audit_read();
        self.contract_one_key = self.contract_key.clone();
        self.contract_title1 = self.contract_title.clone();
        self.contract_body1 = self.contract_body.clone();
        println!("Contract: {}", self.contract_source);
        self.audit_base = self.base.clone();
        if self.workflow_changed {
            self.audit_base = merge_base;
            self.candidate = self.head.clone();
        } else {
            self.prepare_candidate()?;
            if self.candidate != self.head {
                println!("Candidate: {}", self.candidate);
            }
        }
        let ab = self.audit_base.clone();
        let cand = self.candidate.clone();
        self.read_contract(&ab, &cand)?;
        self.same_contract()?;
        let tip = self.main_tip.clone();
        self.check_main_changes(Some((&ab, &cand)), Some((&tip, &cand)))?;
        self.check_registry(&cand)?;
        self.confirm_contract()?;
        if !self.workflow_changed {
            let head = self.head.clone();
            self.merge_settings(&head)?;
            self.workflow_id()?;
            self.recheck(&head)?;
            self.fork_remote_ok(&head)?;
        }
        if !self.workflow_changed {
            self.check_sig()?;
        }
        self.begin_step(1);
        if self.mode != Mode::NoAudit && self.audit_record.is_some() {
            self.audit_input()?;
            if self.audit_recall() {
                self.accepted = true;
                self.audit_line =
                    format!("Audit: accepted in an earlier run ({})", self.cache_date);
                println!("{}", self.audit_line);
            }
        }
        if !self.workflow_changed && self.candidate == self.head && self.mode != Mode::AuditOnly {
            self.ci_inspect()?;
        }
        if self.mode == Mode::NoAudit {
            self.accepted = true;
            self.audit_line = "Audit: skipped by the person".to_string();
            println!("{}", self.audit_line);
        } else {
            if !self.accepted {
                if self.audit_record.is_none() {
                    self.audit_input()?;
                }
                self.run_audits()?;
                if self.accepted {
                    self.audit_fresh = true;
                    self.audit_line = "Audit: accepted".to_string();
                    if self.audit_store().is_err() {
                        warn("the audit decision could not be stored; a later run audits again");
                    }
                }
            }
            if self.mode == Mode::AuditOnly {
                self.print_audit_findings();
            }
        }
        if self.workflow_changed {
            if self.mode == Mode::Take && !self.accepted {
                warn(
                    "the pull request changes .github/workflows/; receive never pushes, approves or merges it.",
                );
                return Err(self.changes_needed_take()?);
            }
            if self.mode == Mode::AuditOnly {
                let v = if self.accepted {
                    "accepted"
                } else {
                    "changes needed"
                };
                println!("Audit verdict: {v}");
            }
            return Err(self.stop(
                "the pull request changes .github/workflows/; receive never pushes, approves or merges it.",
                &format!("a person reviews pull request {} by hand", self.number),
                None,
            ));
        }
        if !self.accepted {
            if self.mode == Mode::AuditOnly {
                return Err(self.changes_needed());
            }
            return Err(self.changes_needed_take()?);
        }
        if self.audit_fresh {
            println!("Lead: accepted");
        }
        if self.mode == Mode::AuditOnly {
            println!("Verdict: accepted");
            println!(
                "Next: run {} receive {} to take the pull request",
                String::from_utf8_lossy(&self.cmd),
                self.number
            );
            return Ok(0);
        }
        self.begin_step(2);
        let head = self.head.clone();
        self.merge_settings(&head)?;
        self.workflow_id()?;
        self.recheck(&head)?;
        self.fork_remote_ok(&head)?;
        let mut pushed = false;
        self.deadline = Some(Instant::now() + Duration::from_secs(ci_wait_secs));
        if self.candidate != self.head {
            if !self.now_can_edit {
                return Err(self.stop(
                    "the fork no longer lets maintainers edit the branch.",
                    &format!("a person reviews pull request {} by hand", self.number),
                    None,
                ));
            }
            self.lease_push()?;
            pushed = true;
            if fs::write(
                self.local.join(format!("pushed-{}", self.candidate)),
                format!("{}\n", self.head_origin),
            )
            .is_err()
            {
                warn("the push record could not be written; a later run may audit again");
            }
        }
        if pushed {
            self.wait_own_pushed_head()?;
        }
        self.begin_step(3);
        self.wait_ci(pushed)?;
        self.begin_step(5);
        self.pr_checks()?;
        self.workflow_id()?;
        self.ci_verify()?;
        let cand = self.candidate.clone();
        self.fork_remote_ok(&cand)?;
        self.merge_settings(&cand)?;
        self.fetch_base()?;
        self.recheck(&cand)?;
        self.merge_and_confirm()?;
        self.begin_step(6);
        let reports_after_merge = self.archive_reports_and_remove_worktree();
        self.deadline = None;
        if let Some(reports_dir) = reports_after_merge {
            println!(
                "Reports: {}",
                String::from_utf8_lossy(&path_bytes(&reports_dir))
            );
        }
        let merge_md = self.local.join("merge.md");
        let record_body = format!(
            "Pull request: #{}\nCandidate: {}\nMerged: {}\n{}\n",
            self.number, self.candidate, self.merge_sha, self.audit_line
        );
        if fs::write(&merge_md, record_body).is_ok() {
            println!(
                "Merge record: {}",
                String::from_utf8_lossy(&path_bytes(&merge_md))
            );
        } else {
            warn(&format!(
                "the merge record could not be written in {}",
                String::from_utf8_lossy(&path_bytes(&self.local))
            ));
        }
        self.fast_forward_main()?;
        println!("Verdict: merged");
        println!("Next: none");
        Ok(0)
    }
}

fn step_plan(mode: Mode, ci_wait_secs: u64) -> Vec<crate::text::steps::Step> {
    let prepare = crate::text::steps::Step::new("prepare", "check out and rebase", None);
    let audit = crate::text::steps::Step::new(
        "audit",
        "audit-2 and lead read the diff",
        Some("a few minutes".to_string()),
    );
    if mode == Mode::AuditOnly {
        return vec![prepare, audit];
    }
    vec![
        prepare,
        audit,
        crate::text::steps::Step::new("push the candidate to the fork", "", None),
        crate::text::steps::Step::new("approve waiting CI runs", "", None),
        crate::text::steps::Step::new(
            "wait for CI",
            "",
            Some(crate::text::steps::limit(ci_wait_secs)),
        ),
        crate::text::steps::Step::new("merge on GitHub", "", None),
        crate::text::steps::Step::new("update local main", "", None),
    ]
}

pub(crate) fn extract_ci_wait_seconds(val: Option<&J>) -> u64 {
    let Some(v) = val else {
        return 1800;
    };
    let Some(J::Num(raw)) = v
        .fields()
        .and_then(|_| v.get("receive"))
        .and_then(|r| r.get("ci_wait_seconds"))
    else {
        return 1800;
    };
    let Ok(n) = raw.parse::<f64>() else {
        return 1800;
    };
    if (1.0..=2_147_483_647.0).contains(&n) && n == n.floor() {
        n as u64
    } else {
        1800
    }
}

pub(crate) fn warn(msg: &str) {
    let mut err = io::stderr().lock();
    let _ = writeln!(err, "blt-loop: warning: {msg}");
}

fn loop_command_str(loop_name: &[u8]) -> Vec<u8> {
    if let Some(dir) = env::var_os("BLT_DIR")
        && !dir.is_empty()
    {
        let mut out = b"BLT_DIR=".to_vec();
        out.extend_from_slice(&quote(dir.as_encoded_bytes(), false));
        out.push(b' ');
        out.extend_from_slice(loop_name);
        out
    } else {
        loop_name.to_vec()
    }
}

fn filter_path() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(raw) = env::var_os("PATH") {
        for dir in env::split_paths(&raw) {
            if dir.is_absolute() {
                out.push(dir);
            }
        }
    }
    out
}

fn retry_usage_cmd(cmd: &[u8], mode: Mode) -> Vec<u8> {
    let mut out = cmd.to_vec();
    out.extend_from_slice(b" receive N");
    if mode == Mode::AuditOnly {
        out.extend_from_slice(b" --audit-only");
    }
    out
}

fn refuse_usage(cmd: &[u8], mode: Mode) -> u8 {
    let mut err = io::stderr().lock();
    let _ = writeln!(
        err,
        "blt-loop: usage: blt-loop receive N [--no-audit|--audit-only]"
    );
    let _ = writeln!(err, "Verdict: not merged");
    let _ = err.write_all(b"Next: run ");
    let _ = err.write_all(&retry_usage_cmd(cmd, mode));
    let _ = err.write_all(b" with a pull request number\n");
    2
}

pub(crate) fn parse_number(arg: &[u8]) -> Option<String> {
    if arg.is_empty() || arg.len() > 10 || !arg.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let pos = arg.iter().position(|b| *b != b'0')?;
    let stripped = &arg[pos..];
    let text = std::str::from_utf8(stripped).ok()?;
    let n: u64 = text.parse().ok()?;
    (n <= 2_147_483_647).then(|| text.to_string())
}

pub(crate) fn valid_sha(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub(crate) fn valid_key(s: &str) -> bool {
    matches!(s.len(), 6 | 10)
        && s.bytes().next().is_some_and(|b| b.is_ascii_digit())
        && s.bytes().any(|b| (b'a'..=b'f').contains(&b))
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub(crate) fn clean_name(s: &str) -> bool {
    let Some((owner, repo)) = s.split_once('/') else {
        return false;
    };
    if repo.contains('/') {
        return false;
    }
    let ok_seg = |seg: &str| {
        !seg.is_empty()
            && seg != "."
            && seg != ".."
            && seg
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    };
    ok_seg(owner) && ok_seg(repo)
}

pub(crate) fn parse_url(url: &str) -> Option<(String, String)> {
    let (host, rest) = if let Some(after) = url.strip_prefix("https://") {
        after.split_once('/')?
    } else if let Some(after) = url.strip_prefix("ssh://git@") {
        after.split_once('/')?
    } else {
        let after = url.strip_prefix("git@")?;
        after.split_once(':')?
    };
    if host.is_empty()
        || host.starts_with(':')
        || host.ends_with(':')
        || host.contains("::")
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b':' | b'-'))
    {
        return None;
    }
    if let Some((_, port)) = host.split_once(':')
        && (port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let repo = rest.strip_suffix(".git").unwrap_or(rest);
    if !clean_name(repo) {
        return None;
    }
    Some((host.to_string(), repo.to_string()))
}

pub(crate) fn safe_line(raw: &[u8]) -> String {
    let mut collapsed = Vec::with_capacity(raw.len());
    let mut prev_space = false;
    for &b in raw {
        let ch = if b < 0x20 || b == 0x7f { b' ' } else { b };
        if ch.is_ascii_whitespace() {
            if !prev_space && !collapsed.is_empty() {
                collapsed.push(b' ');
            }
            prev_space = true;
        } else {
            collapsed.push(ch);
            prev_space = false;
        }
    }
    if collapsed.last() == Some(&b' ') {
        collapsed.pop();
    }
    let s = String::from_utf8_lossy(&collapsed);
    s.chars().take(240).collect()
}

pub(crate) fn sanitize_display(text: &str) -> String {
    text.chars()
        .map(|c| {
            let code = c as u32;
            if code <= 0x08 || (0x0b..=0x1f).contains(&code) || (0x7f..=0x9f).contains(&code) {
                '?'
            } else {
                c
            }
        })
        .collect()
}

pub(crate) fn now_utc_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
}

pub(crate) fn valid_iso8601_utc(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return false;
    }
    let digits = |slice: &[u8]| -> Option<u32> {
        if !slice.iter().all(u8::is_ascii_digit) {
            return None;
        }
        std::str::from_utf8(slice).ok()?.parse().ok()
    };
    let (Some(y), Some(m), Some(d), Some(hh), Some(mm), Some(ss)) = (
        digits(&b[0..4]),
        digits(&b[5..7]),
        digits(&b[8..10]),
        digits(&b[11..13]),
        digits(&b[14..16]),
        digits(&b[17..19]),
    ) else {
        return false;
    };
    if !(1..=12).contains(&m) || hh > 23 || mm > 59 || ss > 59 {
        return false;
    }
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let max_d = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        _ => return false,
    };
    (1..=max_d).contains(&d)
}

pub fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let loop_name = issue::loop_name(self_path);
    let cmd = loop_command_str(&loop_name);
    let mut mode = Mode::Take;
    if args.is_empty() {
        let path_dirs = filter_path();
        let Ok(tmp) = exec::make_temp_dir("blt-loop-receive-") else {
            return Ok(2);
        };
        let mut retry = cmd.clone();
        retry.extend_from_slice(b" receive");
        let _signals = Signals::install();
        let mut rx = Receive::new(
            loop_name,
            cmd,
            retry,
            String::new(),
            Mode::Take,
            path_dirs,
            tmp,
        );
        let res = rx.list();
        drop(rx);
        return Ok(match res {
            Ok(code) => code,
            Err(err) => err.code(),
        });
    }
    if !matches!(args.len(), 1 | 2) {
        return Ok(refuse_usage(&cmd, mode));
    }
    if args.len() == 2 {
        match args[1].as_encoded_bytes() {
            b"--no-audit" => mode = Mode::NoAudit,
            b"--audit-only" => mode = Mode::AuditOnly,
            _ => return Ok(refuse_usage(&cmd, mode)),
        }
    }
    let Some(number) = parse_number(args[0].as_encoded_bytes()) else {
        return Ok(refuse_usage(&cmd, mode));
    };
    let path_dirs = filter_path();
    let Ok(tmp) = exec::make_temp_dir("blt-loop-receive-") else {
        return Ok(2);
    };
    let mut retry = cmd.clone();
    retry.extend_from_slice(b" receive ");
    retry.extend_from_slice(number.as_bytes());
    if mode == Mode::AuditOnly {
        retry.extend_from_slice(b" --audit-only");
    }
    let _signals = Signals::install();
    let mut rx = Receive::new(loop_name, cmd, retry, number, mode, path_dirs, tmp);
    let res = rx.execute();
    drop(rx);
    match res {
        Ok(code) => Ok(code),
        Err(err) => Ok(err.code()),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        clean_name, extract_ci_wait_seconds, parse_number, parse_url, safe_line, valid_iso8601_utc,
        valid_key, valid_sha,
    };
    use crate::json;

    #[test]
    fn extract_ci_wait_seconds_parses_valid_numbers_or_defaults() {
        assert_eq!(extract_ci_wait_seconds(None), 1800);
        let p = |s: &str| json::stream(s.as_bytes()).unwrap().remove(0);
        assert_eq!(extract_ci_wait_seconds(Some(&p("{}"))), 1800);
        assert_eq!(
            extract_ci_wait_seconds(Some(&p("{\"receive\":{\"ci_wait_seconds\":900}}"))),
            900
        );
        assert_eq!(
            extract_ci_wait_seconds(Some(&p("{\"receive\":{\"ci_wait_seconds\":900.0}}"))),
            900
        );
        assert_eq!(
            extract_ci_wait_seconds(Some(&p("{\"receive\":{\"ci_wait_seconds\":9e2}}"))),
            900
        );
        assert_eq!(
            extract_ci_wait_seconds(Some(&p("{\"receive\":{\"ci_wait_seconds\":1.5}}"))),
            1800
        );
        assert_eq!(
            extract_ci_wait_seconds(Some(&p("{\"receive\":{\"ci_wait_seconds\":0}}"))),
            1800
        );
    }

    #[test]
    fn parse_number_validates_positive_i32_range() {
        assert_eq!(parse_number(b"7").as_deref(), Some("7"));
        assert_eq!(parse_number(b"007").as_deref(), Some("7"));
        assert_eq!(parse_number(b"2147483647").as_deref(), Some("2147483647"));
        assert_eq!(parse_number(b""), None);
        assert_eq!(parse_number(b"0"), None);
        assert_eq!(parse_number(b"000"), None);
        assert_eq!(parse_number(b"2147483648"), None);
        assert_eq!(parse_number(b"99999999999"), None);
        assert_eq!(parse_number(b"-1"), None);
        assert_eq!(parse_number(b"7a"), None);
    }

    #[test]
    fn parse_url_and_clean_name_match_github_remotes() {
        assert_eq!(
            parse_url("https://github.com/OWNER/REPO.git"),
            Some(("github.com".to_string(), "OWNER/REPO".to_string()))
        );
        assert_eq!(
            parse_url("https://github.com:8443/OWNER/REPO"),
            Some(("github.com:8443".to_string(), "OWNER/REPO".to_string()))
        );
        assert_eq!(
            parse_url("ssh://git@github.com/OWNER/REPO.git"),
            Some(("github.com".to_string(), "OWNER/REPO".to_string()))
        );
        assert_eq!(
            parse_url("git@github.com:OWNER/REPO.git"),
            Some(("github.com".to_string(), "OWNER/REPO".to_string()))
        );
        assert_eq!(parse_url("http://github.com/OWNER/REPO.git"), None);
        assert_eq!(parse_url("https://:80/OWNER/REPO"), None);
        assert_eq!(parse_url("https://github.com:/OWNER/REPO"), None);
        assert_eq!(parse_url("https://github.com/a/b/c"), None);
        assert_eq!(parse_url("https://github.com/../REPO"), None);

        assert!(clean_name("owner/repo"));
        assert!(clean_name("a.b/c_d-1"));
        assert!(!clean_name("owner"));
        assert!(!clean_name("a/b/c"));
        assert!(!clean_name("./b"));
        assert!(!clean_name("a/.."));
        assert!(!clean_name("/b"));
        assert!(!clean_name("a b/c"));
    }

    #[test]
    fn safe_line_and_validators_enforce_format() {
        assert_eq!(safe_line(b"  hello\t\n\x07\x7fworld  "), "hello world");
        let long = vec![b'a'; 300];
        assert_eq!(safe_line(&long).chars().count(), 240);

        let good_sha = "0123456789abcdef0123456789abcdef01234567";
        assert!(valid_sha(good_sha));
        assert!(!valid_sha(&good_sha.to_uppercase()));
        assert!(!valid_sha("0123"));

        assert!(valid_key("1aaaaa"));
        assert!(valid_key("12345abcde"));
        assert!(!valid_key("aaaaaa"));
        assert!(!valid_key("123456"));
        assert!(!valid_key("1aaaa"));

        assert!(valid_iso8601_utc("2024-02-29T23:59:59Z"));
        assert!(valid_iso8601_utc("2000-02-29T00:00:00Z"));
        assert!(!valid_iso8601_utc("2025-02-29T00:00:00Z"));
        assert!(!valid_iso8601_utc("1900-02-29T00:00:00Z"));
        assert!(!valid_iso8601_utc("2024-13-01T00:00:00Z"));
    }
}
