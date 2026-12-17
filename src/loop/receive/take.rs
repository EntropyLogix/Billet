use super::audit::{ExtractedFinding, extract_findings};
use super::preflight::{check_whole_id, path_inside_root, paths_overlap};
use super::{Receive, ReceiveErr, safe_line, valid_iso8601_utc, valid_sha};
use crate::json::{self, J};
use crate::{os_from_bytes, path_bytes, quote};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::thread;
use std::time::{Duration, Instant};

type TreeEntries = std::collections::BTreeMap<Vec<u8>, (Vec<u8>, Vec<u8>)>;

enum RunIdentity {
    Match,
    Mismatch,
    Unclear,
}

fn shquote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for ch in s.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

fn fence_for(lines: &[String]) -> String {
    let joined = lines.join("\n");
    let mut max_run = 0usize;
    let mut cur = 0usize;
    for b in joined.bytes() {
        if b == b'`' {
            cur += 1;
            max_run = max_run.max(cur);
        } else {
            cur = 0;
        }
    }
    "`".repeat(max_run.max(2) + 1)
}

pub(crate) fn build_changes_comment(number: &str, key: &str, findings: &[String]) -> String {
    if key.is_empty() {
        let mut lines = vec![
            format!("Changes needed on pull request #{number}:"),
            String::new(),
        ];
        for f in findings {
            lines.push(format!("- {f}"));
        }
        return lines.join("\n");
    }
    let reason = shquote(&format!("Pull request #{number} needs changes"));
    let check_reopen = format!(
        "( issue_json=$(blt show {key} --json) && case \"${{issue_json%%,\\\"priority\\\":*}}\" in *'\"status\":\"closed\"'*) blt reopen {key} --reason {reason};; esac )"
    );
    let mut cmds = vec!["blt-loop sync".to_string(), check_reopen];
    for f in findings {
        let prefix = if f.starts_with('-') { "-- " } else { "" };
        cmds.push(format!("blt note {key} --by owner {prefix}{}", shquote(f)));
    }
    cmds.push(format!("/blt-loop work {key}"));
    cmds.push(format!("/blt-loop contribute {key}"));
    let fence = fence_for(&cmds);
    let mut lines = vec![
        format!("Changes needed on pull request #{number} (issue key `{key}`):"),
        String::new(),
        format!("{fence}sh"),
    ];
    lines.extend(cmds);
    lines.push(fence);
    lines.join("\n")
}

pub(crate) fn read_trimmed_stdin_line() -> String {
    let mut stdin = io::stdin().lock();
    let mut raw = Vec::new();
    let mut buf = [0u8; 1];
    while let Ok(1) = stdin.read(&mut buf) {
        if buf[0] == b'\n' {
            break;
        }
        raw.push(buf[0]);
    }
    let s = String::from_utf8_lossy(&raw);
    s.trim_matches(|c: char| c.is_ascii_whitespace() || c == '\x0b' || c == '\x0c')
        .to_string()
}

fn run_failed_msg(run: &J) -> Option<(String, String)> {
    if !run.get("status").is_some_and(|s| s.is("completed")) {
        return None;
    }
    let concl = run.get("conclusion");
    if concl.is_some_and(|c| c.is("action_required") || c.is("success")) {
        return None;
    }
    let id = check_whole_id(run.get("id"))?;
    let why = match concl {
        None | Some(J::Null) => "null".to_string(),
        Some(J::Str(s)) => s.clone(),
        Some(other) => other.tojson(),
    };
    Some((id, why))
}

fn run_is_done(run: &J) -> bool {
    run.get("status").is_some_and(|s| s.is("completed"))
        && !run
            .get("conclusion")
            .is_some_and(|c| c.is("action_required"))
}

fn run_needs_approval(run: &J) -> Option<String> {
    let action_req = run.get("status").is_some_and(|s| s.is("action_required"))
        || (run.get("status").is_some_and(|s| s.is("completed"))
            && run
                .get("conclusion")
                .is_some_and(|c| c.is("action_required")));
    if action_req {
        check_whole_id(run.get("id"))
    } else {
        None
    }
}

fn evaluate_pr_checks(runs: &[J], statuses: &[J], candidate: &str) -> Result<&'static str, ()> {
    for run in runs {
        if run.fields().is_none()
            || !run.get("head_sha").is_some_and(|s| s.is(candidate))
            || run.get("status").and_then(J::str).is_none()
        {
            return Err(());
        }
    }
    let mut latest: Vec<(String, &str)> = Vec::new();
    for st in statuses {
        if st.fields().is_none() {
            return Ok("bad data");
        }
        let Some(ctx) = st.get("context").and_then(J::str).filter(|c| !c.is_empty()) else {
            return Ok("bad data");
        };
        let Some(state) = st.get("state").and_then(J::str) else {
            return Ok("bad data");
        };
        let lower = ctx.to_lowercase();
        if !latest.iter().any(|(seen, _)| *seen == lower) {
            latest.push((lower, state));
        }
    }
    if runs.is_empty() && statuses.is_empty() {
        return Ok("no checks");
    }
    if runs
        .iter()
        .any(|r| !r.get("status").is_some_and(|s| s.is("completed")))
        || latest.iter().any(|(_, state)| *state == "pending")
    {
        return Ok("pending");
    }
    let runs_ok = runs.iter().all(|r| {
        r.get("conclusion")
            .and_then(J::str)
            .is_some_and(|c| matches!(c, "success" | "neutral" | "skipped"))
    });
    let statuses_ok = latest.iter().all(|(_, state)| *state == "success");
    if runs_ok && statuses_ok {
        Ok("green")
    } else {
        Ok("not green")
    }
}

fn parse_workflow_runs(val: &J) -> Result<Vec<J>, &'static str> {
    let Some(runs) = val
        .fields()
        .and_then(|_| val.get("workflow_runs"))
        .and_then(J::arr)
    else {
        return Err("unexpected");
    };
    if val.get("total_count").and_then(J::num) != Some(runs.len() as f64) {
        return Err("incomplete");
    }
    Ok(runs.to_vec())
}

