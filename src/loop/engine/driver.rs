use crate::close_lock;
use crate::engine::{self, CruisePaths, Mode, Stop, StoppedInfo};
use crate::issue::{self, Issue};
use crate::report;
use crate::session::{self, Run, Setting};
use crate::session_state::{self, SessionState};
use crate::status;
use crate::{fingerprint, os_from_bytes, path_bytes};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

const NO_START_REASON: &str = "the session wrote no log and no exit code.";

struct IssueState {
    id: String,
    issue: Issue,
    queue_ids: Vec<String>,
}

struct Driver {
    mode: Mode,
    root: PathBuf,
    blt_dir: Option<Vec<u8>>,
    loop_name: Vec<u8>,
    self_path: PathBuf,
    paths: Option<CruisePaths>,
    run_id: Option<String>,
    parallel: usize,
    allow_peak: bool,
    issues: Vec<IssueState>,
    retired: bool,
}

#[derive(Debug)]
struct RunGone;

impl std::fmt::Display for RunGone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the cruise run changed")
    }
}

impl std::error::Error for RunGone {}

fn run_gone() -> io::Error {
    io::Error::other(RunGone)
}

fn is_run_gone(error: &io::Error) -> bool {
    error.get_ref().is_some_and(|inner| inner.is::<RunGone>())
}

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let Some((mode, rest)) = args.split_first() else {
        return Ok(2);
    };
    let driver = match mode.as_encoded_bytes() {
        b"work" => {
            let Some(id) = rest.first() else {
                return Ok(2);
            };
            let here = issue::working_dir_and_tools().map_err(|_| io::Error::other("cwd"))?;
            let (root, blt_dir) = issue::locate(&here).map_err(|_| io::Error::other("locate"))?;
            let issue = issue::load_at(id.as_os_str(), root.clone(), blt_dir.clone())
                .map_err(|_| io::Error::other("load issue"))?;
            let state = SessionState::new(&issue);
            engine::driver_write_pid(&engine::work_pid_path(&state))?;
            Driver {
                mode: Mode::Work,
                root: issue.root.clone(),
                blt_dir: issue.blt_dir.clone(),
                loop_name: issue::loop_name(self_path),
                self_path: self_path.to_path_buf(),
                paths: None,
                run_id: None,
                parallel: 1,
                allow_peak: false,
                issues: vec![IssueState {
                    id: issue.id.clone(),
                    issue,
                    queue_ids: Vec::new(),
                }],
                retired: false,
            }
        }
        b"cruise" => {
            let here = issue::working_dir_and_tools().map_err(|_| io::Error::other("cwd"))?;
            let (root, blt_dir) = issue::locate(&here).map_err(|_| io::Error::other("locate"))?;
            let paths = CruisePaths::new(&root);
            let run_id = if let Some(value) = rest.first() {
                let text = value.to_string_lossy().trim().to_string();
                (!text.is_empty()).then_some(text)
            } else {
                engine::read_run_id(&paths)
            };
            let wrote = engine::in_run(&paths, run_id.as_deref(), None, || {
                if paths.end.is_file() {
                    return Ok(false);
                }
                engine::driver_write_pid(&paths.pid)?;
                Ok(true)
            })?;
            if wrote != Some(true) {
                return Ok(0);
            }
            engine::pause_at_gate("BLT_LOOP_TEST_DRIVER_START_GATE");
            let settings = engine::read_settings(&paths.settings);
            let parallel = engine::setting_value(&settings, "parallel")
                .parse::<usize>()
                .ok()
                .filter(|n| (1..=99).contains(n))
                .unwrap_or(1);
            let allow_peak = engine::setting_value(&settings, "allow_peak") == "1";
            Driver {
                mode: Mode::Cruise,
                root: root.clone(),
                blt_dir: blt_dir.clone(),
                loop_name: issue::loop_name(self_path),
                self_path: self_path.to_path_buf(),
                paths: Some(paths),
                run_id,
                parallel,
                allow_peak,
                issues: Vec::new(),
                retired: false,
            }
        }
        _ => return Ok(2),
    };
    driver.run()?;
    Ok(0)
}