impl Receive {
    pub(crate) fn changes_needed_take(&mut self) -> Result<ReceiveErr, ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        println!("Verdict: changes needed");
        self.print_audit_findings();
        let items = extract_findings(&self.lead_out);
        let round_dir_bytes = self
            .round_dir
            .as_deref()
            .map(path_bytes)
            .unwrap_or_default();
        let round_dir_str = String::from_utf8_lossy(&round_dir_bytes).into_owned();
        for item in &items {
            if let ExtractedFinding::Bad(bad) = item {
                return Err(self.stop(
                    &format!("a finding of the lead auditor is not three nonempty strings: {bad}"),
                    &format!("a person reviews the reports in {round_dir_str}"),
                    Some("changes needed"),
                ));
            }
        }
        let findings: Vec<String> = items
            .into_iter()
            .filter_map(|item| match item {
                ExtractedFinding::Ok(text) => Some(text),
                ExtractedFinding::Bad(_) => None,
            })
            .collect();
        if findings.is_empty() {
            return Err(self.stop(
                "the lead auditor asks for changes, but gave no findings.",
                &format!("a person reviews the reports in {round_dir_str}"),
                Some("changes needed"),
            ));
        }
        let comment = build_changes_comment(&self.number, &self.contract_key, &findings);
        {
            let mut out = io::stdout().lock();
            let _ = writeln!(out, "Comment:");
            for line in comment.split('\n') {
                let _ = writeln!(out, "  {line}");
            }
            let _ = writeln!(out, "Post this comment? Type yes.");
            let _ = out.flush();
        }
        let answer = read_trimmed_stdin_line();
        if answer != "yes" {
            return Err(self.stop(
                "the lead auditor asks for changes; the comment was not posted (the answer was not yes).",
                &format!("the author fixes the findings, or run {retry} in a terminal and answer yes to post the comment"),
                Some("changes needed"),
            ));
        }
        let head = self.head.clone();
        self.fork_remote_ok(&head)?;
        self.recheck(&head)?;
        self.post_pr_comment(&comment)?;
        Ok(self.stop(
            "the lead auditor asks for changes.",
            &format!("the author fixes the findings, then run {retry} again"),
            Some("changes needed"),
        ))
    }

    pub(crate) fn post_pr_comment(&self, comment: &str) -> Result<(), ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let out = self.gh_run(
            &self.main,
            &[
                OsString::from("pr"),
                OsString::from("comment"),
                OsString::from(&self.number),
                OsString::from("--repo"),
                OsString::from(format!("{}/{}", self.host, self.repo)),
                OsString::from("--body"),
                OsString::from(comment),
            ],
            &[],
        )?;
        if out.code == 124 {
            return Err(self.timed_out("gh"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!("gh pr comment failed: {}", safe_line(&out.stderr)),
                &format!("fix the cause, then run {retry} again"),
                None,
            ));
        }
        println!("Posted the comment on pull request {}.", self.number);
        Ok(())
    }

    fn list_runs(&mut self) -> Result<Vec<J>, ReceiveErr> {
        let cand = self.candidate.clone();
        self.recheck(&cand)?;
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let (_, val) = self.gh_api(
            &format!("repos/{}/actions/workflows/ci.yml/runs", self.repo),
            &[
                "--method",
                "GET",
                "-f",
                "event=pull_request",
                "-f",
                &format!("head_sha={cand}"),
                "-f",
                "per_page=100",
            ],
        )?;
        parse_workflow_runs(&val).map_err(|kind| {
            let msg = if kind == "incomplete" {
                "the list of ci runs is not complete; receive cannot prove it."
            } else {
                "GitHub returned unexpected ci data."
            };
            self.stop(msg, &format!("run {retry} again"), None)
        })
    }

    fn run_identity(&self, run: &J) -> Result<RunIdentity, ReceiveErr> {
        match run.get("pull_requests") {
            None | Some(J::Null) => {}
            Some(J::Arr(prs)) => {
                if !prs.is_empty() {
                    if prs.len() != 1 {
                        return Ok(RunIdentity::Unclear);
                    }
                    let l = &prs[0];
                    if l.fields().is_none() {
                        return Ok(RunIdentity::Unclear);
                    }
                    let Some(pr_num) = l.get("number").and_then(J::num) else {
                        return Ok(RunIdentity::Unclear);
                    };
                    let want_num = self.number.parse::<f64>().unwrap_or(-1.0);
                    if pr_num != want_num {
                        return Ok(RunIdentity::Mismatch);
                    }
                    let head = l.get("head").filter(|v| v.fields().is_some());
                    let base = l.get("base").filter(|v| v.fields().is_some());
                    let head_repo = head
                        .and_then(|h| h.get("repo"))
                        .filter(|v| v.fields().is_some());
                    let base_repo = base
                        .and_then(|b| b.get("repo"))
                        .filter(|v| v.fields().is_some());
                    let (Some(head), Some(base), Some(head_repo), Some(base_repo)) =
                        (head, base, head_repo, base_repo)
                    else {
                        return Ok(RunIdentity::Unclear);
                    };
                    let fid = self.fork_id.parse::<f64>().unwrap_or(-1.0);
                    let bid = self.base_id.parse::<f64>().unwrap_or(-1.0);
                    let ok = head.get("sha").is_some_and(|v| v.is(&self.candidate))
                        && head.get("ref").is_some_and(|v| v.is(&self.fork_ref))
                        && head_repo.get("id").and_then(J::num) == Some(fid)
                        && base.get("ref").is_some_and(|v| v.is(&self.base_name))
                        && base_repo.get("id").and_then(J::num) == Some(bid);
                    return Ok(if ok {
                        RunIdentity::Match
                    } else {
                        RunIdentity::Mismatch
                    });
                }
            }
            Some(_) => return Ok(RunIdentity::Unclear),
        }
        if valid_sha(&self.now_merge_commit_sha)
            && let Some(suite_id) = check_whole_id(run.get("check_suite_id"))
        {
            let suite_num = suite_id.parse::<f64>().unwrap_or(-1.0);
            if let Ok(c_out) = self.gh_api_raw(
                &format!(
                    "repos/{}/git/commits/{}",
                    self.repo, self.now_merge_commit_sha
                ),
                &[],
            ) && c_out.code == 0
                && let Some(mut c_vals) = json::stream(&c_out.stdout)
                && c_vals.len() == 1
            {
                let commit_obj = c_vals.remove(0);
                let parents_match =
                    commit_obj
                        .get("parents")
                        .and_then(J::arr)
                        .is_some_and(|parents| {
                            let shas: Vec<Option<&str>> = parents
                                .iter()
                                .filter(|p| p.fields().is_some())
                                .map(|p| p.get("sha").and_then(J::str))
                                .collect();
                            shas.len() == 2
                                && shas[0] == Some(self.base.as_str())
                                && shas[1] == Some(self.candidate.as_str())
                        });
                if parents_match
                    && let Ok(s_out) = self.gh_api_raw(
                        &format!(
                            "repos/{}/commits/{}/check-suites",
                            self.repo, self.now_merge_commit_sha
                        ),
                        &["--method", "GET", "-f", "per_page=100"],
                    )
                    && s_out.code == 0
                    && let Some(mut s_vals) = json::stream(&s_out.stdout)
                    && s_vals.len() == 1
                {
                    let suites_obj = s_vals.remove(0);
                    if suites_obj.fields().is_some()
                        && let Some(suites) = suites_obj.get("check_suites").and_then(J::arr)
                        && suites_obj.get("total_count").and_then(J::num)
                            == Some(suites.len() as f64)
                        && suites.iter().any(|cs| {
                            cs.get("id").and_then(J::num) == Some(suite_num)
                                && cs
                                    .get("app")
                                    .and_then(|a| a.get("slug"))
                                    .is_some_and(|s| s.is("github-actions"))
                        })
                    {
                        return Ok(RunIdentity::Match);
                    }
                }
            }
        }
        let owner = self
            .fork_name
            .split_once('/')
            .map(|(o, _)| o)
            .unwrap_or(&self.fork_name);
        let pulls = self.gh_api_pages(
            &format!("repos/{}/pulls", self.repo),
            &[
                "--method",
                "GET",
                "-f",
                "state=all",
                "-f",
                &format!("head={owner}:{}", self.fork_ref),
                "-f",
                "per_page=100",
            ],
        )?;
        if pulls.len() != 1 {
            return Ok(RunIdentity::Unclear);
        }
        let p = &pulls[0];
        let want_num = self.number.parse::<f64>().unwrap_or(-1.0);
        let fid = self.fork_id.parse::<f64>().unwrap_or(-1.0);
        let bid = self.base_id.parse::<f64>().unwrap_or(-1.0);
        let run_created = run.get("created_at").and_then(J::str).unwrap_or("");
        let ok = p.fields().is_some()
            && p.get("head")
                .and_then(|h| h.get("repo"))
                .and_then(|r| r.get("id"))
                .and_then(J::num)
                == Some(fid)
            && p.get("head")
                .and_then(|h| h.get("ref"))
                .is_some_and(|r| r.is(&self.fork_ref))
            && p.get("head")
                .and_then(|h| h.get("sha"))
                .is_some_and(|s| s.is(&self.candidate))
            && p.get("number").and_then(J::num) == Some(want_num)
            && p.get("state").is_some_and(|s| s.is("open"))
            && p.get("base")
                .and_then(|b| b.get("ref"))
                .is_some_and(|r| r.is(&self.base_name))
            && p.get("base")
                .and_then(|b| b.get("repo"))
                .and_then(|r| r.get("id"))
                .and_then(J::num)
                == Some(bid)
            && valid_iso8601_utc(run_created)
            && valid_iso8601_utc(&self.now_created_at)
            && run_created >= self.now_created_at.as_str();
        Ok(if ok {
            RunIdentity::Match
        } else {
            RunIdentity::Unclear
        })
    }

    fn proven(&mut self, runs: &[J]) -> Result<Vec<J>, ReceiveErr> {
        self.ci_unclear = false;
        let wid = self
            .workflow_id
            .as_deref()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(-1.0);
        let p2 = format!(".github/workflows/ci.yml@refs/pull/{}/merge", self.number);
        let fid = self.fork_id.parse::<f64>().unwrap_or(-1.0);
        let bid = self.base_id.parse::<f64>().unwrap_or(-1.0);
        let mut out = Vec::new();
        for run in runs {
            if run.fields().is_none()
                || run.get("workflow_id").and_then(J::num) != Some(wid)
                || !match run.get("path") {
                    None | Some(J::Null) => true,
                    Some(J::Str(p)) => p == ".github/workflows/ci.yml" || p == &p2,
                    _ => false,
                }
                || !run.get("event").is_some_and(|e| e.is("pull_request"))
                || !run.get("head_sha").is_some_and(|s| s.is(&self.candidate))
                || run
                    .get("head_repository")
                    .and_then(|r| r.get("id"))
                    .and_then(J::num)
                    != Some(fid)
                || !run.get("head_branch").is_some_and(|b| b.is(&self.fork_ref))
                || run
                    .get("repository")
                    .and_then(|r| r.get("id"))
                    .and_then(J::num)
                    != Some(bid)
                || check_whole_id(run.get("id")).is_none()
            {
                continue;
            }
            match self.run_identity(run)? {
                RunIdentity::Match => out.push(run.clone()),
                RunIdentity::Mismatch => {}
                RunIdentity::Unclear => self.ci_unclear = true,
            }
        }
        Ok(out)
    }

    fn ci_check(&self, proven: &[J]) -> Result<(), ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let ids: BTreeSet<String> = proven
            .iter()
            .filter_map(|r| check_whole_id(r.get("id")))
            .collect();
        if ids.len() != proven.len() {
            return Err(self.stop(
                &format!("the ci runs of pull request {} are not clear.", self.number),
                "a person looks at the ci runs",
                None,
            ));
        }
        if self.ci_unclear && !proven.is_empty() {
            return Err(self.stop(
                "ci for this head is not clear.",
                "a person looks at the ci runs",
                None,
            ));
        }
        if proven.is_empty() {
            return Err(self.stop(
                &format!(
                    "there is no ci run for the head of pull request {}.",
                    self.number
                ),
                &format!("run {retry} again when ci has run"),
                None,
            ));
        }
        if let Some((id, why)) = proven.iter().find_map(run_failed_msg) {
            return Err(self.stop(
                &format!("ci run {id} ended with {why}."),
                &format!("a person looks at the ci run, then run {retry} again"),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn ci_inspect(&mut self) -> Result<(), ReceiveErr> {
        let runs = self.list_runs()?;
        let proven = self.proven(&runs)?;
        self.ci_check(&proven)?;
        if proven.iter().all(|r| {
            r.get("status").is_some_and(|s| s.is("completed"))
                && r.get("conclusion").is_some_and(|c| c.is("success"))
        }) {
            self.pr_checks()?;
        }
        Ok(())
    }

    fn start_wait_step(&mut self, started: &mut bool) {
        if *started {
            return;
        }
        *started = true;
        self.current_step = 4;
        if let Some(step) = self.steps.get(4) {
            println!("{}", crate::text::steps::line(4, self.steps.len(), step));
        }
    }

    pub(crate) fn wait_ci(&mut self, pushed: bool) -> Result<(), ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let mut waiting_started = false;
        loop {
            if !waiting_started {
                self.current_step = 4;
            }
            let runs = match self.list_runs() {
                Ok(runs) => runs,
                Err(err) => {
                    self.start_wait_step(&mut waiting_started);
                    return Err(err);
                }
            };
            let proven = match self.proven(&runs) {
                Ok(proven) => proven,
                Err(err) => {
                    self.start_wait_step(&mut waiting_started);
                    return Err(err);
                }
            };
            let ids: BTreeSet<String> = proven
                .iter()
                .filter_map(|r| check_whole_id(r.get("id")))
                .collect();
            if ids.len() != proven.len() {
                self.start_wait_step(&mut waiting_started);
                return Err(self.stop(
                    &format!("the ci runs of pull request {} are not clear.", self.number),
                    "a person looks at the ci runs",
                    None,
                ));
            }
            if self.ci_unclear && !proven.is_empty() {
                self.start_wait_step(&mut waiting_started);
                return Err(self.stop(
                    "ci for this head is not clear.",
                    "a person looks at the ci runs",
                    None,
                ));
            }
            if proven.is_empty() && !pushed {
                self.start_wait_step(&mut waiting_started);
                return Err(self.stop(
                    &format!(
                        "there is no ci run for the head of pull request {}.",
                        self.number
                    ),
                    &format!("run {retry} again when ci has run"),
                    None,
                ));
            }
            if let Some((id, why)) = proven.iter().find_map(run_failed_msg) {
                self.start_wait_step(&mut waiting_started);
                return Err(self.stop(
                    &format!("ci run {id} ended with {why}."),
                    &format!("a person looks at the ci run, then run {retry} again"),
                    None,
                ));
            }
            if !waiting_started {
                self.current_step = 3;
            }
            let waiting_ids: Vec<String> = proven.iter().filter_map(run_needs_approval).collect();
            for wc_id in waiting_ids {
                if self.approved_runs.contains(&wc_id) {
                    continue;
                }
                let cand = self.candidate.clone();
                self.merge_settings(&cand)?;
                self.workflow_id()?;
                self.recheck(&cand)?;
                self.fork_remote_ok(&cand)?;
                let out = self.gh_api_raw(
                    &format!("repos/{}/actions/runs/{wc_id}/approve", self.repo),
                    &["--method", "POST"],
                )?;
                if out.code == 124 {
                    return Err(self.stop(
                        &format!(
                            "the approval of ci run {wc_id} did not answer in time; the approval may already be on GitHub."
                        ),
                        &format!("check pull request {} on GitHub", self.number),
                        None,
                    ));
                }
                if out.code != 0 {
                    return Err(self.stop(
                        &format!(
                            "the approval of ci run {wc_id} failed: {}",
                            safe_line(&out.stderr)
                        ),
                        &format!("approve it on GitHub, then run {retry} again"),
                        None,
                    ));
                }
                self.approved_runs.insert(wc_id.clone());
                println!("Approved CI: {wc_id}");
            }
            self.start_wait_step(&mut waiting_started);
            let done = proven.iter().filter(|r| run_is_done(r)).count();
            if self.deadline.is_some_and(|dl| Instant::now() >= dl) {
                return Err(self.timed_out("ci"));
            }
            if !proven.is_empty() && done == proven.len() {
                return Ok(());
            }
            let sleep_end = Instant::now() + Duration::from_secs(1);
            while Instant::now() < sleep_end {
                self.check_sig()?;
                let step = sleep_end
                    .saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(50));
                if !step.is_zero() {
                    thread::sleep(step);
                }
            }
        }
    }

    pub(crate) fn ci_verify(&mut self) -> Result<(), ReceiveErr> {
        let runs = self.list_runs()?;
        let proven = self.proven(&runs)?;
        self.ci_check(&proven)?;
        let done = proven.iter().filter(|r| run_is_done(r)).count();
        if done != proven.len() {
            return Err(self.stop(
                &format!("pull request {} has checks that still run.", self.number),
                &format!(
                    "wait for them, then run {} again",
                    String::from_utf8_lossy(&self.retry)
                ),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn pr_checks(&self) -> Result<(), ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let commit_ep = format!("repos/{}/commits/{}", self.repo, self.candidate);
        let raw_runs = self.gh_api_paginate(
            &format!("{commit_ep}/check-runs"),
            &[
                "--method",
                "GET",
                "-f",
                "filter=latest",
                "-f",
                "per_page=100",
            ],
        )?;
        let bad_runs = || {
            self.stop(
                "GitHub returned unexpected check run data.",
                &format!("run {retry} again"),
                None,
            )
        };
        let pages = json::stream(&raw_runs).ok_or_else(bad_runs)?;
        if pages.is_empty() {
            return Err(bad_runs());
        }
        let Some(first_count) = pages[0].get("total_count").and_then(J::num) else {
            return Err(bad_runs());
        };
        let mut runs = Vec::new();
        for page in &pages {
            let Some(arr) = page
                .fields()
                .and_then(|_| page.get("check_runs"))
                .and_then(J::arr)
            else {
                return Err(bad_runs());
            };
            if page.get("total_count").and_then(J::num) != Some(first_count) {
                return Err(bad_runs());
            }
            runs.extend(arr.iter().cloned());
        }
        if first_count != runs.len() as f64 {
            return Err(bad_runs());
        }
        let statuses = self.gh_api_pages(
            &format!("{commit_ep}/statuses"),
            &["--method", "GET", "-f", "per_page=100"],
        )?;
        let result =
            evaluate_pr_checks(&runs, &statuses, &self.candidate).map_err(|()| bad_runs())?;
        match result {
            "green" => Ok(()),
            "no checks" => Err(self.stop(
                &format!(
                    "GitHub has no check results for the head of pull request {}.",
                    self.number
                ),
                &format!("wait for checks, then run {retry} again"),
                None,
            )),
            "pending" => Err(self.stop(
                &format!("pull request {} has checks that still run.", self.number),
                &format!("wait for them, then run {retry} again"),
                None,
            )),
            "not green" => Err(self.stop(
                &format!(
                    "pull request {} has a check that is not green.",
                    self.number
                ),
                &format!("a person looks at the checks, then run {retry} again"),
                None,
            )),
            _ => Err(self.stop(
                "GitHub returned unexpected commit status data.",
                &format!("run {retry} again"),
                None,
            )),
        }
    }

    pub(crate) fn lease_push(&self) -> Result<(), ReceiveErr> {
        let wt = self.wt.as_ref().unwrap();
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let lease = format!(
            "--force-with-lease=refs/heads/{}:{}",
            self.fork_ref, self.head
        );
        let url = format!("https://{}/{}.git", self.host, self.fork_name);
        let spec = format!("{}:refs/heads/{}", self.candidate, self.fork_ref);
        let out = self.git_in_dir(
            wt,
            &[
                OsString::from("push"),
                OsString::from("--porcelain"),
                OsString::from(lease),
                OsString::from(url),
                OsString::from(spec),
            ],
        )?;
        if out.code == 0 {
            println!(
                "Pushed: {}/{} {} {} -> {}",
                self.host, self.fork_name, self.fork_ref, self.head, self.candidate
            );
            return Ok(());
        }
        if out.code == 124 {
            return Err(self.stop(
                "the push to the fork did not answer in time; the push may already be on GitHub.",
                &format!("check pull request {} on GitHub", self.number),
                None,
            ));
        }
        Err(self.stop(
            &format!(
                "the push to the fork failed; receive did not merge. {}",
                safe_line(&out.stderr)
            ),
            &format!("fix the cause, then run {retry} again"),
            None,
        ))
    }

    pub(crate) fn wait_own_pushed_head(&mut self) -> Result<(), ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let ep = format!("repos/{}/pulls/{}", self.repo, self.number);
        loop {
            let (_, val) = self.gh_api(&ep, &[])?;
            self.check_live_pr(&val)?;
            if self.now_sha == self.candidate {
                break;
            }
            if self.now_sha != self.head {
                return Err(self.stop(
                    &format!(
                        "the head of pull request {} moved outside this run.",
                        self.number
                    ),
                    &format!("run {retry} again"),
                    None,
                ));
            }
            if self.deadline.is_some_and(|dl| Instant::now() >= dl) {
                return Err(self.stop(
                    "GitHub did not show the pushed head in time.",
                    &format!("check the pull request, then run {retry} again"),
                    None,
                ));
            }
            let sleep_end = Instant::now() + Duration::from_secs(1);
            while Instant::now() < sleep_end {
                self.check_sig()?;
                let step = sleep_end
                    .saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(50));
                if !step.is_zero() {
                    thread::sleep(step);
                }
            }
        }
        let cand = self.candidate.clone();
        self.fork_remote_ok(&cand)
    }

    pub(crate) fn fetch_base(&self) -> Result<(), ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let out = self.git_run(
            &self.main,
            &[
                "fetch".into(),
                "--no-tags".into(),
                "--no-recurse-submodules".into(),
                "origin".into(),
                format!("refs/heads/{}", self.base_name).into(),
            ],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!("git fetch origin failed: {}", safe_line(&out.stderr)),
                &format!("fix the cause (access to origin), then run {retry} again"),
                None,
            ));
        }
        let fetched = self.git_out(
            &self.main,
            "git rev-parse FETCH_HEAD",
            &["rev-parse".into(), "FETCH_HEAD".into()],
        )?;
        if fetched != self.base {
            return Err(self.stop(
                &format!("{} on origin moved during the run.", self.base_name),
                &format!("run {retry} again"),
                None,
            ));
        }
        if !self.git_ok(
            &self.main,
            &[
                "merge-base".into(),
                "--is-ancestor".into(),
                fetched.into(),
                self.candidate.clone().into(),
            ],
        )? {
            return Err(self.stop(
                &format!(
                    "{} on origin is not an ancestor of the pull request head.",
                    self.base_name
                ),
                &format!("run {retry} again"),
                None,
            ));
        }
        Ok(())
    }

    pub(crate) fn merge_and_confirm(&mut self) -> Result<(), ReceiveErr> {
        self.check_main_operation()?;
        let out = self.gh_run(
            &self.main,
            &[
                OsString::from("pr"),
                OsString::from("merge"),
                OsString::from(&self.number),
                OsString::from("--repo"),
                OsString::from(format!("{}/{}", self.host, self.repo)),
                OsString::from("--rebase"),
                OsString::from("--match-head-commit"),
                OsString::from(&self.candidate),
            ],
            &[],
        )?;
        self.deadline = None;
        let mut confirmed_sha = None;
        if let Ok(pr_out) =
            self.gh_api_raw(&format!("repos/{}/pulls/{}", self.repo, self.number), &[])
            && pr_out.code == 0
            && let Some(mut vals) = json::stream(&pr_out.stdout)
            && vals.len() == 1
        {
            let v = vals.remove(0);
            let want_num = self.number.parse::<f64>().unwrap_or(-1.0);
            let fid = self.fork_id.parse::<f64>().unwrap_or(-1.0);
            let bid = self.base_id.parse::<f64>().unwrap_or(-1.0);
            if v.fields().is_some()
                && v.get("number").and_then(J::num) == Some(want_num)
                && matches!(v.get("merged"), Some(J::Bool(true)))
                && v.get("head")
                    .and_then(|h| h.get("sha"))
                    .is_some_and(|s| s.is(&self.candidate))
                && v.get("head")
                    .and_then(|h| h.get("ref"))
                    .is_some_and(|r| r.is(&self.fork_ref))
                && v.get("head")
                    .and_then(|h| h.get("repo"))
                    .and_then(|r| r.get("full_name"))
                    .is_some_and(|n| n.is(&self.fork_name))
                && v.get("head")
                    .and_then(|h| h.get("repo"))
                    .and_then(|r| r.get("id"))
                    .and_then(J::num)
                    == Some(fid)
                && v.get("base")
                    .and_then(|b| b.get("ref"))
                    .is_some_and(|r| r.is(&self.base_name))
                && v.get("base")
                    .and_then(|b| b.get("repo"))
                    .and_then(|r| r.get("full_name"))
                    .is_some_and(|n| n.is(&self.repo))
                && v.get("base")
                    .and_then(|b| b.get("repo"))
                    .and_then(|r| r.get("id"))
                    .and_then(J::num)
                    == Some(bid)
                && let Some(msha) = v.get("merge_commit_sha").and_then(J::str)
                && valid_sha(msha)
            {
                confirmed_sha = Some(msha.to_string());
            }
        }
        let Some(msha) = confirmed_sha else {
            if out.code == 124 {
                return Err(self.stop(
                    "gh pr merge did not answer in time; the pull request may already be merged.",
                    &format!("check pull request {} on GitHub", self.number),
                    None,
                ));
            }
            if out.code != 0 {
                return Err(self.stop(
                    &format!(
                        "gh pr merge failed: {}; the pull request may already be merged.",
                        safe_line(&out.stderr)
                    ),
                    &format!("check pull request {} on GitHub", self.number),
                    None,
                ));
            }
            return Err(self.stop(
                "receive cannot confirm the merge; the pull request may already be merged.",
                &format!("check pull request {} on GitHub", self.number),
                None,
            ));
        };
        self.merged = true;
        self.merge_sha = msha;
        println!("Merged: #{}", self.number);
        Ok(())
    }

    pub(crate) fn ff_line(&self) -> Vec<u8> {
        let mut out = b"on ".to_vec();
        out.extend_from_slice(&quote(self.base_name.as_bytes(), false));
        out.extend_from_slice(b" in ");
        out.extend_from_slice(&quote(&path_bytes(&self.main), false));
        out.extend_from_slice(b", run git pull --ff-only origin ");
        out.extend_from_slice(&quote(
            format!("refs/heads/{}", self.base_name).as_bytes(),
            false,
        ));
        out
    }

    pub(crate) fn ff_stop(&self, msg: &str, next: Option<&[u8]>) -> ReceiveErr {
        println!("Main: not fast-forwarded: {msg}");
        let full_msg = format!("the pull request is merged, but {msg}");
        match next {
            Some(custom) => self.stop_bytes(full_msg.as_bytes(), custom, Some("merged")),
            None => self.stop_bytes(full_msg.as_bytes(), &self.ff_line(), Some("merged")),
        }
    }

    fn check_main_ff(
        &self,
        pr_range: Option<(&str, &str)>,
        main_range: Option<(&str, &str)>,
    ) -> Result<(), ReceiveErr> {
        let branch_out = self.git_run(
            &self.main,
            &[
                "symbolic-ref".into(),
                "-q".into(),
                "--short".into(),
                "HEAD".into(),
            ],
            None,
        )?;
        let branch = if branch_out.code == 0 {
            String::from_utf8_lossy(&branch_out.stdout)
                .trim_end_matches('\n')
                .to_string()
        } else {
            String::new()
        };
        if branch != self.base_name {
            return Err(self.ff_stop(&format!("the checkout left {}.", self.base_name), None));
        }
        self.check_main_operation()?;
        self.check_main_changes_with(pr_range, main_range, true)?;
        let tip_out = self.git_run(&self.main, &["rev-parse".into(), "HEAD".into()], None)?;
        let tip = if tip_out.code == 0 {
            String::from_utf8_lossy(&tip_out.stdout)
                .trim_end_matches('\n')
                .to_string()
        } else {
            String::new()
        };
        if tip != self.main_tip {
            return Err(self.ff_stop(
                &format!("{} moved while receive ran.", self.base_name),
                None,
            ));
        }
        if self.find_running_session_key()?.is_some() {
            return Err(self.ff_stop("a blt-loop session runs.", None));
        }
        if !self.origin_unchanged()? {
            return Err(self.ff_stop("the url of origin changed during the run.", None));
        }
        Ok(())
    }

    fn changed_paths_between(&self, a: &str, b: &str) -> Result<Vec<Vec<u8>>, ReceiveErr> {
        let out = self.git_run(
            &self.main,
            &[
                OsString::from("diff"),
                OsString::from("--name-only"),
                OsString::from("-z"),
                OsString::from("--no-renames"),
                OsString::from("--no-ext-diff"),
                OsString::from("--no-textconv"),
                OsString::from(a),
                OsString::from(b),
                OsString::from("--"),
            ],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.ff_stop(
                &format!("git diff failed: {}", safe_line(&out.stderr)),
                None,
            ));
        }
        Ok(out
            .stdout
            .split(|b| *b == 0)
            .filter(|path| !path.is_empty())
            .map(<[u8]>::to_vec)
            .collect())
    }

    fn nested_roots_for(&self, paths: &[Vec<u8>]) -> Result<Option<Vec<Vec<u8>>>, ReceiveErr> {
        let mut roots: BTreeSet<Vec<u8>> = BTreeSet::new();
        for path in paths {
            for index in 0..path.len() {
                if path[index] != b'/' || index == 0 {
                    continue;
                }
                let prefix = &path[..index];
                if self.is_nested_checkout_root(prefix)? {
                    roots.insert(prefix.to_vec());
                }
            }
            if self.is_nested_checkout_root(path)? {
                let trimmed = path.strip_suffix(b"/").unwrap_or(path);
                roots.insert(trimmed.to_vec());
            }
        }
        let roots: Vec<Vec<u8>> = roots.into_iter().collect();
        for root in &roots {
            for path in paths {
                if paths_overlap(path, root) && !path_inside_root(path, root) {
                    return Ok(None);
                }
            }
        }
        Ok(Some(roots))
    }

    fn tree_entries(&self, rev: &str) -> Result<Option<TreeEntries>, ReceiveErr> {
        let out = self.git_run(
            &self.main,
            &[
                OsString::from("ls-tree"),
                OsString::from("-r"),
                OsString::from("-z"),
                OsString::from(rev),
            ],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Ok(None);
        }
        let mut entries = std::collections::BTreeMap::new();
        for record in out.stdout.split(|b| *b == 0) {
            if record.is_empty() {
                continue;
            }
            let Some(tab) = record.iter().position(|b| *b == b'\t') else {
                return Ok(None);
            };
            let mut fields = record[..tab].split(|b| *b == b' ');
            let (Some(mode), Some(_kind), Some(oid), None) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                return Ok(None);
            };
            entries.insert(record[tab + 1..].to_vec(), (mode.to_vec(), oid.to_vec()));
        }
        Ok(Some(entries))
    }

    fn seed_nested_for_merge(
        &self,
        fetched: &str,
        roots: &[Vec<u8>],
    ) -> Result<Option<Vec<Vec<u8>>>, ReceiveErr> {
        if roots.is_empty() {
            return Ok(Some(Vec::new()));
        }
        let Some(new_entries) = self.tree_entries(fetched)? else {
            return Ok(None);
        };
        let Some(old_entries) = self.tree_entries(&self.main_tip)? else {
            return Ok(None);
        };
        let mut seeds: Vec<(Vec<u8>, Vec<u8>, Vec<u8>)> = Vec::new();
        for (path, (mode, oid)) in &new_entries {
            if !roots.iter().any(|root| path_inside_root(path, root)) {
                continue;
            }
            if old_entries.get(path) == Some(&(mode.clone(), oid.clone())) {
                continue;
            }
            seeds.push((mode.clone(), oid.clone(), path.clone()));
        }
        for path in old_entries.keys() {
            if !roots.iter().any(|root| path_inside_root(path, root)) {
                continue;
            }
            if !new_entries.contains_key(path) {
                return Ok(None);
            }
        }
        if seeds.is_empty() {
            return Ok(Some(Vec::new()));
        }
        let mut index_info = Vec::new();
        for (mode, oid, path) in &seeds {
            index_info.extend_from_slice(mode);
            index_info.push(b' ');
            index_info.extend_from_slice(oid);
            index_info.extend_from_slice(b" 0\t");
            index_info.extend_from_slice(path);
            index_info.push(0);
        }
        let out = self.git_run(
            &self.main,
            &[
                OsString::from("update-index"),
                OsString::from("-z"),
                OsString::from("--index-info"),
            ],
            Some(&index_info),
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Ok(None);
        }
        let paths: Vec<Vec<u8>> = seeds.iter().map(|(_, _, path)| path.clone()).collect();
        if !self.set_nested_skip(&paths, true)? {
            self.clean_seeded_paths(&paths);
            return Ok(None);
        }
        Ok(Some(paths))
    }

    fn set_nested_skip(&self, paths: &[Vec<u8>], skip: bool) -> Result<bool, ReceiveErr> {
        let mut input = Vec::new();
        for path in paths {
            input.extend_from_slice(path);
            input.push(0);
        }
        let flag = if skip {
            "--skip-worktree"
        } else {
            "--no-skip-worktree"
        };
        let out = self.git_run(
            &self.main,
            &[
                OsString::from("update-index"),
                OsString::from(flag),
                OsString::from("-z"),
                OsString::from("--stdin"),
            ],
            Some(&input),
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        Ok(out.code == 0)
    }

    fn clean_seeded_paths(&self, paths: &[Vec<u8>]) {
        for path in paths {
            let _ = self.git_run(
                &self.main,
                &[
                    OsString::from("update-index"),
                    OsString::from("--force-remove"),
                    OsString::from("--"),
                    os_from_bytes(path),
                ],
                None,
            );
        }
    }

    pub(crate) fn fast_forward_main(&self) -> Result<(), ReceiveErr> {
        self.check_main_ff(None, None)?;
        let fetch_out = self.git_run(
            &self.main,
            &[
                "fetch".into(),
                "--no-tags".into(),
                "--no-recurse-submodules".into(),
                "origin".into(),
                format!("refs/heads/{}", self.base_name).into(),
            ],
            None,
        )?;
        if fetch_out.code != 0 {
            return Err(self.ff_stop(
                &format!("the fetch failed: {}", safe_line(&fetch_out.stderr)),
                None,
            ));
        }
        let fh_out = self.git_run(&self.main, &["rev-parse".into(), "FETCH_HEAD".into()], None)?;
        let fetched = if fh_out.code == 0 {
            String::from_utf8_lossy(&fh_out.stdout)
                .trim_end_matches('\n')
                .to_string()
        } else {
            String::new()
        };
        if !valid_sha(&fetched) {
            return Err(self.ff_stop("the fetch returned no commit.", None));
        }
        for anc in [&self.merge_sha, &self.base, &self.main_tip] {
            let ok = self
                .git_run(
                    &self.main,
                    &[
                        "merge-base".into(),
                        "--is-ancestor".into(),
                        anc.clone().into(),
                        fetched.clone().into(),
                    ],
                    None,
                )?
                .code
                == 0;
            if !ok {
                return Err(self.ff_stop("origin does not offer a fast-forward.", None));
            }
        }
        self.check_main_ff(
            Some((&self.audit_base, &self.candidate)),
            Some((&self.main_tip, &fetched)),
        )?;
        let incoming = self.changed_paths_between(&self.main_tip, &fetched)?;
        let Some(roots) = self.nested_roots_for(&incoming)? else {
            return Err(self.ff_stop("main has changes that are not committed.", None));
        };
        let Some(seeded) = self.seed_nested_for_merge(&fetched, &roots)? else {
            return Err(self.ff_stop("main has changes that are not committed.", None));
        };
        let merge_out = self.git_run(
            &self.main,
            &["merge".into(), "--ff-only".into(), fetched.clone().into()],
            None,
        )?;
        if merge_out.code != 0 {
            self.clean_seeded_paths(&seeded);
            return Err(self.ff_stop(
                &format!("the fast-forward failed: {}", safe_line(&merge_out.stderr)),
                None,
            ));
        }
        if !seeded.is_empty() && !self.set_nested_skip(&seeded, false)? {
            return Err(self.ff_stop("the nested checkout could not be left as it was.", None));
        }
        println!("Main: fast-forwarded to {fetched}");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{build_changes_comment, evaluate_pr_checks, parse_workflow_runs};
    use crate::json::J;

    #[test]
    fn build_changes_comment_handles_key_and_non_key_cases() {
        let with_key = build_changes_comment(
            "7",
            "2bbbbb",
            &[
                "src/a.rs:1: bug; fix.".into(),
                "-flag: bad 'quote' and ```; ok.".into(),
            ],
        );
        assert!(
            with_key
                .starts_with("Changes needed on pull request #7 (issue key `2bbbbb`):\n\n````sh\n")
        );
        assert!(with_key.contains("blt-loop sync\n"));
        assert!(with_key.contains("blt reopen 2bbbbb --reason 'Pull request #7 needs changes'"));
        assert!(with_key.contains("blt note 2bbbbb --by owner 'src/a.rs:1: bug; fix.'\n"));
        assert!(
            with_key.contains(
                "blt note 2bbbbb --by owner -- '-flag: bad '\\''quote'\\'' and ```; ok.'\n"
            )
        );
        assert!(with_key.ends_with("\n/blt-loop work 2bbbbb\n/blt-loop contribute 2bbbbb\n````"));

        let no_key = build_changes_comment("8", "", &["src/b.rs:1: bad; fix.".into()]);
        assert_eq!(
            no_key,
            "Changes needed on pull request #8:\n\n- src/b.rs:1: bad; fix."
        );
    }

    #[test]
    fn evaluate_pr_checks_deduplicates_statuses_case_insensitively() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let run = |status: &str, concl: &str| {
            J::Obj(vec![
                ("head_sha".into(), J::Str(sha.into())),
                ("status".into(), J::Str(status.into())),
                ("conclusion".into(), J::Str(concl.into())),
            ])
        };
        let status = |ctx: &str, state: &str| {
            J::Obj(vec![
                ("context".into(), J::Str(ctx.into())),
                ("state".into(), J::Str(state.into())),
            ])
        };
        assert_eq!(evaluate_pr_checks(&[], &[], sha), Ok("no checks"));
        assert_eq!(
            evaluate_pr_checks(
                &[run("completed", "neutral")],
                &[status("CI/Test", "success"), status("ci/test", "failure")],
                sha
            ),
            Ok("green")
        );
        assert_eq!(
            evaluate_pr_checks(
                &[run("completed", "success")],
                &[status("CI/Test", "pending"), status("ci/test", "success")],
                sha
            ),
            Ok("pending")
        );
        assert_eq!(
            evaluate_pr_checks(
                &[run("completed", "skipped")],
                &[status("lint", "failure")],
                sha
            ),
            Ok("not green")
        );
    }

    #[test]
    fn parse_workflow_runs_checks_shape_and_total_count() {
        assert_eq!(parse_workflow_runs(&J::Null), Err("unexpected"));
        let mismatch = J::Obj(vec![
            ("total_count".into(), J::Num("2".into())),
            ("workflow_runs".into(), J::Arr(vec![J::Obj(vec![])])),
        ]);
        assert_eq!(parse_workflow_runs(&mismatch), Err("incomplete"));
        let ok = J::Obj(vec![
            ("total_count".into(), J::Num("1".into())),
            ("workflow_runs".into(), J::Arr(vec![J::Obj(vec![])])),
        ]);
        assert_eq!(parse_workflow_runs(&ok).unwrap().len(), 1);
    }
}