impl Driver {
    fn run(mut self) -> io::Result<()> {
        loop {
            let ended = match self.mode {
                Mode::Work => self.tick_work()?,
                Mode::Cruise => match self.tick_cruise() {
                    Ok(ended) => ended,
                    Err(error) if is_run_gone(&error) => return Ok(()),
                    Err(error) => return Err(error),
                },
            };
            if ended || self.retired {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn in_own_run<T>(&self, f: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        let Some(paths) = &self.paths else {
            return f();
        };
        match engine::in_run(paths, self.run_id.as_deref(), None, f)? {
            Some(value) => Ok(value),
            None => Err(run_gone()),
        }
    }

    fn ensure_run(&self) -> io::Result<()> {
        if self.paths.is_none() {
            return Ok(());
        }
        self.in_own_run(|| Ok(()))
    }

    fn append_events(&self, events: &Path, bytes: &[u8]) -> io::Result<()> {
        self.in_own_run(|| engine::append_events(events, bytes))
    }

    fn append_stop_block(
        &self,
        state: &SessionState,
        events: &Path,
        id: &str,
        stop: &Stop,
    ) -> io::Result<()> {
        self.in_own_run(|| engine::append_stop_block(state, events, id, stop))
    }

    fn tick_work(&mut self) -> io::Result<bool> {
        if self.issues.is_empty() {
            return Ok(true);
        }
        self.clear_reworked_closer_stop(0)?;
        let state = SessionState::new(&self.issues[0].issue);
        if self.issue_terminal(&state) && state.run_kind() != "work" {
            return Ok(true);
        }
        let events = engine::work_events_path(&state);
        self.drive_issue(0, &events)?;
        if self.retired {
            return Ok(false);
        }
        let state = SessionState::new(&self.issues[0].issue);
        if self.issue_terminal(&state) && state.run_kind() != "work" {
            return Ok(true);
        }
        let run_state = state.run_state();
        if matches!(run_state.as_str(), "closed" | "stopped" | "ended") {
            let end = engine::work_end_path(&state);
            if !end.is_file() {
                let ids = vec![self.issues[0].id.clone()];
                let out = self.end_events(&ids)?;
                engine::append_events(&events, &out)?;
                fs::write(&end, b"1\n")?;
            }
            if run_state != "ended" {
                state.set_run_value("state", "ended")?;
            }
            return Ok(true);
        }
        Ok(false)
    }

    fn tick_cruise(&mut self) -> io::Result<bool> {
        let paths = self
            .paths
            .as_ref()
            .cloned()
            .ok_or_else(|| io::Error::other("cruise paths"))?;
        let Some(ids) = engine::in_run(&paths, self.run_id.as_deref(), None, || {
            engine::with_queue_lock(&paths, || engine::read_queue(&paths))
        })?
        else {
            return Ok(true);
        };
        for queued in &ids {
            if self
                .issues
                .iter()
                .any(|item| &item.id == queued || item.queue_ids.iter().any(|id| id == queued))
            {
                continue;
            }
            let issue = issue::load_at(OsStr::new(queued), self.root.clone(), self.blt_dir.clone())
                .map_err(|_| io::Error::other("load issue"))?;
            let canonical = issue.id.clone();
            if let Some(existing) = self.issues.iter_mut().find(|item| item.id == canonical) {
                existing.queue_ids.push(queued.clone());
            } else {
                self.issues.push(IssueState {
                    id: canonical,
                    issue,
                    queue_ids: vec![queued.clone()],
                });
            }
        }
        self.issues.retain_mut(|item| {
            item.queue_ids.retain(|id| ids.contains(id));
            !item.queue_ids.is_empty()
        });
        self.issues.sort_by_key(|item| {
            item.queue_ids
                .iter()
                .filter_map(|queued| ids.iter().position(|id| id == queued))
                .min()
                .unwrap_or(usize::MAX)
        });
        for idx in 0..self.issues.len() {
            self.clear_reworked_closer_stop(idx)?;
        }
        let events = paths.events.clone();
        self.in_own_run(|| -> io::Result<()> {
            for item in &self.issues {
                let state = SessionState::new(&item.issue);
                let Some(stop) = engine::active_stop(&item.issue, &state) else {
                    continue;
                };
                let block = engine::render_stop_block(&item.id, &stop);
                if !engine::stop_block_announced(&state, &stop, &events, &block) {
                    engine::append_stop_block(&state, &events, &item.id, &stop)?;
                }
            }
            Ok(())
        })?;
        if self.issues.is_empty() {
            return self.finish_cruise(&paths, &events);
        }
        let count = self.issues.len();
        let mut active_places = 0usize;
        for idx in 0..count {
            let issue = self.issues[idx].issue.clone();
            let state = SessionState::new(&issue);
            if self.issue_active_place(&issue, &state)? {
                active_places += 1;
            }
        }
        for idx in 0..count {
            let issue = self.issues[idx].issue.clone();
            let state = SessionState::new(&issue);
            if self.issue_terminal(&state) || self.issue_at_stop(&issue, &state) {
                continue;
            }
            if self.issue_has_running(&state) {
                self.start_due_extras(idx, &events)?;
                if self.retired {
                    return Ok(false);
                }
                continue;
            }
            if engine::answer_path(&state).is_file() {
                continue;
            }
            let was_active = self.issue_active_place(&issue, &state)?;
            let waiting = self.issue_waiting_close(&state);
            if waiting && active_places >= self.parallel {
                continue;
            }
            if !was_active && !waiting {
                continue;
            }
            self.drive_issue(idx, &events)?;
            if self.retired {
                return Ok(false);
            }
            let issue = self.issues[idx].issue.clone();
            let after = SessionState::new(&issue);
            let now_active = self.issue_active_place(&issue, &after)?;
            if was_active && !now_active {
                active_places = active_places.saturating_sub(1);
            } else if !was_active && now_active {
                active_places += 1;
            }
        }
        let mut candidates: Vec<usize> = Vec::new();
        for idx in 0..count {
            let issue = self.issues[idx].issue.clone();
            let state = SessionState::new(&issue);
            if self.issue_terminal(&state) || self.issue_at_stop(&issue, &state) {
                continue;
            }
            if self.issue_has_running(&state) {
                continue;
            }
            if self.issue_active_place(&issue, &state)? {
                continue;
            }
            if self.issue_waiting_close(&state) {
                continue;
            }
            candidates.push(idx);
        }
        candidates.sort_by_key(|&idx| {
            let state = SessionState::new(&self.issues[idx].issue);
            let answered = self.issue_answered(&state);
            (if answered { 0 } else { 1 }, idx)
        });
        let mut free = self.parallel.saturating_sub(active_places);
        for idx in candidates {
            if free == 0 {
                break;
            }
            let issue = self.issues[idx].issue.clone();
            let state = SessionState::new(&issue);
            if self.issue_terminal(&state) || self.issue_at_stop(&issue, &state) {
                continue;
            }
            self.drive_issue(idx, &events)?;
            if self.retired {
                return Ok(false);
            }
            let issue = self.issues[idx].issue.clone();
            let after = SessionState::new(&issue);
            if self.issue_active_place(&issue, &after)? {
                free = free.saturating_sub(1);
            }
        }
        let mut all_terminal = true;
        for idx in 0..count {
            let state = SessionState::new(&self.issues[idx].issue);
            if !self.issue_terminal(&state) {
                all_terminal = false;
            }
        }
        if all_terminal {
            return self.finish_cruise(&paths, &events);
        }
        Ok(false)
    }

    fn finish_cruise(&self, paths: &CruisePaths, events: &Path) -> io::Result<bool> {
        engine::pause_before_finish_check();
        let Some(result) = engine::in_run(paths, self.run_id.as_deref(), None, || {
            engine::with_queue_lock(paths, || -> io::Result<bool> {
                if paths.end.is_file() {
                    return Ok(true);
                }
                let queue = engine::read_queue(paths);
                let unknown = queue
                    .iter()
                    .any(|id| !self.issues.iter().any(|item| item.queue_ids.contains(id)));
                if unknown {
                    return Ok(false);
                }
                for id in &queue {
                    let live =
                        issue::load_at(OsStr::new(id), self.root.clone(), self.blt_dir.clone())
                            .ok()
                            .is_some_and(|issue| !self.issue_terminal(&SessionState::new(&issue)));
                    if live {
                        return Ok(false);
                    }
                }
                let roster = engine::read_roster(paths);
                let out = self.end_events(&roster)?;
                engine::append_events(events, &out)?;
                fs::write(&paths.end, b"1\n")?;
                Ok(true)
            })
        })?
        else {
            return Ok(true);
        };
        result
    }

    fn issue_terminal(&self, state: &SessionState) -> bool {
        let other_mode = match self.mode {
            Mode::Work => "cruise",
            Mode::Cruise => "work",
        };
        state.run_value("kind").as_deref() == Some(other_mode)
            || matches!(state.run_state().as_str(), "closed" | "stopped" | "ended")
    }

    fn issue_at_stop(&self, issue: &Issue, state: &SessionState) -> bool {
        engine::active_stop(issue, state).is_some() && !engine::answer_path(state).is_file()
    }

    fn issue_has_running(&self, state: &SessionState) -> bool {
        state
            .session_dirs()
            .iter()
            .any(|dir| !engine::session_is_foreign(state, dir) && state.session_running(dir))
    }

    fn issue_waiting_close(&self, state: &SessionState) -> bool {
        engine::progress_get(state, "waiting-close").is_some_and(|value| !value.is_empty())
            && !self.issue_has_running(state)
    }

    fn issue_waiting_agent(&self, state: &SessionState) -> bool {
        engine::waiting_agent(state).is_some() && !self.issue_has_running(state)
    }

    fn issue_waiting_external(&self, state: &SessionState) -> bool {
        engine::waiting_external(state).is_some() && !self.issue_has_running(state)
    }

    fn issue_waiting_peak(&self, issue: &Issue, state: &SessionState) -> bool {
        engine::peak_wait_pending(issue, state, &self.loop_name)
    }

    fn issue_role_busy(&self, state: &SessionState, role_key: &str, round: &str) -> bool {
        state.session_dirs().iter().any(|dir| {
            let info = dir.join("info");
            !engine::session_is_foreign(state, dir)
                && issue::value(&info, "role").as_deref() == Some(role_key)
                && issue::value(&info, "round").as_deref() == Some(round)
                && !dir.join("engine_done").is_file()
        })
    }

    fn issue_answered(&self, state: &SessionState) -> bool {
        engine::answer_path(state).is_file()
            || engine::progress_get(state, "answered").as_deref() == Some("1")
    }

    fn issue_active_place(&self, issue: &Issue, state: &SessionState) -> io::Result<bool> {
        if self.issue_terminal(state) {
            return Ok(false);
        }
        if self.issue_at_stop(issue, state) {
            return Ok(false);
        }
        if self.issue_waiting_close(state) {
            return Ok(false);
        }
        if self.issue_waiting_agent(state)
            || self.issue_waiting_external(state)
            || (self.issue_waiting_peak(issue, state) && !self.issue_has_running(state))
        {
            return Ok(false);
        }
        if engine::answer_path(state).is_file() {
            return Ok(false);
        }
        let started = state
            .session_dirs()
            .iter()
            .any(|dir| !engine::session_is_foreign(state, dir))
            || engine::progress_get(state, "started").as_deref() == Some("1");
        Ok(started)
    }

    fn refresh_external_waits(&self, idx: usize, events: &Path) -> io::Result<()> {
        let issue = &self.issues[idx].issue;
        let state = SessionState::new(issue);
        for (key, _) in engine::progress_prefix(&state, "waiting-external-") {
            let Some(wait) = engine::parse_external_wait_key(&key) else {
                continue;
            };
            if engine::external_role_in_progress(issue, &state, &wait.role, &wait.round, true)
                .is_none()
            {
                engine::progress_set(&state, &key, "")?;
                let line = format!(
                    "Step: {} {}, round {}, wait ended\n",
                    engine::role_label(&wait.role),
                    issue.id,
                    wait.round
                );
                self.append_events(events, line.as_bytes())?;
            }
        }
        Ok(())
    }

    fn check_external_role(
        &self,
        issue: &Issue,
        state: &SessionState,
        role_key: &str,
        round: &str,
        events: &Path,
    ) -> io::Result<bool> {
        if engine::progress_get(state, &format!("allow-external-{role_key}-{round}")).as_deref()
            == Some("1")
        {
            return Ok(true);
        }
        let waiting_key = format!("waiting-external-{role_key}-{round}");
        let waiting = engine::progress_get(state, &waiting_key).is_some_and(|v| !v.is_empty());
        let Some(found) = engine::external_role_in_progress(issue, state, role_key, round, true)
        else {
            return Ok(!waiting);
        };
        if waiting {
            return Ok(false);
        }
        for dir in state.session_dirs() {
            if state.session_running(&dir) && !engine::session_belongs_to_run(state, &dir) {
                let info = dir.join("info");
                if issue::value(&info, "role").as_deref() == Some(role_key)
                    && issue::value(&info, "round").as_deref() == Some(round)
                    && let Some(name) = dir.file_name().and_then(OsStr::to_str)
                {
                    engine::record_external_session(state, name)?;
                }
            }
        }
        let stop = external_progress_stop(issue, &self.loop_name, &found);
        self.stop_issue(issue, state, events, &stop)?;
        Ok(false)
    }

    fn clear_reworked_closer_stop(&mut self, idx: usize) -> io::Result<()> {
        let current = self.issues[idx].issue.clone();
        let current_state = SessionState::new(&current);
        let Some(current_stop) = engine::active_stop(&current, &current_state) else {
            return Ok(());
        };
        if current_stop.kind != "failed" || current_stop.role.as_deref() != Some("closer") {
            return Ok(());
        }
        self.reload_issue(idx)?;
        let issue = self.issues[idx].issue.clone();
        let state = SessionState::new(&issue);
        let Some(stop) = engine::active_stop(&issue, &state) else {
            return Ok(());
        };
        if stop.kind != "failed"
            || stop.role.as_deref() != Some("closer")
            || !rework_requested_after_closer_started(&issue, &state, &stop.round)
        {
            return Ok(());
        }
        engine::clear_stop(&state);
        engine::progress_clear_prefix(&state, "waiting-agent-")?;
        engine::progress_clear_prefix(&state, engine::TOLD_AGENT_WAIT_PREFIX)?;
        engine::progress_set(&state, "answered", "1")?;
        let _ = close_lock::release_run(&issue.root, &issue.id);
        self.reload_issue(idx)
    }

    fn add_closer_rework_guidance(&self, issue: &Issue, stop: &mut Stop) {
        if stop.role.as_deref() == Some("closer") {
            stop.lines.push(format!(
                "Rework: blt rework {} --reason TEXT sends the issue back to the developer, and the run goes on with the next round.",
                issue.id
            ));
        }
    }

    fn gate_busy(&self, issue: &Issue, state: &SessionState) -> bool {
        !engine::table_settings(&state.table_bytes(), "gate").is_empty()
            && self.issue_role_busy(state, "gate", &format!("{:02}", issue.rounds))
    }

    fn gate_ended(&self, issue: &Issue, state: &SessionState) -> bool {
        if engine::table_settings(&state.table_bytes(), "gate").is_empty() {
            return true;
        }
        !self.gate_busy(issue, state)
            && matches!(
                status::gate_verdict_of(issue, issue.rounds).as_deref(),
                Some("no findings") | Some("changes needed")
            )
    }

    fn extras_may_start(&self, issue: &Issue, state: &SessionState) -> bool {
        self.gate_ended(issue, state)
            && status::gate_verdict_of(issue, issue.rounds).as_deref() != Some("changes needed")
    }

    fn start_due_extras(&mut self, idx: usize, events: &Path) -> io::Result<()> {
        let issue = self.issues[idx].issue.clone();
        let state = SessionState::new(&issue);
        if self.issue_terminal(&state)
            || self.issue_at_stop(&issue, &state)
            || engine::active_stop(&issue, &state).is_some()
            || engine::answer_path(&state).is_file()
        {
            return Ok(());
        }
        if status::next_step_kind(&issue, &self.loop_name) != status::NextStep::Lead {
            return Ok(());
        }
        let prepared = status::preparation_note(&issue.notes);
        if prepared.as_deref().and_then(status::prepared_auditors) != Some("extra") {
            return Ok(());
        }
        if !self.extras_may_start(&issue, &state) {
            return Ok(());
        }
        let round = format!("{:02}", issue.rounds);
        let pending = engine::pending_extra_roles(&issue, &state);
        let targets: Vec<String> = pending
            .into_iter()
            .filter(|key| !self.issue_role_busy(&state, key, &round))
            .collect();
        if targets.is_empty() {
            return Ok(());
        }
        let mut lock = engine::IssueLock::new(&state)?;
        self.ensure_run()?;
        self.refresh_external_waits(idx, events)?;
        if let Some(stop) = self.fingerprint_stop(&issue) {
            self.stop_issue(&issue, &state, events, &stop)?;
            return Ok(());
        }
        for key in targets {
            self.start_named_role(idx, &key, events, &mut lock)?;
        }
        Ok(())
    }

    fn end_events(&self, ids: &[String]) -> io::Result<Vec<u8>> {
        let mut closed = Vec::new();
        let mut stopped = Vec::new();
        for id in ids {
            let issue =
                match issue::load_at(OsStr::new(id), self.root.clone(), self.blt_dir.clone()) {
                    Ok(issue) => issue,
                    Err(_) => {
                        if let Some(item) = self.issues.iter().find(|item| &item.id == id) {
                            item.issue.clone()
                        } else {
                            continue;
                        }
                    }
                };
            let state = SessionState::new(&issue);
            match state.run_state().as_str() {
                "closed" => closed.push((id.clone(), issue, state)),
                "stopped" => stopped.push((id.clone(), state)),
                _ => {}
            }
        }
        let total = closed.len() + stopped.len();
        let mut out = Vec::new();
        let noun = if total == 1 { "issue" } else { "issues" };
        out.extend_from_slice(
            format!(
                "Run ended: {total} {noun}: {} closed, {} stopped\n",
                closed.len(),
                stopped.len()
            )
            .as_bytes(),
        );
        for (id, issue, state) in &closed {
            if let Ok(line) = fs::read_to_string(engine::statsline_path(state)) {
                out.extend_from_slice(line.trim_end_matches('\n').as_bytes());
                out.push(b'\n');
            } else {
                let result = report::render(issue);
                out.extend_from_slice(result.stats.line(id).as_bytes());
                out.push(b'\n');
            }
        }
        for (id, state) in &stopped {
            if let Some(info) = engine::read_stopped(state) {
                if info.answer.is_empty() {
                    out.extend_from_slice(
                        format!("{id}  stopped: {}, round {}\n", info.kind, info.round).as_bytes(),
                    );
                } else {
                    out.extend_from_slice(
                        format!(
                            "{id}  stopped: {}, round {} ({}: {}: {})\n",
                            info.kind, info.round, info.signer, info.answer, info.reason
                        )
                        .as_bytes(),
                    );
                }
            } else {
                out.extend_from_slice(format!("{id}  stopped\n").as_bytes());
            }
        }
        Ok(out)
    }

    fn reload_issue(&mut self, idx: usize) -> io::Result<()> {
        let issue = self.issues[idx].issue.clone();
        let reloaded = issue::load_at(
            OsStr::new(&issue.id),
            issue.root.clone(),
            issue.blt_dir.clone(),
        )
        .map_err(|_| io::Error::other("load issue"))?;
        self.issues[idx].issue = reloaded;
        Ok(())
    }

    fn pause_after_completed(&self) {
        let Some(path) = std::env::var_os("BLT_LOOP_TEST_PAUSE_FILE") else {
            return;
        };
        if std::path::Path::new(&path).is_file() {
            std::thread::sleep(Duration::from_millis(1500));
        }
    }

    fn pause_before_launch(&self) {
        engine::pause_at_gate("BLT_LOOP_TEST_LAUNCH_GATE");
        let Some(path) = std::env::var_os("BLT_LOOP_TEST_LAUNCH_PAUSE_FILE") else {
            return;
        };
        let _ = fs::write(PathBuf::from(path), b"1\n");
        std::thread::sleep(Duration::from_millis(2500));
    }

    fn drive_issue(&mut self, idx: usize, events: &Path) -> io::Result<()> {
        let state = SessionState::new(&self.issues[idx].issue);
        let mut lock = engine::IssueLock::new(&state)?;
        self.ensure_run()?;
        loop {
            let issue = self.issues[idx].issue.clone();
            let state = SessionState::new(&issue);
            if self.issue_terminal(&state) {
                return Ok(());
            }
            if engine::answer_path(&state).is_file() {
                self.process_answer(idx, events)?;
                return Ok(());
            }
            if engine::active_stop(&issue, &state).is_some() {
                return Ok(());
            }
            self.process_completed(idx, events)?;
            let issue = self.issues[idx].issue.clone();
            let state = SessionState::new(&issue);
            if self.issue_terminal(&state) {
                return Ok(());
            }
            if engine::active_stop(&issue, &state).is_some() {
                return Ok(());
            }
            if engine::answer_path(&state).is_file() {
                self.process_answer(idx, events)?;
                return Ok(());
            }
            self.pause_after_completed();
            if self.issue_has_running(&state) {
                return Ok(());
            }
            let unprocessed = state.session_dirs().into_iter().any(|dir| {
                !engine::session_is_foreign(&state, &dir)
                    && !state.session_running(&dir)
                    && !dir.join("engine_done").is_file()
            });
            if unprocessed {
                continue;
            }
            self.reload_issue(idx)?;
            let issue = self.issues[idx].issue.clone();
            let state = SessionState::new(&issue);
            if self.issue_terminal(&state) || engine::active_stop(&issue, &state).is_some() {
                return Ok(());
            }
            if engine::answer_path(&state).is_file() {
                self.process_answer(idx, events)?;
                return Ok(());
            }
            self.refresh_external_waits(idx, events)?;
            return self.decide_and_act(idx, events, &mut lock);
        }
    }

    fn process_answer(&mut self, idx: usize, events: &Path) -> io::Result<()> {
        self.reload_issue(idx)?;
        let issue = self.issues[idx].issue.clone();
        let state = SessionState::new(&issue);
        let Some(answer) = engine::read_answer(&state) else {
            return Ok(());
        };
        if answer.answer == "again"
            && answer.stop_kind == "failed"
            && let Some(role) = &answer.stop_role
        {
            self.mark_failed_start_done(&state, role, &answer.stop_round)?;
        }
        if engine::obsolete_changes_needed_answer(&issue, &answer) {
            engine::clear_answer(&state);
            if engine::read_stop(&state)
                .is_some_and(|stop| engine::stale_changes_needed_stop(&issue, &stop))
            {
                engine::clear_stop(&state);
            }
            return Ok(());
        }
        if self.mode == Mode::Cruise
            && answer.answer == "rework"
            && engine::answer_for_changes_needed_stop(&issue, &answer)
        {
            engine::record_changes_needed_rework(&state, &answer.stop_round)?;
        }
        engine::clear_answer(&state);
        engine::clear_stop(&state);
        engine::progress_clear_prefix(&state, "waiting-agent-")?;
        engine::progress_clear_prefix(&state, engine::TOLD_AGENT_WAIT_PREFIX)?;
        if answer.answer != "stop" {
            engine::progress_set(&state, "answered", "1")?;
        }
        match answer.answer.as_str() {
            "wait" => {
                if answer.stop_kind == "in progress"
                    && let Some(role) = &answer.stop_role
                {
                    let round = if answer.stop_round.is_empty() {
                        engine::role_round(&issue, role)
                    } else {
                        answer.stop_round.clone()
                    };
                    if let Some(found) =
                        engine::external_role_in_progress(&issue, &state, role, &round, true)
                    {
                        engine::progress_set(
                            &state,
                            &format!("waiting-external-{role}-{round}"),
                            &found.summary,
                        )?;
                        let line = format!(
                            "Step: {} {}, round {round}, waits for {}\n",
                            engine::role_label(role),
                            issue.id,
                            found.summary
                        );
                        self.append_events(events, line.as_bytes())?;
                    }
                    if role == "closer" {
                        engine::progress_set(&state, "waiting-close", "")?;
                    }
                }
                self.reload_issue(idx)?;
            }
            "again" => {
                if answer.stop_kind == "in progress"
                    && let Some(role) = &answer.stop_role
                {
                    let round = if answer.stop_round.is_empty() {
                        engine::role_round(&issue, role)
                    } else {
                        answer.stop_round.clone()
                    };
                    engine::progress_set(&state, &format!("waiting-external-{role}-{round}"), "")?;
                    engine::progress_set(&state, &format!("allow-external-{role}-{round}"), "1")?;
                    self.reload_issue(idx)?;
                    return Ok(());
                }
                if answer.stop_kind == "failed" && answer.stop_role.as_deref() == Some("rework") {
                    let round = if answer.stop_round.is_empty() {
                        format!("{:02}", issue.rounds)
                    } else {
                        answer.stop_round.clone()
                    };
                    self.rework_issue(idx, events, &round)?;
                    return Ok(());
                }
                if matches!(answer.stop_kind.as_str(), "failed" | "no agent left")
                    && let Some(role) = &answer.stop_role
                {
                    engine::progress_clear_prefix(&state, &used_prefix(role, &answer.stop_round))?;
                    engine::progress_clear_prefix(
                        &state,
                        &format!("used-{role}-{}-", answer.stop_round),
                    )?;
                    engine::progress_set(
                        &state,
                        &format!("retry-{role}-{}", answer.stop_round),
                        "0",
                    )?;
                    if role == "closer" {
                        let _ = close_lock::release_run(&issue.root, &issue.id);
                    }
                }
                self.reload_issue(idx)?;
            }
            "one-more-round" => {
                let old = state.run_value("limit").unwrap_or_default();
                let next = old.parse::<i64>().unwrap_or(3) + 1;
                state.set_run_value("limit", &next.to_string())?;
                self.reload_issue(idx)?;
            }
            "rework" => {
                if issue.status == "review" {
                    let round = if answer.stop_round.is_empty() {
                        format!("{:02}", issue.rounds)
                    } else {
                        answer.stop_round.clone()
                    };
                    self.rework_issue(idx, events, &round)?;
                } else {
                    self.reload_issue(idx)?;
                }
            }
            "one-more-audit" | "go-to-dev" | "prepare" => {
                self.reload_issue(idx)?;
            }
            "stop" => {
                let cruise_run_id = if self.mode == Mode::Cruise {
                    state.run_value("run-id")
                } else {
                    None
                };
                let info = StoppedInfo {
                    kind: answer.stop_kind.clone(),
                    round: answer.stop_round.clone(),
                    signer: self.mode.signer().to_string(),
                    answer: "stop".to_string(),
                    reason: answer.reason.clone(),
                };
                engine::write_stopped(&state, &info)?;
                state.set_run_value("state", "stopped")?;
                engine::progress_set(&state, "waiting-close", "")?;
                engine::peak_wait_clear(&state)?;
                if self.mode == Mode::Cruise {
                    engine::remove_from_cruise_queue(
                        &issue.root,
                        &issue.id,
                        cruise_run_id.as_deref(),
                    )?;
                }
                let _ = close_lock::release_run(&issue.root, &issue.id);
            }
            _ => {}
        }
        Ok(())
    }

    fn mark_failed_start_done(
        &self,
        state: &SessionState,
        role: &str,
        round: &str,
    ) -> io::Result<()> {
        for dir in state.session_dirs() {
            let info = dir.join("info");
            if !dir.join("engine_done").is_file()
                && session_state::session_failed_start(&dir)
                && issue::value(&info, "role").as_deref() == Some(role)
                && issue::value(&info, "round").as_deref() == Some(round)
            {
                self.mark_done(&dir)?;
            }
        }
        Ok(())
    }

    fn rework_issue(&mut self, idx: usize, events: &Path, round: &str) -> io::Result<()> {
        let issue = self.issues[idx].issue.clone();
        let state = SessionState::new(&issue);
        let reason = format!(
            "round {round}: see {}/review/round-{round}/decision.md",
            issue.docs
        );
        match engine::run_blt(&issue, &["rework", &issue.id, "--reason", &reason]) {
            Ok(()) => self.reload_issue(idx),
            Err(error) => {
                let detail = error.to_string().replace('\n', "; ");
                let mut stop = engine::answer_stop(
                    &issue,
                    &self.loop_name,
                    "failed",
                    "",
                    round,
                    vec![format!("Log: {detail}")],
                    &["again", "stop"],
                );
                stop.role = Some("rework".to_string());
                self.stop_issue(&issue, &state, events, &stop)
            }
        }
    }

    fn process_completed(&mut self, idx: usize, events: &Path) -> io::Result<()> {
        loop {
            let issue = self.issues[idx].issue.clone();
            let state = SessionState::new(&issue);
            if self.issue_terminal(&state) || engine::active_stop(&issue, &state).is_some() {
                return Ok(());
            }
            let dirs = state.session_dirs();
            let Some(dir) = dirs.into_iter().find(|dir| {
                !engine::session_is_foreign(&state, dir)
                    && !state.session_running(dir)
                    && !dir.join("engine_done").is_file()
            }) else {
                return Ok(());
            };
            let info = dir.join("info");
            let role = issue::value(&info, "role").unwrap_or_default();
            let round = issue::value(&info, "round").unwrap_or_default();
            if session_state::session_failed_start(&dir) {
                self.reload_issue(idx)?;
                let issue = self.issues[idx].issue.clone();
                let state = SessionState::new(&issue);
                if role == "closer" && rework_requested_after_closer_started(&issue, &state, &round)
                {
                    self.mark_done(&dir)?;
                    let _ = close_lock::release_run(&issue.root, &issue.id);
                    continue;
                }
                let mut stop = engine::answer_stop(
                    &issue,
                    &self.loop_name,
                    "failed",
                    "",
                    &round,
                    vec![
                        format!("Reason: {NO_START_REASON}"),
                        "Log: none".to_string(),
                    ],
                    &["again", "stop"],
                );
                stop.role = Some(role.clone());
                self.add_closer_rework_guidance(&issue, &mut stop);
                self.stop_issue(&issue, &state, events, &stop)?;
                self.mark_done(&dir)?;
                if role == "closer" {
                    let _ = close_lock::release_run(&issue.root, &issue.id);
                }
                return Ok(());
            }
            if fs::read(dir.join("exit"))
                .map(|bytes| String::from_utf8_lossy(&bytes).trim() == "stopped")
                .unwrap_or(false)
            {
                self.mark_done(&dir)?;
                continue;
            }
            let agent = issue::value(&info, "agent").unwrap_or_default();
            let notes_before = issue::value(&info, "notes_before")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0);
            self.reload_issue(idx)?;
            let issue = self.issues[idx].issue.clone();
            let state = SessionState::new(&issue);
            let table = state.table_bytes();
            let lookup = if role == "contract-audit" {
                "lead"
            } else {
                role.as_str()
            };
            let role_present = !engine::table_settings(&table, lookup).is_empty();
            if role == "closer" && rework_requested_after_closer_started(&issue, &state, &round) {
                let line = step_text(
                    engine::role_label(&role),
                    &issue.id,
                    &agent,
                    &round,
                    "not done",
                );
                self.append_events(events, line.as_bytes())?;
                self.mark_done(&dir)?;
                let _ = close_lock::release_run(&issue.root, &issue.id);
                continue;
            }
            let question_pending = state.question_pending(&issue.root, &dir);
            if question_pending {
                let question = issue::value(&info, "question").unwrap_or_default();
                let line = step_text(
                    engine::role_label(&role),
                    &issue.id,
                    &agent,
                    &round,
                    "question",
                );
                self.append_events(events, line.as_bytes())?;
                let mut stop = engine::question_stop(
                    &issue,
                    &self.loop_name,
                    engine::role_label(&role),
                    &round,
                    &question,
                );
                engine::write_stop(&state, &mut stop)?;
                self.append_stop_block(&state, events, &issue.id, &stop)?;
                if role == "closer" {
                    let _ = close_lock::release_run(&issue.root, &issue.id);
                }
                return Ok(());
            }
            if let Some(result) = role_done(&issue, &role, &round, notes_before, &self.loop_name) {
                self.mark_done(&dir)?;
                engine::progress_set(&state, &format!("in-run-{role}-{round}"), "0")?;
                engine::progress_set(&state, &format!("allow-external-{role}-{round}"), "")?;
                engine::progress_set(&state, &format!("waiting-external-{role}-{round}"), "")?;
                let line = step_text(
                    engine::role_label(&role),
                    &issue.id,
                    &agent,
                    &round,
                    &result,
                );
                if role == "closer" {
                    let _ = close_lock::release_run(&issue.root, &issue.id);
                }
                if role == "gate" && result == "acceptance refused" {
                    self.append_events(events, line.as_bytes())?;
                    let stop = self.gate_refused_stop(&issue, &state);
                    self.stop_issue(&issue, &state, events, &stop)?;
                    return Ok(());
                }
                if role == "closer" && result == "closed" {
                    let mut bytes = line.into_bytes();
                    if !engine::reported_path(&state).is_file() {
                        let rendered = report::render(&issue);
                        bytes.extend_from_slice(&rendered.text);
                        fs::write(
                            engine::statsline_path(&state),
                            format!("{}\n", rendered.stats.line(&issue.id)),
                        )?;
                        fs::write(engine::reported_path(&state), b"1\n")?;
                    }
                    if let Ok(result_text) = fs::read_to_string(dir.join("result")) {
                        for result_line in result_text.lines() {
                            if result_line.starts_with("Commit: ")
                                || result_line.starts_with("Not committed: ")
                            {
                                bytes.extend_from_slice(result_line.as_bytes());
                                bytes.push(b'\n');
                            }
                        }
                    }
                    gate_close(&issue.id);
                    self.append_events(events, &bytes)?;
                    pause_after_close_write();
                    state.set_run_value("state", "closed")?;
                    pause_after_close_write();
                    engine::progress_set(&state, "waiting-close", "")?;
                    return Ok(());
                }
                self.append_events(events, line.as_bytes())?;
                if (role == "lead" || role == "gate") && result == "changes needed" {
                    if self.mode == Mode::Cruise {
                        let decision_rel = format!(
                            "{}/review/{}/decision.md",
                            issue.docs,
                            status::round_name(issue.rounds)
                        );
                        let decision_path = issue.path(&format!(
                            "review/{}/decision.md",
                            status::round_name(issue.rounds)
                        ));
                        let detail = count_detail(&decision_path, "Changes");
                        let mut stop = engine::answer_stop(
                            &issue,
                            &self.loop_name,
                            "changes needed",
                            &detail,
                            &round,
                            vec![format!("Decision: {decision_rel}")],
                            &["rework", "stop"],
                        );
                        engine::write_stop(&state, &mut stop)?;
                        self.append_stop_block(&state, events, &issue.id, &stop)?;
                        return Ok(());
                    }
                    if issue.status == "review" {
                        self.rework_issue(idx, events, &round)?;
                    }
                }
                continue;
            }
            let log = dir.join("log");
            {
                if let Some(limit) = crate::usage::usage_limit(&log) {
                    let used_setting = Setting {
                        agent: agent.clone(),
                        model: issue::value(&info, "model").unwrap_or_default(),
                        effort: issue::value(&info, "effort").unwrap_or_default(),
                        peak: None,
                    };
                    let mark = limit
                        .reset_at
                        .map(|reset| reset.to_string())
                        .unwrap_or_else(|| "1".to_string());
                    engine::progress_set(&state, &used_key(&role, &round, &used_setting), &mark)?;
                    let line = step_text(
                        engine::role_label(&role),
                        &issue.id,
                        &agent,
                        &round,
                        "usage limit",
                    );
                    self.append_events(events, line.as_bytes())?;
                    self.mark_done(&dir)?;
                    if role == "closer" {
                        let _ = close_lock::release_run(&issue.root, &issue.id);
                    }
                    continue;
                }
            }
            let exit_text = fs::read(dir.join("exit"))
                .map(|bytes| String::from_utf8_lossy(&bytes).trim().to_string())
                .unwrap_or_default();
            let code = exit_text.parse::<i32>().ok();
            let non_zero = code.is_some_and(|code| code != 0);
            if !role_present {
                self.mark_done(&dir)?;
                if role == "closer" {
                    let _ = close_lock::release_run(&issue.root, &issue.id);
                }
                continue;
            }
            if non_zero {
                let retry_key = format!("retry-{role}-{round}");
                if engine::progress_get(&state, &retry_key).as_deref() != Some("1") {
                    engine::progress_set(&state, &retry_key, "1")?;
                    let line = step_text(
                        engine::role_label(&role),
                        &issue.id,
                        &agent,
                        &round,
                        &format!("retry after exit code {}", code.unwrap_or_default()),
                    );
                    self.append_events(events, line.as_bytes())?;
                    self.mark_done(&dir)?;
                    if role == "closer" {
                        let _ = close_lock::release_run(&issue.root, &issue.id);
                    }
                    continue;
                }
            }
            let line = step_text(
                engine::role_label(&role),
                &issue.id,
                &agent,
                &round,
                "not done",
            );
            self.append_events(events, line.as_bytes())?;
            let mut lines = Vec::new();
            for log in role_logs(&state, &role, &round) {
                lines.push(format!(
                    "Log: {}",
                    String::from_utf8_lossy(&path_bytes(&log))
                ));
            }
            if lines.is_empty() {
                lines.push("Log: none".to_string());
            }
            let mut stop = engine::answer_stop(
                &issue,
                &self.loop_name,
                "failed",
                "",
                &round,
                lines,
                &["again", "stop"],
            );
            stop.role = Some(role.clone());
            self.add_closer_rework_guidance(&issue, &mut stop);
            engine::write_stop(&state, &mut stop)?;
            self.append_stop_block(&state, events, &issue.id, &stop)?;
            self.mark_done(&dir)?;
            if role == "closer" {
                let _ = close_lock::release_run(&issue.root, &issue.id);
            }
            return Ok(());
        }
    }

    fn mark_done(&self, dir: &Path) -> io::Result<()> {
        fs::write(dir.join("engine_done"), b"1\n")
    }

    fn contract_fix_role(&self, issue: &Issue, state: &SessionState) -> Option<&'static str> {
        if issue.rounds != 0 || status::contract_verdict(issue) != "changes needed" {
            return None;
        }
        if state.contract_audit_decision(issue) == "go to dev" {
            return None;
        }
        let authors = status::contract_authors(issue);
        if authors.is_empty() {
            return None;
        }
        let owners = status::finding_owners(issue);
        let required: &[&str] = match authors {
            "designer" => &["designer"],
            "architect" => &["architect"],
            _ => match owners {
                "designer" => &["designer"],
                "architect" => &["architect"],
                _ => &["designer", "architect"],
            },
        };
        let mut designer_done = false;
        let mut architect_done = false;
        for line in issue.notes.split_terminator('\n') {
            let Some((_, who, _)) = issue::note_fields(line) else {
                continue;
            };
            match who {
                "contract-auditor" => {
                    designer_done = false;
                    architect_done = false;
                }
                "designer" => designer_done = true,
                "architect" => architect_done = true,
                _ => {}
            }
        }
        for role in required {
            let done = if *role == "designer" {
                designer_done
            } else {
                architect_done
            };
            if !done {
                return Some(role);
            }
        }
        None
    }

    fn decide_and_act(
        &mut self,
        idx: usize,
        events: &Path,
        lock: &mut engine::IssueLock,
    ) -> io::Result<()> {
        let issue = self.issues[idx].issue.clone();
        let state = SessionState::new(&issue);
        let kind_next = status::next_step_kind(&issue, &self.loop_name);
        if issue.status == "closed" && kind_next == status::NextStep::Closed {
            if !engine::reported_path(&state).is_file() {
                let rendered = report::render(&issue);
                self.append_events(events, &rendered.text)?;
                fs::write(
                    engine::statsline_path(&state),
                    format!("{}\n", rendered.stats.line(&issue.id)),
                )?;
                fs::write(engine::reported_path(&state), b"1\n")?;
            }
            state.set_run_value("state", "closed")?;
            let _ = close_lock::release_run(&issue.root, &issue.id);
            return Ok(());
        }
        let detail_not_ready = if issue.status == "proposed" {
            Some("proposed".to_string())
        } else if !issue.deferred.is_empty() && matches!(issue.status.as_str(), "open" | "claimed")
        {
            Some("deferred".to_string())
        } else if issue.status == "claimed"
            && !matches!(
                issue.assignee.as_str(),
                "dev" | "designer" | "architect" | "contract-auditor"
            )
        {
            Some(format!(
                "claimed by {}",
                if issue.assignee.is_empty() {
                    "(no name)"
                } else {
                    issue.assignee.as_str()
                }
            ))
        } else if issue.status == "open" && !issue.blockers.is_empty() {
            Some(format!("blocked by {}", issue.blockers.join(", ")))
        } else {
            None
        };
        if let Some(detail) = detail_not_ready {
            self.not_ready(&issue, &state, events, &detail)?;
            return Ok(());
        }
        if issue.status == "review" && status::gate_accepted(&issue, issue.rounds).is_some() {
            let stop = self.gate_refused_stop(&issue, &state);
            self.stop_issue(&issue, &state, events, &stop)?;
            return Ok(());
        }
        let close_step = matches!(
            kind_next,
            status::NextStep::Close | status::NextStep::Finish
        );
        if !close_step {
            let prep = status::preparation_note(&issue.notes);
            let full = prep
                .as_ref()
                .is_some_and(|prepared| status::preparation_is_full(prepared));
            if !full {
                let holder = status::contract_holder(&issue);
                if issue.status == "open" || !holder.is_empty() {
                    let (_, designer, architect) = crate::review_role::lineage(&issue);
                    let mut lines = vec![match designer {
                        Some(note) => format!("Designer: reviewed ({note})"),
                        None => "Designer: not reviewed".to_string(),
                    }];
                    lines.push(match architect {
                        Some(note) => format!("Architect: reviewed ({note})"),
                        None => "Architect: not reviewed".to_string(),
                    });
                    lines.push(format!("Contract audit: {}", contract_audit_state(&issue)));
                    if let Some(prepared) = &prep {
                        lines.push(format!("Preparation: {prepared}"));
                    }
                    lines.extend(engine::preparation_role_lines(&state.table_bytes()));
                    lines.extend(crate::write_dirs::resolve(&issue.root, None).lines());
                    let stop = engine::answer_stop(
                        &issue,
                        &self.loop_name,
                        "preparation",
                        "",
                        &format!("{:02}", issue.rounds),
                        lines,
                        &["prepare"],
                    );
                    self.stop_issue(&issue, &state, events, &stop)?;
                    return Ok(());
                }
                if issue.status == "review"
                    || (issue.status == "claimed" && issue.assignee == "dev")
                {
                    let stop = engine::answer_stop(
                        &issue,
                        &self.loop_name,
                        "auditors",
                        "",
                        &format!("{:02}", issue.rounds),
                        vec![format!(
                            "Preparation: {}",
                            prep.as_deref().unwrap_or("none")
                        )],
                        &["prepare"],
                    );
                    self.stop_issue(&issue, &state, events, &stop)?;
                    return Ok(());
                }
            } else if let Some(prepared) = &prep
                && status::prepared_auditors(prepared).is_none()
            {
                let stop = engine::answer_stop(
                    &issue,
                    &self.loop_name,
                    "auditors",
                    "",
                    &format!("{:02}", issue.rounds),
                    vec![format!("Preparation: {prepared}")],
                    &["prepare"],
                );
                self.stop_issue(&issue, &state, events, &stop)?;
                return Ok(());
            }
        }
        if let Some(role) = self.contract_fix_role(&issue, &state) {
            self.start_named_role(idx, role, events, lock)?;
            return Ok(());
        }
        match kind_next {
            status::NextStep::Other => {
                let next = status::next_step(&issue, &self.loop_name);
                let next_text = String::from_utf8_lossy(&next);
                if status::contract_verdict(&issue) == "changes needed"
                    && next_text.starts_with("change the contract by hand")
                {
                    let rel = format!("{}/contract-audit.md", issue.docs);
                    let path = issue.path("contract-audit.md");
                    let detail = count_detail(&path, "Findings");
                    let stop = engine::answer_stop(
                        &issue,
                        &self.loop_name,
                        "contract by hand",
                        &detail,
                        &format!("{:02}", issue.rounds),
                        vec![format!("Contract audit: {rel}")],
                        &["again", "stop"],
                    );
                    self.stop_issue(&issue, &state, events, &stop)?;
                    return Ok(());
                }
                self.not_ready(&issue, &state, events, "other")?;
                Ok(())
            }
            status::NextStep::Design => {
                self.start_named_role(idx, "designer", events, lock)?;
                Ok(())
            }
            status::NextStep::Arch => {
                self.start_named_role(idx, "architect", events, lock)?;
                Ok(())
            }
            status::NextStep::ContractAudit => {
                if let Some(limit) = self.contract_audit_limit_reached(&issue, &state) {
                    self.contract_audit_limit(&issue, &state, events, limit)?;
                    return Ok(());
                }
                self.start_named_role(idx, "contract-audit", events, lock)?;
                Ok(())
            }
            status::NextStep::Dev => {
                if let Some(prepared) = status::preparation_note(&issue.notes) {
                    let designer_choice = status::preparation_choice(&prepared, "designer");
                    if designer_choice == "needed"
                        && issue::role_note("designer", &issue.notes).is_none()
                    {
                        self.start_named_role(idx, "designer", events, lock)?;
                        return Ok(());
                    }
                    let architect_choice = status::preparation_choice(&prepared, "architect");
                    if architect_choice == "needed"
                        && issue::role_note("architect", &issue.notes).is_none()
                    {
                        self.start_named_role(idx, "architect", events, lock)?;
                        return Ok(());
                    }
                    if contract_audit_is_next(&issue, &state) {
                        if let Some(limit) = self.contract_audit_limit_reached(&issue, &state) {
                            self.contract_audit_limit(&issue, &state, events, limit)?;
                            return Ok(());
                        }
                        self.start_named_role(idx, "contract-audit", events, lock)?;
                        return Ok(());
                    }
                }
                if let Some(limit_text) = state.run_value("limit")
                    && !limit_text.is_empty()
                    && let Ok(limit) = limit_text.parse::<i64>()
                    && state
                        .run_rounds(&issue)
                        .is_some_and(|rounds| rounds >= limit)
                    && !contract_audit_is_next(&issue, &state)
                {
                    let stop = engine::answer_stop(
                        &issue,
                        &self.loop_name,
                        "round limit",
                        "",
                        &format!("{:02}", issue.rounds),
                        vec![format!("Count: {limit} of {limit}")],
                        &["one-more-round", "stop"],
                    );
                    self.stop_issue(&issue, &state, events, &stop)?;
                    return Ok(());
                }
                self.start_named_role(idx, "dev", events, lock)?;
                Ok(())
            }
            status::NextStep::Lead => {
                let decision_rel = format!(
                    "{}/review/{}/decision.md",
                    issue.docs,
                    status::round_name(issue.rounds)
                );
                let decision_path = issue.path(&format!(
                    "review/{}/decision.md",
                    status::round_name(issue.rounds)
                ));
                let verdict = if decision_path.is_file() {
                    issue::verdict(&decision_path)
                } else {
                    "in progress".to_string()
                };
                if verdict == "changes needed" {
                    if self.mode == Mode::Cruise {
                        let detail = count_detail(&decision_path, "Changes");
                        let stop = engine::answer_stop(
                            &issue,
                            &self.loop_name,
                            "changes needed",
                            &detail,
                            &format!("{:02}", issue.rounds),
                            vec![format!("Decision: {decision_rel}")],
                            &["rework", "stop"],
                        );
                        self.stop_issue(&issue, &state, events, &stop)?;
                        return Ok(());
                    }
                    if issue.status == "review" {
                        let round = format!("{:02}", issue.rounds);
                        self.rework_issue(idx, events, &round)?;
                    }
                    return Ok(());
                }
                if self.gate_busy(&issue, &state) {
                    return Ok(());
                }
                if !self.gate_ended(&issue, &state) {
                    if let Some(stop) = self.fingerprint_stop(&issue) {
                        self.stop_issue(&issue, &state, events, &stop)?;
                        return Ok(());
                    }
                    self.start_named_role(idx, "gate", events, lock)?;
                    return Ok(());
                }
                let prepared = status::preparation_note(&issue.notes);
                let choice = prepared
                    .as_deref()
                    .and_then(status::prepared_auditors)
                    .unwrap_or("lead");
                if choice == "extra" && self.extras_may_start(&issue, &state) {
                    let pending = engine::pending_extra_roles(&issue, &state);
                    if !pending.is_empty() {
                        if let Some(stop) = self.fingerprint_stop(&issue) {
                            self.stop_issue(&issue, &state, events, &stop)?;
                            return Ok(());
                        }
                        for key in pending {
                            self.start_named_role(idx, &key, events, lock)?;
                        }
                        return Ok(());
                    }
                }
                if let Some(stop) = self.fingerprint_stop(&issue) {
                    self.stop_issue(&issue, &state, events, &stop)?;
                    return Ok(());
                }
                self.start_named_role(idx, "lead", events, lock)?;
                Ok(())
            }
            status::NextStep::Close | status::NextStep::Finish => {
                let table = state.table_bytes();
                let settings = engine::table_settings(&table, "closer");
                let round = engine::role_round(&issue, "closer");
                if !settings.is_empty() {
                    match self.pick_role(&issue, &state, "closer", &round, &settings, events)? {
                        RolePick::Free { .. } => {}
                        RolePick::WaitAgent | RolePick::WaitUntil => {
                            engine::progress_set(&state, "waiting-close", "")?;
                            return Ok(());
                        }
                        RolePick::Used { tried } => {
                            let stop =
                                self.no_agent_left_stop(&issue, &state, "closer", &round, &tried);
                            self.stop_issue(&issue, &state, events, &stop)?;
                            return Ok(());
                        }
                    }
                }
                let holder = close_lock::busy_holder(
                    &issue.root,
                    issue.blt_dir.as_deref(),
                    &self.loop_name,
                    &issue.id,
                )?;
                if let Some(holder) = holder {
                    self.note_close_wait(&issue, &state, events, &settings, &round, &holder)?;
                    return Ok(());
                }
                match close_lock::acquire_run(
                    &issue.root,
                    issue.blt_dir.as_deref(),
                    &self.loop_name,
                    &issue.id,
                    std::process::id(),
                )? {
                    close_lock::Acquire::Busy(holder) => {
                        self.note_close_wait(&issue, &state, events, &settings, &round, &holder)?;
                    }
                    close_lock::Acquire::Taken => {
                        engine::progress_set(&state, "waiting-close", "")?;
                        match self.start_named_role(idx, "closer", events, lock) {
                            Ok(true) => {}
                            Ok(false) => {
                                let _ = close_lock::release_run(&issue.root, &issue.id);
                            }
                            Err(error) => {
                                let _ = close_lock::release_run(&issue.root, &issue.id);
                                return Err(error);
                            }
                        }
                    }
                }
                Ok(())
            }
            status::NextStep::Closed => {
                state.set_run_value("state", "closed")?;
                Ok(())
            }
        }
    }

    fn not_ready(
        &self,
        issue: &Issue,
        state: &SessionState,
        events: &Path,
        detail: &str,
    ) -> io::Result<()> {
        let first = if issue.assignee.is_empty() {
            format!("Issue: {} ({})", issue.id, issue.status)
        } else {
            format!("Issue: {} ({}, {})", issue.id, issue.status, issue.assignee)
        };
        let next = status::next_step(issue, &self.loop_name);
        let next_text = if next.is_empty() {
            "none".to_string()
        } else {
            String::from_utf8_lossy(&next).into_owned()
        };
        let stop = engine::answer_stop(
            issue,
            &self.loop_name,
            "not ready",
            detail,
            &format!("{:02}", issue.rounds),
            vec![first, format!("By hand: {next_text}")],
            &["again", "stop"],
        );
        self.stop_issue(issue, state, events, &stop)
    }

    fn failed_start_stop(
        &mut self,
        issue: &Issue,
        state: &SessionState,
        events: &Path,
        role_key: &str,
        round: &str,
        reason: &str,
    ) -> io::Result<()> {
        let mut stop = engine::answer_stop(
            issue,
            &self.loop_name,
            "failed",
            "",
            round,
            vec![format!("Reason: {reason}"), "Log: none".to_string()],
            &["again", "stop"],
        );
        stop.role = Some(role_key.to_string());
        self.add_closer_rework_guidance(issue, &mut stop);
        self.stop_issue(issue, state, events, &stop)?;
        if session::process::check_program(&self.self_path).is_err() {
            self.retired = true;
        }
        Ok(())
    }

    fn program_changed(
        &mut self,
        issue: &Issue,
        state: &SessionState,
        events: &Path,
        role_key: &str,
        round: &str,
    ) -> io::Result<bool> {
        let Err(reason) = session::process::check_program(&self.self_path) else {
            return Ok(false);
        };
        self.failed_start_stop(issue, state, events, role_key, round, &reason)?;
        self.retired = true;
        Ok(true)
    }

    fn stop_issue(
        &self,
        issue: &Issue,
        state: &SessionState,
        events: &Path,
        stop: &Stop,
    ) -> io::Result<()> {
        let mut stored = stop.clone();
        engine::progress_clear_prefix(state, "waiting-agent-")?;
        engine::progress_clear_prefix(state, engine::TOLD_AGENT_WAIT_PREFIX)?;
        engine::write_stop(state, &mut stored)?;
        engine::progress_set(state, "answered", "0")?;
        self.append_stop_block(state, events, &issue.id, &stored)?;
        if stop.kind == "fingerprint" {
            engine::progress_set(state, "waiting-close", "")?;
        }
        Ok(())
    }

    fn contract_audit_limit_reached(&self, issue: &Issue, state: &SessionState) -> Option<i64> {
        if !contract_audit_is_next(issue, state) {
            return None;
        }
        let limit = state.contract_audit_limit(issue);
        let count = state.contract_audit_count(issue);
        (count >= limit).then_some(limit)
    }

    fn contract_audit_limit(
        &self,
        issue: &Issue,
        state: &SessionState,
        events: &Path,
        limit: i64,
    ) -> io::Result<()> {
        let rel = format!("{}/contract-audit.md", issue.docs);
        let stop = engine::answer_stop(
            issue,
            &self.loop_name,
            "contract audit limit",
            "",
            &format!("{:02}", issue.rounds),
            vec![
                format!("Contract audit: {rel}"),
                format!("Count: {limit} of {limit}"),
            ],
            &["one-more-audit", "go-to-dev", "stop"],
        );
        self.stop_issue(issue, state, events, &stop)
    }

    fn gate_refused_stop(&self, issue: &Issue, state: &SessionState) -> Stop {
        let round = format!("{:02}", issue.rounds);
        let rel = status::gate_report_rel(issue, issue.rounds);
        let verdict_text = status::gate_verdict_of(issue, issue.rounds).unwrap_or_default();
        let mut lines = vec![format!(
            "Gate report: {rel} (verdict: {verdict_text}; the gate auditor cannot accept)"
        )];
        for log in role_logs(state, "gate", &round) {
            lines.push(format!(
                "Log: {}",
                String::from_utf8_lossy(&path_bytes(&log))
            ));
        }
        let mut stop = engine::answer_stop(
            issue,
            &self.loop_name,
            "failed",
            "",
            &round,
            lines,
            &["again", "stop"],
        );
        stop.role = Some("gate".to_string());
        stop
    }

    fn fingerprint_stop(&self, issue: &Issue) -> Option<Stop> {
        let rel = format!(
            "{}/review/{}/handoff.md",
            issue.docs,
            status::round_name(issue.rounds)
        );
        let path = issue.root.join(&rel);
        let recorded = if path.is_file() {
            issue::recorded_fingerprint(&path)
        } else {
            None
        };
        let recorded_text = match &recorded {
            Some(value) => String::from_utf8_lossy(value).into_owned(),
            None if path.is_file() => "no fingerprint".to_string(),
            None => "missing".to_string(),
        };
        let code = status::recorded(&path, "Worktree")
            .unwrap_or_else(|| path_bytes(&issue.root).into_owned());
        let code_path = issue.root.join(os_from_bytes(&code));
        let worktree_text = if !code_path.is_dir() {
            format!("{} (missing)", String::from_utf8_lossy(&code))
        } else {
            let current = match fingerprint::at(&code_path) {
                fingerprint::FingerprintAt::Found(value) => {
                    String::from_utf8_lossy(&value).into_owned()
                }
                _ => "unavailable".to_string(),
            };
            format!("{} ({current})", String::from_utf8_lossy(&code))
        };
        let ok = recorded.is_some() && code_path.is_dir() && {
            let current = match fingerprint::at(&code_path) {
                fingerprint::FingerprintAt::Found(value) => value,
                _ => Vec::new(),
            };
            recorded.as_deref() == Some(current.as_slice())
        };
        if ok {
            return None;
        }
        Some(engine::answer_stop(
            issue,
            &self.loop_name,
            "fingerprint",
            "",
            &format!("{:02}", issue.rounds),
            vec![
                format!("Handoff: {rel} ({recorded_text})"),
                format!("Worktree: {worktree_text}"),
            ],
            &["again", "stop"],
        ))
    }

    fn note_waiting_agent(
        &self,
        issue: &Issue,
        state: &SessionState,
        events: &Path,
        role_key: &str,
        round: &str,
        agent: &str,
    ) -> io::Result<()> {
        let waiting_key = format!("waiting-agent-{role_key}-{round}");
        if engine::progress_get(state, &waiting_key).as_deref() != Some(agent) {
            if let Some(told_key) = engine::told_agent_wait_key(&waiting_key) {
                engine::clear_progress_value(state, &told_key)?;
            }
            let line = step_text(
                engine::role_label(role_key),
                &issue.id,
                agent,
                round,
                &format!("waits for agent {agent}"),
            );
            self.append_events(events, line.as_bytes())?;
            engine::progress_set(state, &waiting_key, agent)?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn note_wait_until(
        &self,
        issue: &Issue,
        state: &SessionState,
        events: &Path,
        role_key: &str,
        round: &str,
        setting: &Setting,
        until: i64,
    ) -> io::Result<RolePick> {
        let waiting_key = format!("waiting-agent-{role_key}-{round}");
        engine::progress_set(state, &waiting_key, "")?;
        if let Some(told_key) = engine::told_agent_wait_key(&waiting_key) {
            engine::clear_progress_value(state, &told_key)?;
        }
        let time = billet::clock::stamp_minute_from_unix(until);
        let marker = format!("{role_key}|{round}|{}|{time}", setting.agent);
        if !engine::peak_wait_has(state, &marker) {
            let line = format!(
                "Step: {} {}, agent {}, round {round}, waits until {time}\n",
                engine::role_label(role_key),
                issue.id,
                setting.agent
            );
            self.append_events(events, line.as_bytes())?;
            engine::peak_wait_add(state, &marker)?;
        }
        Ok(RolePick::WaitUntil)
    }

    fn pick_role(
        &self,
        issue: &Issue,
        state: &SessionState,
        role_key: &str,
        round: &str,
        settings: &[Setting],
        events: &Path,
    ) -> io::Result<RolePick> {
        let used = used_keys(state, role_key, round);
        let limits = state.session_limits();
        let peak_active = self.mode == Mode::Cruise && !self.allow_peak;
        let now = billet::clock::unix_now();
        let untried: Vec<usize> = (0..settings.len())
            .filter(|index| !setting_used(&used, role_key, round, &settings[*index], now))
            .collect();
        if untried.is_empty() {
            let reset_wait = settings
                .iter()
                .enumerate()
                .filter_map(|(index, setting)| {
                    match used.get(&used_key(role_key, round, setting)) {
                        Some(Some(until)) if *until > now => Some((index, *until)),
                        _ => None,
                    }
                })
                .min_by_key(|(_, until)| *until);
            if let Some((index, until)) = reset_wait {
                return self.note_wait_until(
                    issue,
                    state,
                    events,
                    role_key,
                    round,
                    &settings[index],
                    until,
                );
            }
            engine::peak_wait_clear_role(state, role_key)?;
            let tried = settings
                .iter()
                .filter(|setting| setting_used(&used, role_key, round, setting, now))
                .map(|setting| setting.agent.clone())
                .collect();
            return Ok(RolePick::Used { tried });
        }
        let mut time_wait: Option<(usize, i64)> = None;
        let mut busy_agent: Option<String> = None;
        {
            let _guard = if limits.is_empty() {
                None
            } else {
                Some(session_state::project_lock(state)?)
            };
            for index in &untried {
                let setting = &settings[*index];
                if peak_active
                    && let Some(peak) = &setting.peak
                    && peak.in_peak(now)
                {
                    if let Some(until) = peak.peak_end(now)
                        && time_wait.is_none_or(|(_, best)| until < best)
                    {
                        time_wait = Some((*index, until));
                    }
                    continue;
                }
                if limits.is_empty()
                    || session_state::agent_has_room(state, &limits, &setting.agent)
                {
                    engine::peak_wait_clear_role(state, role_key)?;
                    return Ok(RolePick::Free {
                        index: *index,
                        setting: setting.clone(),
                    });
                }
                if busy_agent.is_none() {
                    busy_agent = Some(setting.agent.clone());
                }
            }
        }
        if let Some(agent) = busy_agent {
            engine::peak_wait_clear_role(state, role_key)?;
            self.note_waiting_agent(issue, state, events, role_key, round, &agent)?;
            return Ok(RolePick::WaitAgent);
        }
        if let Some((index, until)) = time_wait {
            return self.note_wait_until(
                issue,
                state,
                events,
                role_key,
                round,
                &settings[index],
                until,
            );
        }
        engine::peak_wait_clear_role(state, role_key)?;
        let index = untried[0];
        Ok(RolePick::Free {
            index,
            setting: settings[index].clone(),
        })
    }

    fn note_close_wait(
        &self,
        issue: &Issue,
        state: &SessionState,
        events: &Path,
        settings: &[Setting],
        round: &str,
        holder: &str,
    ) -> io::Result<()> {
        let used = used_keys(state, "closer", round);
        let now = billet::clock::unix_now();
        let peak_active = self.mode == Mode::Cruise && !self.allow_peak;
        let untried: Vec<usize> = (0..settings.len())
            .filter(|index| !setting_used(&used, "closer", round, &settings[*index], now))
            .collect();
        let entry = untried
            .iter()
            .copied()
            .find(|&index| {
                !peak_active
                    || !settings[index]
                        .peak
                        .as_ref()
                        .is_some_and(|peak| peak.in_peak(now))
            })
            .or_else(|| untried.first().copied())
            .unwrap_or(0);
        let agent = settings
            .get(entry)
            .map(|setting| setting.agent.clone())
            .unwrap_or_default();
        let marker = format!("{round}|{agent}|{holder}");
        if engine::progress_get(state, "waiting-close").as_deref() != Some(marker.as_str()) {
            let line = format!(
                "Step: closer {}, agent {agent}, round {round}, waits for the close of {holder}\n",
                issue.id
            );
            self.append_events(events, line.as_bytes())?;
            engine::progress_set(state, "waiting-close", &marker)?;
        }
        Ok(())
    }

    fn no_agent_left_stop(
        &self,
        issue: &Issue,
        state: &SessionState,
        role: &str,
        round: &str,
        tried: &[String],
    ) -> Stop {
        let mut lines = vec![format!("Agents tried: {}", tried.join(", "))];
        for log in role_logs(state, role, round) {
            lines.push(format!(
                "Log: {}",
                String::from_utf8_lossy(&path_bytes(&log))
            ));
        }
        let mut stop = engine::answer_stop(
            issue,
            &self.loop_name,
            "no agent left",
            "",
            round,
            lines,
            &["again", "stop"],
        );
        stop.role = Some(role.to_string());
        stop
    }

    fn start_named_role(
        &mut self,
        idx: usize,
        role_key: &str,
        events: &Path,
        lock: &mut engine::IssueLock,
    ) -> io::Result<bool> {
        let mut issue = self.issues[idx].issue.clone();
        let mut state = SessionState::new(&issue);
        if self.issue_terminal(&state)
            || engine::active_stop(&issue, &state).is_some()
            || engine::answer_path(&state).is_file()
        {
            return Ok(false);
        }
        if issue.status == "review"
            && role_key != "gate"
            && status::gate_accepted(&issue, issue.rounds).is_some()
        {
            let stop = self.gate_refused_stop(&issue, &state);
            self.stop_issue(&issue, &state, events, &stop)?;
            return Ok(false);
        }
        let round = engine::role_round(&issue, role_key);
        if !self.check_external_role(&issue, &state, role_key, &round, events)? {
            return Ok(false);
        }
        let table = state.table_bytes();
        let lookup = if role_key == "contract-audit" {
            "lead"
        } else {
            role_key
        };
        let settings = engine::table_settings(&table, lookup);
        let waiting_key = format!("waiting-agent-{role_key}-{round}");
        let in_run_key = format!("in-run-{role_key}-{round}");
        loop {
            if settings.is_empty() || self.retired {
                return Ok(false);
            }
            let (chosen, setting) = match self
                .pick_role(&issue, &state, role_key, &round, &settings, events)?
            {
                RolePick::Free { index, setting } => (index, setting),
                RolePick::WaitAgent | RolePick::WaitUntil => return Ok(false),
                RolePick::Used { tried } => {
                    let stop = self.no_agent_left_stop(&issue, &state, role_key, &round, &tried);
                    self.stop_issue(&issue, &state, events, &stop)?;
                    return Ok(false);
                }
            };
            if self.program_changed(&issue, &state, events, role_key, &round)? {
                return Ok(false);
            }
            let notes_before = note_count(&issue.notes, role_key);
            let extra_number = role_key.strip_prefix("audit-").map(str::to_string);
            let self_path = self.self_path.clone();
            let mut run = Run::from_issue(issue.clone(), &self_path);
            self.ensure_run()?;
            lock.release();
            let prepare_run = if self.mode == Mode::Cruise {
                self.run_id.as_deref()
            } else {
                None
            };
            let history_before = issue.history.lines().count();
            session::take_start_reason();
            let prepared = match session::prepare_engine_role(
                &mut run,
                role_key,
                setting.clone(),
                chosen,
                notes_before,
                extra_number.as_deref(),
                prepare_run,
            ) {
                Ok(prepared) => prepared,
                Err(error) => {
                    lock.acquire(&state)?;
                    return Err(error);
                }
            };
            lock.acquire(&state)?;
            self.reload_issue(idx)?;
            self.ensure_run()?;
            let fresh = self.issues[idx].issue.clone();
            let fresh_state = SessionState::new(&fresh);
            if self.issue_terminal(&fresh_state)
                || engine::active_stop(&fresh, &fresh_state).is_some()
                || engine::answer_path(&fresh_state).is_file()
                || !same_issue_decision(&issue, &fresh, role_key)
            {
                return Ok(false);
            }
            let fresh_table = fresh_state.table_bytes();
            if engine::table_settings(&fresh_table, lookup) != settings {
                return Ok(false);
            }
            if !self.check_external_role(&fresh, &fresh_state, role_key, &round, events)? {
                return Ok(false);
            }
            let prepared = match prepared {
                Ok(prepared) => prepared,
                Err(_) => {
                    if role_key == "closer" && rework_requested_after_line(&fresh, history_before) {
                        self.mark_failed_start_done(&fresh_state, role_key, &round)?;
                        let _ = close_lock::release_run(&fresh.root, &fresh.id);
                        return Ok(false);
                    }
                    let reason =
                        session::take_start_reason().unwrap_or_else(|| NO_START_REASON.to_string());
                    self.failed_start_stop(
                        &fresh,
                        &fresh_state,
                        events,
                        role_key,
                        &round,
                        &reason,
                    )?;
                    return Ok(false);
                }
            };
            let fresh_limits = fresh_state.session_limits();
            let guard = if fresh_limits.is_empty() {
                None
            } else {
                let guard = session_state::project_lock(&fresh_state)?;
                if !session_state::agent_has_room(&fresh_state, &fresh_limits, &setting.agent) {
                    drop(guard);
                    issue = fresh;
                    state = fresh_state;
                    continue;
                }
                Some(guard)
            };
            run.issue = fresh.clone();
            let verdict_files_before: Vec<PathBuf> =
                engine::role_verdict_paths(&fresh, role_key, &round)
                    .into_iter()
                    .filter(|path| path.exists())
                    .collect();
            let sessions_before = fresh_state.session_dirs();
            if role_key == "closer" {
                engine::progress_set(
                    &fresh_state,
                    "closer-started-history",
                    &fresh.history.lines().count().to_string(),
                )?;
            }
            self.pause_before_launch();
            if self.program_changed(&fresh, &fresh_state, events, role_key, &round)? {
                drop(guard);
                return Ok(false);
            }
            session::take_start_reason();
            let started = match session::launch_engine_role(&run, &prepared) {
                Ok(Ok(started)) => started,
                Ok(Err(_)) | Err(_) => {
                    drop(guard);
                    let created_file = engine::role_verdict_paths(&fresh, role_key, &round)
                        .into_iter()
                        .any(|path| path.exists() && !verdict_files_before.contains(&path));
                    let created_session = fresh_state.session_dirs().into_iter().any(|dir| {
                        !sessions_before.contains(&dir)
                            && engine::session_belongs_to_run(&fresh_state, &dir)
                            && issue::value(&dir.join("info"), "role").as_deref() == Some(role_key)
                            && issue::value(&dir.join("info"), "round").as_deref()
                                == Some(round.as_str())
                    });
                    if created_file || created_session {
                        engine::progress_set(&fresh_state, &in_run_key, "1")?;
                    }
                    let (fresh, fresh_state) = if role_key == "closer" {
                        self.reload_issue(idx)?;
                        let reloaded = self.issues[idx].issue.clone();
                        let reloaded_state = SessionState::new(&reloaded);
                        if rework_requested_after_closer_started(&reloaded, &reloaded_state, &round)
                        {
                            self.mark_failed_start_done(&reloaded_state, role_key, &round)?;
                            let _ = close_lock::release_run(&reloaded.root, &reloaded.id);
                            return Ok(false);
                        }
                        (reloaded, reloaded_state)
                    } else {
                        (fresh, fresh_state)
                    };
                    let reason =
                        session::take_start_reason().unwrap_or_else(|| NO_START_REASON.to_string());
                    self.failed_start_stop(
                        &fresh,
                        &fresh_state,
                        events,
                        role_key,
                        &round,
                        &reason,
                    )?;
                    for dir in fresh_state.session_dirs() {
                        if !engine::session_is_foreign(&fresh_state, &dir)
                            && session_state::session_failed_start(&dir)
                            && !dir.join("engine_done").is_file()
                        {
                            engine::pause_at_gate("BLT_LOOP_TEST_FAILED_LAUNCH_DONE_GATE");
                            self.mark_done(&dir)?;
                        }
                    }
                    return Ok(false);
                }
            };
            engine::progress_set(&fresh_state, &in_run_key, "1")?;
            engine::progress_set(&fresh_state, &waiting_key, "")?;
            if let Some(told_key) = engine::told_agent_wait_key(&waiting_key) {
                engine::clear_progress_value(&fresh_state, &told_key)?;
            }
            engine::peak_wait_clear_role(&fresh_state, role_key)?;
            self.issues[idx].issue = fresh.clone();
            let line = format!(
                "Step: {} {}, agent {}, round {}, started\n",
                engine::role_label(role_key),
                fresh.id,
                started.agent,
                started.round
            );
            self.append_events(events, line.as_bytes())?;
            engine::progress_set(&fresh_state, "last-role", role_key)?;
            engine::progress_set(&fresh_state, "last-round", &started.round)?;
            engine::progress_set(&fresh_state, "last-agent", &started.agent)?;
            engine::progress_set(&fresh_state, "answered", "0")?;
            engine::progress_set(&fresh_state, "started", "1")?;
            drop(guard);
            return Ok(true);
        }
    }
}

enum RolePick {
    Free { index: usize, setting: Setting },
    WaitAgent,
    WaitUntil,
    Used { tried: Vec<String> },
}

fn used_prefix(role: &str, round: &str) -> String {
    format!("used2-{role}-{round}-")
}

fn setting_identity(setting: &Setting) -> String {
    format!(
        "{}\x1f{}\x1f{}",
        setting.agent, setting.model, setting.effort
    )
}

fn used_key(role: &str, round: &str, setting: &Setting) -> String {
    let identity = setting_identity(setting);
    let hex: String = identity.bytes().map(|byte| format!("{byte:02x}")).collect();
    format!("{}{hex}", used_prefix(role, round))
}

fn used_keys(state: &SessionState, role: &str, round: &str) -> BTreeMap<String, Option<i64>> {
    let prefix = used_prefix(role, round);
    engine::progress_prefix(state, &prefix)
        .into_iter()
        .map(|(key, value)| {
            let reset = if value == "1" {
                None
            } else {
                value.parse::<i64>().ok()
            };
            (key, reset)
        })
        .collect()
}

fn setting_used(
    used: &BTreeMap<String, Option<i64>>,
    role: &str,
    round: &str,
    setting: &Setting,
    now: i64,
) -> bool {
    match used.get(&used_key(role, round, setting)) {
        Some(None) => true,
        Some(Some(until)) => *until > now,
        None => false,
    }
}

fn same_issue_decision(before: &Issue, after: &Issue, role_key: &str) -> bool {
    if before.id != after.id
        || before.key != after.key
        || before.title != after.title
        || before.deferred != after.deferred
        || before.docs != after.docs
        || before.notes != after.notes
        || before.depends_on != after.depends_on
        || before.blockers != after.blockers
        || before.rounds != after.rounds
        || before.reopen_rounds != after.reopen_rounds
    {
        return false;
    }
    if before.status == after.status && before.assignee == after.assignee {
        return true;
    }
    role_key == "dev"
        && after.status == "claimed"
        && after.assignee == "dev"
        && (before.status == "open"
            || (before.status == "claimed"
                && matches!(before.assignee.as_str(), "dev" | "contract-auditor")))
}

fn external_progress_stop(
    issue: &Issue,
    loop_name: &[u8],
    found: &engine::ExternalProgress,
) -> Stop {
    let lines = found
        .sources
        .iter()
        .map(|source| format!("Source: {source}"))
        .collect();
    let mut stop = engine::answer_stop(
        issue,
        loop_name,
        "in progress",
        engine::role_label(&found.role),
        &found.round,
        lines,
        &["wait", "again"],
    );
    stop.role = Some(found.role.clone());
    stop
}

fn rework_requested_after_closer_started(issue: &Issue, state: &SessionState, round: &str) -> bool {
    if let Some(marker) = engine::progress_get(state, "closer-started-history")
        && let Ok(line_count) = marker.parse::<usize>()
    {
        return rework_requested_after_line(issue, line_count);
    }
    let started = state
        .session_dirs()
        .into_iter()
        .filter(|dir| {
            let info = dir.join("info");
            issue::value(&info, "role").as_deref() == Some("closer")
                && issue::value(&info, "round").as_deref() == Some(round)
        })
        .filter_map(|dir| issue::value(&dir.join("info"), "started"))
        .filter_map(|value| billet::clock::history_stamp(&value))
        .max();
    let Some(started) = started else {
        return false;
    };
    issue.history.lines().any(|line| {
        let Some((stamp, text)) = history_event(line) else {
            return false;
        };
        stamp > started.as_str() && text.starts_with("rework requested:")
    })
}

fn rework_requested_after_line(issue: &Issue, line_count: usize) -> bool {
    issue.history.lines().skip(line_count).any(|line| {
        history_event(line).is_some_and(|(_, text)| text.starts_with("rework requested:"))
    })
}

fn history_event(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("- ")?;
    rest.split_once(" UTC ")
}

fn step_text(role: &str, id: &str, agent: &str, round: &str, result: &str) -> String {
    format!("Step: {role} {id}, agent {agent}, round {round}, {result}\n")
}

fn note_author(role_key: &str) -> &str {
    match role_key {
        "contract-audit" => "contract-auditor",
        other => other,
    }
}

fn note_count(notes: &str, role_key: &str) -> usize {
    let author = note_author(role_key);
    notes
        .split_terminator('\n')
        .filter(|line| issue::note_fields(line).is_some_and(|(_, who, _)| who == author))
        .count()
}

fn role_done(
    issue: &Issue,
    role: &str,
    round: &str,
    notes_before: usize,
    loop_name: &[u8],
) -> Option<String> {
    match role {
        "dev" => (issue.status == "review").then(|| "handoff written".to_string()),
        "lead" => {
            let path = issue.path(&format!("review/round-{round}/decision.md"));
            if !path.is_file() {
                return None;
            }
            let verdict = issue::verdict(&path);
            matches!(verdict.as_str(), "accepted" | "changes needed").then_some(verdict)
        }
        "gate" => {
            let dir = format!("review/round-{round}");
            let path = issue.path(&format!("{dir}/audit-gate.md"));
            if !path.is_file() {
                return None;
            }
            match issue::verdict(&path).as_str() {
                "no findings" => Some("no findings".to_string()),
                "changes needed" => {
                    let decision = issue.path(&format!("{dir}/decision.md"));
                    if decision.is_file() && issue::verdict(&decision) == "changes needed" {
                        Some("changes needed".to_string())
                    } else {
                        Some("changes needed, no decision".to_string())
                    }
                }
                "accepted" | "accepted with notes" => Some("acceptance refused".to_string()),
                _ => None,
            }
        }
        "closer" => (issue.status == "closed" && !status::close_finish_pending(issue, loop_name))
            .then(|| "closed".to_string()),
        "designer" => {
            let count = note_count(&issue.notes, "designer");
            (count > notes_before
                && issue.assignee != "designer"
                && issue::role_note("designer", &issue.notes).is_some())
            .then(|| "design ready".to_string())
        }
        "architect" => {
            let count = note_count(&issue.notes, "architect");
            (count > notes_before
                && issue.assignee != "architect"
                && issue::role_note("architect", &issue.notes).is_some())
            .then(|| "contract ready".to_string())
        }
        "contract-audit" => {
            let count = note_count(&issue.notes, "contract-auditor");
            let verdict = status::contract_verdict(issue);
            if !matches!(
                verdict.as_str(),
                "no findings" | "accepted with notes" | "changes needed"
            ) {
                return None;
            }
            if count <= notes_before {
                return None;
            }
            if verdict != "changes needed" && issue.assignee == "contract-auditor" {
                return None;
            }
            Some(verdict)
        }
        key if key.starts_with("audit-") => {
            let n = key.strip_prefix("audit-").unwrap_or_default();
            let path = issue.path(&format!("review/round-{round}/audit-{n}.md"));
            if !path.is_file() {
                return None;
            }
            let verdict = issue::verdict(&path);
            (!matches!(
                verdict.as_str(),
                "in progress" | "missing Verdict section" | "unrecognized verdict"
            ))
            .then_some(verdict)
        }
        _ => None,
    }
}

fn role_logs(state: &SessionState, role: &str, round: &str) -> Vec<PathBuf> {
    let mut logs = Vec::new();
    for dir in state.session_dirs() {
        let info = dir.join("info");
        if issue::value(&info, "role").as_deref() != Some(role)
            || issue::value(&info, "round").as_deref() != Some(round)
        {
            continue;
        }
        let log = dir.join("log");
        if log.is_file() {
            logs.push(log);
        }
    }
    logs
}

fn count_detail(path: &Path, section: &str) -> String {
    issue::priority_counts(path, section)
        .into_iter()
        .map(|(priority, count)| format!("P{priority} {count}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn contract_audit_state(issue: &Issue) -> String {
    let file = issue.path("contract-audit.md");
    if !file.is_file() {
        return "none".to_string();
    }
    let verdict = status::contract_verdict(issue);
    let mut at = String::new();
    let mut designer = false;
    let mut architect = false;
    for line in issue.notes.split_terminator('\n') {
        let Some((stamp, who, _)) = issue::note_fields(line) else {
            continue;
        };
        match who {
            "contract-auditor" => {
                at = stamp.to_string();
                designer = false;
                architect = false;
            }
            "designer" => designer = true,
            "architect" => architect = true,
            _ => {}
        }
    }
    if at.is_empty() {
        return format!("{verdict} (no contract-auditor note: the order is not known)");
    }
    let later = match (designer, architect) {
        (true, true) => "s: designer, architect",
        (true, false) => ": designer",
        (false, true) => ": architect",
        (false, false) => "",
    };
    if later.is_empty() {
        format!("{verdict} (contract-auditor {at}); no later designer or architect note")
    } else {
        format!("{verdict} (contract-auditor {at}); later note{later}")
    }
}

pub(super) fn contract_audit_is_next(issue: &Issue, state: &SessionState) -> bool {
    if issue.rounds != 0 {
        return false;
    }
    if !matches!(issue.status.as_str(), "open" | "claimed") {
        return false;
    }
    let holder = status::contract_holder(issue);
    if !issue.deferred.is_empty() && (issue.status == "open" || !holder.is_empty()) {
        return false;
    }
    if !status::pending_first(&issue.notes).is_empty() {
        return false;
    }
    if state.contract_audit_decision(issue) == "go to dev" {
        return false;
    }
    if holder == "contract-auditor" {
        return status::contract_verdict(issue) != "changes needed";
    }
    if !(holder.is_empty() && issue.status == "open") {
        return false;
    }
    let prep = status::preparation_note(&issue.notes);
    let mut prep_audit = "";
    if let Some(prep) = &prep {
        prep_audit = status::prepared_audit(prep);
        if crate::review_role::prepared_for("designer", prep) == "needed, not reviewed"
            && issue::role_note("designer", &issue.notes).is_none()
        {
            return false;
        }
        if crate::review_role::prepared_for("architect", prep) == "needed, not reviewed"
            && issue::role_note("architect", &issue.notes).is_none()
        {
            return false;
        }
    }
    if prep_audit == "not needed" {
        return false;
    }
    match status::contract_verdict(issue).as_str() {
        "changes needed" => {
            status::contract_authors(issue) != "designer architect"
                || status::finding_owners(issue) == "designer"
                || !contract_audit_state(issue).contains("later note: designer")
        }
        "no findings" | "accepted with notes" => {
            if prep_audit != "needed" {
                return false;
            }
            contract_audit_state(issue).contains("later note")
        }
        _ => prep_audit == "needed",
    }
}

fn gate_close(id: &str) {
    let Some(dir) = std::env::var_os("BLT_LOOP_TEST_CLOSE_GATE").map(PathBuf::from) else {
        return;
    };
    if std::env::var_os("BLT_LOOP_TEST_CLOSE_GATE_ID").as_deref() != Some(OsStr::new(id)) {
        return;
    }
    let _ = fs::write(dir.join("ready"), b"1\n");
    let started = std::time::Instant::now();
    while !dir.join("open").is_file() && started.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn pause_after_close_write() {
    if std::env::var_os("BLT_LOOP_TEST_CLOSE_PAUSE").is_some() {
        std::thread::sleep(Duration::from_millis(1500));
    }
}
