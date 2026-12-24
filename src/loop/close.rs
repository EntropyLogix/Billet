mod conflict;
mod gates;
mod git;
mod proof;

pub(crate) use git::change_of;
pub(crate) use git::current_code_tree;
pub(crate) use proof::accepted_tree;

use crate::issue::{self, Issue};
use crate::session_state::SessionState;
use crate::{
    close_lock, config, contract_role, os_from_bytes, path_bytes, proposals, quote, status, text,
};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

pub(super) const CODE_EXCLUDE: &str = ":(glob,exclude)**/.blt/**";
pub(super) type CloseResult<T> = Result<T, u8>;

const COMMON: &str = include_str!("../../loop/roles/common.md");
const CLOSER: &str = include_str!("../../loop/roles/closer.md");
const CLOSER_MAIN: &str = include_str!("../../loop/roles/closer-main.md");
const CLOSER_BRANCH: &str = include_str!("../../loop/roles/closer-branch.md");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Show,
    Finish,
    FinishConflict,
    Rebase,
    ApproveConflict,
    CheckBase,
    GatesPassed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Steps {
    Main,
    Branch,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Gates {
    StillValid,
    RunAgain,
}

impl Gates {
    fn text(self) -> &'static str {
        match self {
            Gates::StillValid => "still valid",
            Gates::RunAgain => "run again",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ConflictMode {
    Rebase,
    Gate,
    Finish,
}

#[cfg(any(windows, test))]
fn preserve_trailing_sep(raw: &[u8], resolved: &Path, windows_sep: bool) -> PathBuf {
    let is_sep = |b: u8| b == b'/' || (windows_sep && b == b'\\');
    let is_bare_root = raw == b"/"
        || (windows_sep
            && raw.len() == 3
            && raw[0].is_ascii_alphabetic()
            && raw[1] == b':'
            && is_sep(raw[2]));
    let trailing = if is_bare_root {
        0
    } else {
        raw.iter().rev().take_while(|&&b| is_sep(b)).count()
    };
    if trailing == 0 {
        return resolved.to_path_buf();
    }
    let mut out = resolved.as_os_str().to_os_string();
    for _ in 0..trailing {
        out.push("/");
    }
    PathBuf::from(out)
}

pub(super) struct Close {
    issue: Issue,
    loop_name: Vec<u8>,
    self_path: PathBuf,
    round: String,
    steps: Steps,
    start: u32,
    last: u32,
    state: Vec<u8>,
    removed: Vec<u8>,
    worktree: Vec<u8>,
    worktree_path: PathBuf,
    branch: Vec<u8>,
    branch_tip: Vec<u8>,
    head0: Vec<u8>,
    base: Vec<u8>,
    main: PathBuf,
    main_branch: Vec<u8>,
    main_head: Vec<u8>,
    main_tree: Vec<u8>,
    main_past: Vec<u8>,
    main_gated: Vec<u8>,
    main_gated_state: Vec<u8>,
    main_gate_state: Vec<u8>,
    main_gate_file: PathBuf,
    main_gates: Gates,
    main_gitlink_move: bool,
    handoff: String,
    decision: String,
    recorded: Vec<u8>,
    accepted: Vec<u8>,
    proof: Vec<u8>,
    found_base: Vec<u8>,
    found_tip: Vec<u8>,
    files: Vec<u8>,
    conflict_active: bool,
    conflict_file: PathBuf,
    conflict_mode: Option<ConflictMode>,
    conflict_old_base: Vec<u8>,
    conflict_old_tip: Vec<u8>,
    conflict_onto: Vec<u8>,
    conflict_attempt: Vec<u8>,
    conflict_approval: Vec<u8>,
    conflict_pending: Vec<u8>,
    conflict_passed: Vec<u8>,
    pub(crate) own_session: Option<PathBuf>,
}

impl Close {
    fn new(issue: Issue, loop_name: Vec<u8>, self_path: &Path) -> Self {
        Close {
            issue,
            loop_name,
            self_path: self_path.to_path_buf(),
            round: String::new(),
            steps: Steps::Branch,
            start: 0,
            last: 7,
            state: Vec::new(),
            removed: Vec::new(),
            worktree: Vec::new(),
            worktree_path: PathBuf::new(),
            branch: Vec::new(),
            branch_tip: Vec::new(),
            head0: Vec::new(),
            base: Vec::new(),
            main: PathBuf::new(),
            main_branch: Vec::new(),
            main_head: Vec::new(),
            main_tree: Vec::new(),
            main_past: Vec::new(),
            main_gated: Vec::new(),
            main_gated_state: Vec::new(),
            main_gate_state: Vec::new(),
            main_gate_file: PathBuf::new(),
            main_gates: Gates::StillValid,
            main_gitlink_move: false,
            handoff: String::new(),
            decision: String::new(),
            recorded: Vec::new(),
            accepted: Vec::new(),
            proof: Vec::new(),
            found_base: Vec::new(),
            found_tip: Vec::new(),
            files: Vec::new(),
            conflict_active: false,
            conflict_file: PathBuf::new(),
            conflict_mode: None,
            conflict_old_base: Vec::new(),
            conflict_old_tip: Vec::new(),
            conflict_onto: Vec::new(),
            conflict_attempt: Vec::new(),
            conflict_approval: Vec::new(),
            conflict_pending: Vec::new(),
            conflict_passed: Vec::new(),
            own_session: None,
        }
    }

    fn loop_command(&self) -> Vec<u8> {
        issue::loop_command(&self.issue, &self.loop_name)
    }

    fn close_command(&self) -> Vec<u8> {
        let mut out = b"cd ".to_vec();
        out.extend_from_slice(&quote(&path_bytes(&self.issue.root), false));
        out.extend_from_slice(b" && ");
        out.extend_from_slice(&self.loop_command());
        out.extend_from_slice(b" close ");
        out.extend_from_slice(self.issue.id.as_bytes());
        out
    }

    fn next(&self) -> Vec<u8> {
        status::next_step(&self.issue, &self.loop_name)
    }

    fn next_line(&self) -> Vec<u8> {
        let mut out = b"Next: ".to_vec();
        out.extend_from_slice(&self.next());
        out
    }

    fn handoff_path(&self) -> PathBuf {
        self.issue.root.join(&self.handoff)
    }

    fn code_state(&self) -> Vec<u8> {
        status::code_state(&self.issue, &self.handoff)
    }

    fn refuse_code(&self, message: &[u8], next: Vec<u8>) -> u8 {
        refuse_lines(message, &[self.code_state(), next])
    }

    fn accept_or_rework_next(&self) -> Vec<u8> {
        let mut out = b"Next: a person runs ".to_vec();
        out.extend_from_slice(&self.loop_command());
        out.extend_from_slice(b" accept ");
        out.extend_from_slice(self.issue.id.as_bytes());
        out.extend_from_slice(b" --reason TEXT or ");
        if let Some(dir) = &self.issue.blt_dir {
            out.extend_from_slice(b"BLT_DIR=");
            out.extend_from_slice(&quote(dir, false));
            out.push(b' ');
        }
        out.extend_from_slice(b"blt rework ");
        out.extend_from_slice(self.issue.id.as_bytes());
        out.extend_from_slice(b" --reason TEXT");
        out
    }

    fn changed_refusal(&self, detail: &[u8]) -> u8 {
        let mut message = b"the code of ".to_vec();
        message.extend_from_slice(self.issue.id.as_bytes());
        message.extend_from_slice(b" changed after the closer committed it: ");
        message.extend_from_slice(detail);
        refuse_lines(&message, &[self.accept_or_rework_next()])
    }

    fn closed_before_integration(&self) -> u8 {
        refuse_lines(
            &format!(
                "{} is closed, and its accepted code is not on {}. A person reopens it with blt reopen {} or integrates the code by hand.",
                self.issue.id,
                String::from_utf8_lossy(&self.main_branch),
                self.issue.id
            )
            .into_bytes(),
            &[format!(
                "Next: a person runs blt reopen {}, or integrates the code and keeps the issue closed",
                self.issue.id
            )
            .into_bytes()],
        )
    }

    fn pending_refusal(&self) -> u8 {
        refuse_lines(
            &format!(
                "{} is closed, and blt-loop commits its files when this closer session ends: the closer has nothing left to do.",
                self.issue.id
            )
            .into_bytes(),
            &[self.next_line()],
        )
    }

    fn session_running(&self) -> bool {
        SessionState::new(&self.issue).closer_session_running_except(self.own_session.as_deref())
    }

    fn check_registry(&self) -> CloseResult<()> {
        let (registry, source) = match &self.issue.blt_dir {
            Some(dir) => (dir.clone(), "named by BLT_DIR"),
            None => {
                let mut registry = path_bytes(&self.issue.root).into_owned();
                registry.extend_from_slice(b"/.blt");
                (
                    registry,
                    "found from the current directory; BLT_DIR is not set",
                )
            }
        };
        let by_hand = format!(
            "Next: a person integrates the code and closes {} by hand: blt close {} --reason TEXT, then commits the registry",
            self.issue.id, self.issue.id
        )
        .into_bytes();
        let top = git::silent(
            &self.issue.root,
            &[OsStr::new("rev-parse"), OsStr::new("--show-toplevel")],
        )
        .filter(|out| out.status.success())
        .and_then(|out| git::absolute(&git::bytes_path(issue::strip_git_terminator(&out.stdout))))
        .ok_or_else(|| {
            refuse_lines(
                &[
                    b"the registry ".as_slice(),
                    &registry,
                    b" (".as_slice(),
                    source.as_bytes(),
                    b") is not in a git repository, so the closer cannot commit it.".as_slice(),
                ]
                .concat(),
                std::slice::from_ref(&by_hand),
            )
        })?;
        if !self.main.as_os_str().is_empty() && path_bytes(&top) != path_bytes(&self.main) {
            return Err(refuse_lines(
                &[
                    b"the registry ".as_slice(),
                    &registry,
                    b" (".as_slice(),
                    source.as_bytes(),
                    b") is not in the repository of the main checkout ".as_slice(),
                    &path_bytes(&self.main),
                    b", so the closer cannot commit it.".as_slice(),
                ]
                .concat(),
                &[by_hand],
            ));
        }
        Ok(())
    }

    fn close_checks(&mut self) -> CloseResult<()> {
        self.conflict_active = false;
        match self.issue.status.as_str() {
            "review" | "closed" => {}
            _ => {
                return Err(refuse_lines(
                    &format!(
                        "{} is {}: the closer works on an issue in review whose last decision is accepted.",
                        self.issue.id, self.issue.status
                    )
                    .into_bytes(),
                    &[self.next_line()],
                ));
            }
        }
        self.round = format!("{:02}", self.issue.rounds);
        if let Some(rel) = status::gate_accepted(&self.issue, self.issue.rounds) {
            let (message, next) = status::gate_accepted_refusal(&self.issue, &rel, &self.loop_name);
            let line = [b"Next: ".as_slice(), next.as_slice()].concat();
            return Err(refuse_lines(&message, &[line]));
        }
        self.found_base = Vec::new();
        self.found_tip = Vec::new();
        self.branch_tip = Vec::new();
        let dir = format!("{}/review/round-{}", self.issue.docs, self.round);
        self.handoff = format!("{dir}/handoff.md");
        self.decision = format!("{dir}/decision.md");
        let decision_path = self.issue.root.join(&self.decision);
        let decided = if decision_path.is_file() {
            issue::verdict(&decision_path)
        } else {
            "missing".to_string()
        };
        if decided != "accepted" {
            if self.issue.status == "closed" {
                if decided == "missing Verdict section" {
                    return Err(refuse_lines(
                        &format!(
                            "{} is closed, and the last decision (round {}) is not accepted: {} has no ## Verdict heading.",
                            self.issue.id, self.round, self.decision
                        )
                        .into_bytes(),
                        &[self.next_line()],
                    ));
                }
                return Err(refuse_lines(
                    &format!(
                        "{} is closed, and the last decision (round {}) is not accepted: {}.",
                        self.issue.id, self.round, decided
                    )
                    .into_bytes(),
                    &[self.next_line()],
                ));
            }
            if decided == "missing Verdict section" {
                return Err(refuse_lines(
                    &format!(
                        "the last decision of {} (round {}) is not accepted: {} has no ## Verdict heading.",
                        self.issue.id, self.round, self.decision
                    )
                    .into_bytes(),
                    &[self.next_line()],
                ));
            }
            return Err(refuse_lines(
                &format!(
                    "the last decision of {} (round {}) is not accepted: {}.",
                    self.issue.id, self.round, decided
                )
                .into_bytes(),
                &[self.next_line()],
            ));
        }
        self.worktree = Vec::new();
        self.branch = Vec::new();
        let handoff_path = self.handoff_path();
        if handoff_path.is_file() {
            self.worktree = status::recorded(&handoff_path, "Worktree").unwrap_or_default();
            self.branch = status::recorded(&handoff_path, "Branch").unwrap_or_default();
        }
        if self.worktree.is_empty() || self.branch.is_empty() {
            return Err(refuse_lines(
                &format!(
                    "the handoff of {} does not record where the code is: {} has no Worktree: and Branch: lines.",
                    self.issue.id, self.handoff
                )
                .into_bytes(),
                &[format!(
                    "Next: a person writes the lines Worktree: PATH and Branch: NAME above Fingerprint: in {} and runs {} close {} again, or integrates the code and closes {} by hand: blt close {} --reason TEXT",
                    self.handoff,
                    String::from_utf8_lossy(&self.loop_name),
                    self.issue.id,
                    self.issue.id,
                    self.issue.id
                )
                .into_bytes()],
            ));
        }
        self.recorded = issue::recorded_fingerprint(&handoff_path).unwrap_or_default();
        if self.recorded.is_empty() {
            return Err(self.refuse_code(
                &format!(
                    "the code of {} is not the code of the last handoff.",
                    self.issue.id
                )
                .into_bytes(),
                self.accept_or_rework_next(),
            ));
        }
        self.head0 = self
            .recorded
            .strip_prefix(b"HEAD ")
            .unwrap_or(&self.recorded)
            .split(|b| *b == b' ')
            .next()
            .unwrap_or_default()
            .to_vec();
        if self.head0 == b"none" {
            return Err(refuse_lines(
                &format!(
                    "the repository of {} had no commit when the code was handed off.",
                    self.issue.id
                )
                .into_bytes(),
                &[format!(
                    "Next: a person makes the first commit and hands off again, or closes {} by hand: blt close {} --reason TEXT",
                    self.issue.id, self.issue.id
                )
                .into_bytes()],
            ));
        }
        self.worktree_path = self.issue.root.join(os_from_bytes(&self.worktree));
        self.main = PathBuf::new();
        let list;
        if self.worktree_path.is_dir() {
            let close_git = git::line(
                &self.worktree_path,
                &[OsStr::new("rev-parse"), OsStr::new("--absolute-git-dir")],
            )
            .unwrap_or_default();
            if !close_git.is_empty() {
                let close_git_path = git::bytes_path(&close_git);
                if close_git_path.join("rebase-merge").is_dir()
                    || close_git_path.join("rebase-apply").is_dir()
                {
                    let close_common = git::line(
                        &self.worktree_path,
                        &[
                            OsStr::new("rev-parse"),
                            OsStr::new("--path-format=absolute"),
                            OsStr::new("--git-common-dir"),
                        ],
                    )
                    .ok_or(2)?;
                    self.conflict_file = git::bytes_path(&close_common).join(format!(
                        "loop-close-conflict-{}-{}",
                        self.issue.key, self.round
                    ));
                    if conflict::conflict_file(self, ".gitlink").exists() {
                        return Err(conflict::gitlink_refusal(self));
                    }
                    return Err(refuse_lines(
                        &format!(
                            "the rebase of {} is not finished in {}.",
                            self.issue.id,
                            String::from_utf8_lossy(&self.worktree)
                        )
                        .into_bytes(),
                        &[format!(
                            "Next: in {}, fix a conflict and run git -c rerere.enabled=false rebase --continue only with the person's yes for that fix, or run git rebase --abort",
                            String::from_utf8_lossy(&quote(&self.worktree, false))
                        )
                        .into_bytes()],
                    ));
                }
            }
            let symbolic = git::line(
                &self.worktree_path,
                &[
                    OsStr::new("symbolic-ref"),
                    OsStr::new("-q"),
                    OsStr::new("--short"),
                    OsStr::new("HEAD"),
                ],
            )
            .unwrap_or_default();
            if symbolic != self.branch {
                return Err(refuse_lines(
                    &format!(
                        "the code of {} is not on the branch the handoff names: {} (branch {}).",
                        self.issue.id,
                        String::from_utf8_lossy(&self.worktree),
                        String::from_utf8_lossy(&self.branch)
                    )
                    .into_bytes(),
                    &[format!(
                        "Next: check out {} in {}, then run {} close {} again",
                        String::from_utf8_lossy(&self.branch),
                        String::from_utf8_lossy(&quote(&self.worktree, false)),
                        String::from_utf8_lossy(&self.loop_name),
                        self.issue.id
                    )
                    .into_bytes()],
                ));
            }
            list = git::out(
                &self.worktree_path,
                &[
                    OsStr::new("worktree"),
                    OsStr::new("list"),
                    OsStr::new("--porcelain"),
                ],
            )
            .map(|out| out.stdout)
            .unwrap_or_default();
            let git_dir = git::line(
                &self.worktree_path,
                &[OsStr::new("rev-parse"), OsStr::new("--git-dir")],
            )
            .and_then(|rel| git::absolute(&self.worktree_path.join(os_from_bytes(&rel))));
            let common = git::line(
                &self.worktree_path,
                &[OsStr::new("rev-parse"), OsStr::new("--git-common-dir")],
            )
            .and_then(|rel| git::absolute(&self.worktree_path.join(os_from_bytes(&rel))));
            if git_dir.is_some() && git_dir == common {
                self.steps = Steps::Main;
                #[cfg(unix)]
                {
                    self.main = git::bytes_path(&self.worktree);
                }
                #[cfg(windows)]
                {
                    let resolved = git::absolute(&self.worktree_path)
                        .unwrap_or_else(|| crate::paths::plain(&self.worktree_path).into_owned());
                    self.main = preserve_trailing_sep(&self.worktree, &resolved, true);
                }
            }
        } else {
            self.check_registry()?;
            list = git::out(
                &self.issue.root,
                &[
                    OsStr::new("worktree"),
                    OsStr::new("list"),
                    OsStr::new("--porcelain"),
                ],
            )
            .map(|out| out.stdout)
            .unwrap_or_default();
        }
        if self.main.as_os_str().is_empty() {
            self.steps = Steps::Branch;
            if text::lines(&list).nth(1) == Some(b"bare") {
                return Err(refuse_lines(
                    &format!(
                        "{} is a linked worktree of a bare repository: there is no main checkout to merge into.",
                        String::from_utf8_lossy(&self.worktree)
                    )
                    .into_bytes(),
                    &[format!(
                        "Next: a person integrates the code and closes it: blt close {} --reason TEXT",
                        self.issue.id
                    )
                    .into_bytes()],
                ));
            }
            let first = text::lines(&list)
                .next()
                .and_then(|line| line.strip_prefix(b"worktree "))
                .map(<[u8]>::to_vec)
                .unwrap_or_default();
            let main = git::absolute(&git::bytes_path(&first));
            let Some(main) = main else {
                return Err(refuse_lines(
                    &format!(
                        "the main checkout of {} is missing.",
                        String::from_utf8_lossy(&self.worktree)
                    )
                    .into_bytes(),
                    &[format!(
                        "Next: a person integrates the code and closes it: blt close {} --reason TEXT",
                        self.issue.id
                    )
                    .into_bytes()],
                ));
            };
            self.main = main;
        }
        self.check_registry()?;
        self.main_branch = git::line(
            &self.main,
            &[
                OsStr::new("symbolic-ref"),
                OsStr::new("-q"),
                OsStr::new("--short"),
                OsStr::new("HEAD"),
            ],
        )
        .ok_or_else(|| {
            refuse_lines(
                &format!(
                    "the main checkout {} is not on a branch.",
                    String::from_utf8_lossy(&path_bytes(&self.main))
                )
                .into_bytes(),
                &[format!(
                    "Next: check out the target branch in {}, then run {} close {} again",
                    String::from_utf8_lossy(&quote(&path_bytes(&self.main), false)),
                    String::from_utf8_lossy(&self.loop_name),
                    self.issue.id
                )
                .into_bytes()],
            )
        })?;
        self.base = git::line(
            &self.main,
            &[
                OsStr::new("merge-base"),
                os_from_bytes(&self.head0).as_os_str(),
                os_from_bytes(&self.main_branch).as_os_str(),
            ],
        )
        .unwrap_or_else(|| self.head0.clone());
        self.main_past = Vec::new();
        self.main_gates = Gates::StillValid;
        self.last = 7;
        self.removed = Vec::new();
        if self.steps == Steps::Main {
            if self.conflict_mode == Some(ConflictMode::Finish) {
                return Err(conflict::conflict_refusal(
                    self,
                    &format!("no conflict approval was saved for {}.", self.issue.id).into_bytes(),
                    None,
                ));
            }
            self.last = 3;
            self.main_gitlink_move = false;
            proof::main_code(self)?;
            if self.issue.status == "closed" {
                self.start = 3;
                self.state = format!(
                    "committed on {}; {} is closed",
                    String::from_utf8_lossy(&self.main_branch),
                    self.issue.id
                )
                .into_bytes();
            } else {
                proof::main_gate_status(self)?;
                if self.main_gitlink_move
                    && self.main_gated != self.main_head
                    && self.found_tip.is_empty()
                {
                    self.main_gates = Gates::RunAgain;
                }
            }
            let mut files = Vec::new();
            for file in proof::accepted_list(self) {
                if !files.is_empty() {
                    files.push(b' ');
                }
                files.extend_from_slice(&quote(&file, false));
            }
            self.files = files;
        } else {
            let tip = git::line(
                &self.main,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("-q"),
                    OsStr::new("--verify"),
                    git::os(&format!(
                        "refs/heads/{}",
                        String::from_utf8_lossy(&self.branch)
                    ))
                    .as_os_str(),
                ],
            )
            .unwrap_or_default();
            let conflict_git = git::line(
                &self.main,
                &[OsStr::new("rev-parse"), OsStr::new("--absolute-git-dir")],
            )
            .ok_or(2)?;
            self.conflict_file = git::bytes_path(&conflict_git).join(format!(
                "loop-close-conflict-{}-{}",
                self.issue.key, self.round
            ));
            if conflict::conflict_file(self, ".gitlink").exists() {
                return Err(conflict::gitlink_refusal(self));
            }
            if !tip.is_empty() && self.conflict_file.is_file() {
                let text_in = std::fs::read(&self.conflict_file).map_err(|_| 2)?;
                let first = text::lines(&text_in).next().unwrap_or_default();
                let mut fields = first
                    .split(|b| *b == b' ')
                    .filter(|field| !field.is_empty());
                let _base = fields.next().map(<[u8]>::to_vec).unwrap_or_default();
                let saved_tip = fields.next().map(<[u8]>::to_vec).unwrap_or_default();
                let _onto = fields.next().map(<[u8]>::to_vec).unwrap_or_default();
                if tip == saved_tip && std::fs::remove_file(&self.conflict_file).is_err() {
                    return Err(refuse_lines(
                        &format!(
                            "the old conflict approval of {} could not be cleared: {}",
                            self.issue.id,
                            self.conflict_file.display()
                        )
                        .into_bytes(),
                        &[b"Next: fix the save error, then run this command again".to_vec()],
                    ));
                }
            }
            if self.conflict_file.is_file() {
                self.conflict_active = true;
                conflict::checks(self, &tip)?;
            } else if self.conflict_mode == Some(ConflictMode::Finish) {
                return Err(conflict::conflict_refusal(
                    self,
                    &format!("no conflict approval was saved for {}.", self.issue.id).into_bytes(),
                    None,
                ));
            } else if !tip.is_empty() {
                self.branch_tip = tip.clone();
                proof::check_code(self, &tip)?;
                let merged = git::quiet(
                    &self.main,
                    &[
                        OsStr::new("merge-base"),
                        OsStr::new("--is-ancestor"),
                        os_from_bytes(&tip).as_os_str(),
                        os_from_bytes(&self.main_branch).as_os_str(),
                    ],
                ) == Some(0);
                let uncommitted = self.worktree_path.is_dir() && git::dirty(&self.worktree_path);
                if self.issue.status == "closed" && (uncommitted || !merged) {
                    return Err(self.closed_before_integration());
                }
                if uncommitted {
                    self.start = 1;
                } else if merged {
                    self.start = 5;
                    if git::worktree_listed(&self.main, &self.worktree) {
                        self.start = 4;
                    }
                } else if git::quiet(
                    &self.main,
                    &[
                        OsStr::new("merge-base"),
                        OsStr::new("--is-ancestor"),
                        os_from_bytes(&self.main_branch).as_os_str(),
                        os_from_bytes(&tip).as_os_str(),
                    ],
                ) == Some(0)
                {
                    self.start = 3;
                } else {
                    self.start = 2;
                }
            } else {
                if !proof::accepted_worktree_on_main(self)? {
                    if self.issue.status == "closed" {
                        return Err(self.closed_before_integration());
                    }
                    return Err(refuse_lines(
                        &format!(
                            "the accepted code of round {} is not seen on {}.",
                            self.round,
                            String::from_utf8_lossy(&self.main_branch)
                        )
                        .into_bytes(),
                        &[format!(
                            "Next: a person integrates the accepted code, or runs blt rework {} --reason TEXT",
                            self.issue.id
                        )
                        .into_bytes()],
                    ));
                }
                self.removed = b", removed".to_vec();
                self.state = format!(
                    "merged into {}; the worktree and the branch are removed",
                    String::from_utf8_lossy(&self.main_branch)
                )
                .into_bytes();
                self.start = 6;
                if self.issue.status == "closed" {
                    self.start = 7;
                }
            }
        }
        Ok(())
    }

    fn registry_committed(&self) -> bool {
        self.issue.status == "closed" && status::issue_files(&self.issue).is_empty()
    }

    fn close_recorded(&self) -> bool {
        if self.issue.rounds <= 0 {
            return false;
        }
        let dir = self
            .issue
            .path(&format!("review/{}", status::round_name(self.issue.rounds)));
        dir.join("decision.md").is_file()
            && issue::verdict(&dir.join("decision.md")) == "accepted"
            && dir.join("handoff.md").is_file()
            && status::recorded(&dir.join("handoff.md"), "Worktree")
                .is_some_and(|value| !value.is_empty())
            && status::recorded(&dir.join("handoff.md"), "Branch")
                .is_some_and(|value| !value.is_empty())
    }
}

pub(super) fn refuse_lines(message: &[u8], lines: &[Vec<u8>]) -> u8 {
    let mut err = io::stderr().lock();
    let _ = err.write_all(b"blt-loop: ");
    let _ = err.write_all(message);
    let _ = err.write_all(b"\n");
    for line in lines {
        let _ = err.write_all(line);
        let _ = err.write_all(b"\n");
    }
    2
}

fn finish_archived(ctx: &Close) -> u8 {
    refuse_lines(
        &format!(
            "{} is archived or being archived: close --finish does not change it.",
            ctx.issue.id
        )
        .into_bytes(),
        &[ctx.next_line()],
    )
}

fn close_usage() -> u8 {
    refuse_lines(
        b"usage: blt-loop close ID --finish [--summary TEXT]",
        &[b"       blt-loop close ID --finish-conflict [--summary TEXT]".to_vec()],
    )
}

fn close_rebase_usage() -> u8 {
    refuse_lines(
        b"usage: blt-loop close ID --rebase",
        &[b"       blt-loop close ID --approve-conflict KEY".to_vec()],
    )
}

fn close_gate_usage() -> u8 {
    refuse_lines(
        b"usage: blt-loop close ID (--check-base | --gates-passed CHECK)",
        &[],
    )
}

fn finish_failed(ctx: &Close, lines: &[Vec<u8>], failed: &[u8]) -> u8 {
    let mut out = io::stdout().lock();
    for line in lines {
        let _ = out.write_all(line);
        let _ = out.write_all(b"\n");
    }
    drop(out);
    let mut flag = b"--finish".to_vec();
    if ctx.conflict_active {
        flag = b"--finish-conflict".to_vec();
        if ctx.issue.status == "review" {
            flag.extend_from_slice(b" --summary TEXT");
        }
    }
    refuse_lines(
        &[
            ctx.issue.id.as_bytes(),
            b": ".as_slice(),
            failed,
            b" failed; the steps before it are done.".as_slice(),
        ]
        .concat(),
        &[format!(
            "Next: fix the cause, then run {} close {} {}",
            String::from_utf8_lossy(&ctx.loop_command()),
            ctx.issue.id,
            String::from_utf8_lossy(&flag)
        )
        .into_bytes()],
    )
}

fn finish_line(lines: &mut Vec<Vec<u8>>, line: Vec<u8>) {
    lines.push(line);
}

fn finish_next(ctx: &Close) -> Vec<u8> {
    let step = ctx.next();
    let upstream = issue::command("git", &ctx.issue.root)
        .ok()
        .and_then(|mut cmd| {
            cmd.args([
                OsStr::new("remote"),
                OsStr::new("get-url"),
                OsStr::new("upstream"),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .ok()
        })
        .is_some_and(|status| status.success());
    if !upstream {
        return step;
    }
    let mut offer = b"optional: ".to_vec();
    offer.extend_from_slice(&ctx.loop_command());
    offer.extend_from_slice(b" contribute ");
    offer.extend_from_slice(ctx.issue.id.as_bytes());
    offer.extend_from_slice(b" (a pull request to upstream)");
    if step == b"none" {
        return offer;
    }
    let archive_mark = format!(" archive {}", ctx.issue.id);
    if step.starts_with(b"optional: ") && step.ends_with(archive_mark.as_bytes()) {
        let mut out = step;
        out.extend_from_slice(b", then ");
        out.extend_from_slice(&offer);
        return out;
    }
    step
}

fn issue_top_and_prefix(issue: &Issue) -> Option<(PathBuf, String)> {
    status::issue_prefix(issue)
}

fn close_code_note_recorded(ctx: &Close, note: &[u8]) -> bool {
    let Some((top, prefix)) = issue_top_and_prefix(&ctx.issue) else {
        return false;
    };
    let path = format!("{prefix}.blt/closed/{}.md", ctx.issue.key);
    let Some(prior) = git::silent(
        &top,
        &[
            OsStr::new("log"),
            OsStr::new("-1"),
            OsStr::new("--diff-filter=AM"),
            OsStr::new("--format=%H"),
            OsStr::new("HEAD"),
            OsStr::new("--"),
            git::os(&path).as_os_str(),
        ],
    )
    .filter(|out| out.status.success())
    .map(|out| issue::strip_git_terminator(&out.stdout).to_vec()) else {
        return false;
    };
    let count = |bytes: &[u8]| -> usize {
        text::lines(bytes)
            .filter(|line| code_commit_note(line) == Some(note))
            .count()
    };
    let mut before = 0;
    if !prior.is_empty() {
        let spec = format!("{}:{}", String::from_utf8_lossy(&prior), path);
        let Some(blob) = git::silent(&top, &[OsStr::new("show"), git::os(&spec).as_os_str()])
            .filter(|out| out.status.success())
            .map(|out| out.stdout)
        else {
            return false;
        };
        let mut section = false;
        let mut rest = Vec::new();
        for line in text::lines(&blob) {
            if line == b"## Notes" {
                section = true;
                rest.clear();
                continue;
            }
            if !section {
                continue;
            }
            rest.extend_from_slice(line);
            rest.push(b'\n');
        }
        before = count(&rest);
    }
    count(ctx.issue.notes.as_bytes()) > before
}

fn code_commit_note(line: &[u8]) -> Option<&[u8]> {
    let rest = line.strip_prefix(b"- ")?;
    let date_end = rest.iter().position(|b| *b == b' ')?;
    let rest = &rest[date_end + 1..];
    let time_end = rest.iter().position(|b| *b == b' ')?;
    let rest = &rest[time_end + 1..];
    rest.strip_prefix(b"UTC closer: ")
        .filter(|note| note.starts_with(b"code commits: "))
}

fn blt_run(issue: &Issue, args: &[&OsStr]) -> Option<()> {
    let mut cmd = issue::command("blt", &issue.root).ok()?;
    cmd.args(args)
        .stdout(Stdio::null())
        .stdin(Stdio::null())
        .stderr(Stdio::inherit());
    if let Some(dir) = &issue.blt_dir {
        cmd.env("BLT_DIR", os_from_bytes(dir));
    }
    cmd.status()
        .ok()
        .filter(|status| status.success())
        .map(|_| ())
}

fn commit_issue_files(ctx: &Close, extra: &[Vec<u8>]) -> CloseResult<Vec<u8>> {
    let Some((top, prefix)) = issue_top_and_prefix(&ctx.issue) else {
        return Err(1);
    };
    let mut subject = format!("Record the sessions of {}", ctx.issue.title).into_bytes();
    let key_file = format!("{}.md", ctx.issue.key);
    let mut files = Vec::new();
    for file in status::issue_files(&ctx.issue)
        .into_iter()
        .chain(extra.iter().cloned())
    {
        if file.is_empty() || files.contains(&file) {
            continue;
        }
        let rel = file
            .strip_prefix(prefix.as_bytes())
            .unwrap_or(&file)
            .to_vec();
        files.push(file);
        let mut parts = rel.split(|b| *b == b'/');
        let mut count = 1;
        if parts.next() != Some(b".blt") {
            continue;
        }
        let mut last = Vec::new();
        for part in parts {
            count += 1;
            last = part.to_vec();
        }
        if count == 3 && last == key_file.as_bytes() {
            subject = format!("Close {}", ctx.issue.title).into_bytes();
        }
    }
    let registry = crate::stats::registry_dir(&ctx.issue.root, ctx.issue.blt_dir.as_deref());
    let stats_abs = registry.join("stats.jsonl");
    if stats_abs.is_file() {
        let stats_canon = crate::paths::canonical(&stats_abs).unwrap_or(stats_abs);
        if let Ok(rel) = stats_canon.strip_prefix(&top) {
            let bytes = path_bytes(rel).into_owned();
            if !files.contains(&bytes) {
                files.push(bytes);
            }
        }
    }
    if files.is_empty() {
        return Err(1);
    }
    let Some(mut real_index) = git::line(
        &top,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("--git-path"),
            OsStr::new("index"),
        ],
    )
    .map(|rel| {
        let rel = git::bytes_path(&rel);
        if rel.is_absolute() {
            rel
        } else {
            top.join(rel)
        }
    }) else {
        return Err(1);
    };
    real_index = git::absolute(&real_index).unwrap_or(real_index);
    let lock = real_index.with_file_name(format!(
        "{}.lock",
        real_index.file_name().unwrap_or_default().to_string_lossy()
    ));
    if lock.exists() {
        let mut err = io::stderr().lock();
        let _ = err.write_all(
            format!(
                "fatal: Unable to create {}.lock: File exists.\n",
                real_index.display()
            )
            .as_bytes(),
        );
        return Err(1);
    }
    let temp_index = real_index.with_file_name(format!(
        "{}.loop-finish.{}",
        real_index.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    let _ = fs::remove_file(&temp_index);
    let indexed = |args: &[&OsStr]| -> bool {
        issue::command("git", &top)
            .ok()
            .map(|mut cmd| {
                cmd.env(
                    "GIT_INDEX_FILE",
                    crate::paths::plain(&temp_index).as_os_str(),
                )
                .args(args)
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .status()
            })
            .is_some_and(|status| status.is_ok_and(|status| status.success()))
    };
    let file_args: Vec<OsString> = files.iter().map(|file| os_from_bytes(file)).collect();
    let add_args: Vec<&OsStr> = [
        OsStr::new("--literal-pathspecs"),
        OsStr::new("add"),
        OsStr::new("-A"),
        OsStr::new("--"),
    ]
    .into_iter()
    .chain(file_args.iter().map(OsString::as_os_str))
    .collect();
    let reset_args: Vec<&OsStr> = [
        OsStr::new("--literal-pathspecs"),
        OsStr::new("reset"),
        OsStr::new("-q"),
        OsStr::new("--"),
    ]
    .into_iter()
    .chain(file_args.iter().map(OsString::as_os_str))
    .collect();
    let ok = indexed(&[OsStr::new("read-tree"), OsStr::new("HEAD")])
        && indexed(&add_args)
        && indexed(&[
            OsStr::new("commit"),
            OsStr::new("-q"),
            OsStr::new("-m"),
            os_from_bytes(&subject).as_os_str(),
        ]);
    let _ = fs::remove_file(&temp_index);
    if !ok {
        return Err(1);
    }
    let reset_ok = issue::command("git", &top)
        .ok()
        .map(|mut cmd| {
            cmd.args(&reset_args)
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .status()
        })
        .is_some_and(|status| status.is_ok_and(|status| status.success()));
    if !reset_ok {
        return Err(1);
    }
    let short = git::line(
        &top,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("--short"),
            OsStr::new("HEAD"),
        ],
    )
    .unwrap_or_default();
    let mut committed = short;
    committed.push(b' ');
    committed.extend_from_slice(&subject);
    Ok(committed)
}

fn finish_run(ctx: &mut Close, summary: Option<Vec<u8>>, from_session: bool) -> CloseResult<()> {
    if ctx.issue.status == "closed" {
        match status::archive_state(&ctx.issue) {
            "committed" | "uncommitted" => return Err(finish_archived(ctx)),
            _ => {}
        }
        let summary_path = format!("{}/summary.md", ctx.issue.docs);
        let dirty = issue::git_run(
            &ctx.issue.root,
            &[
                OsStr::new("--no-optional-locks"),
                OsStr::new("status"),
                OsStr::new("--porcelain"),
                OsStr::new("--untracked-files=all"),
                OsStr::new("--"),
                git::os(&summary_path).as_os_str(),
            ],
        )
        .map(|out| out.stdout)
        .unwrap_or_default();
        if !dirty.is_empty() {
            return Err(finish_archived(ctx));
        }
    }
    let mut remove_worktree: Option<Vec<u8>> = None;
    let mut delete_branch = false;
    if ctx.issue.status != "closed" || ctx.close_recorded() {
        ctx.close_checks()?;
        if ctx.steps == Steps::Branch && !ctx.conflict_active {
            let close_base = if ctx.found_base.is_empty() {
                proof::closer_lines(ctx, "Change base")
                    .last()
                    .cloned()
                    .unwrap_or_default()
            } else {
                ctx.found_base.clone()
            };
            let close_tip = if ctx.found_tip.is_empty() {
                ctx.branch_tip.clone()
            } else {
                ctx.found_tip.clone()
            };
            if !close_tip.is_empty() {
                let close_base = if close_base.is_empty() {
                    ctx.base.clone()
                } else {
                    close_base
                };
                proof::check_gitlinks(ctx, &close_tip, &close_base)?;
            }
        }
        let merged_start = if ctx.steps == Steps::Main { 2 } else { 4 };
        if ctx.start < merged_start {
            if ctx.conflict_active {
                return Err(refuse_lines(
                    &format!(
                        "{}: the code is not merged into {} yet.",
                        ctx.issue.id,
                        String::from_utf8_lossy(&ctx.main_branch)
                    )
                    .into_bytes(),
                    &[b"Next: merge the branch with git merge --ff-only, then run this command again".to_vec()],
                ));
            }
            return Err(refuse_lines(
                &format!(
                    "{}: the code is not merged into {} yet.",
                    ctx.issue.id,
                    String::from_utf8_lossy(&ctx.main_branch)
                )
                .into_bytes(),
                &[format!(
                    "Next: {} close {}",
                    String::from_utf8_lossy(&ctx.loop_command()),
                    ctx.issue.id
                )
                .into_bytes()],
            ));
        }
        if ctx.issue.status != "closed" && summary.is_none() {
            return Err(close_usage());
        }
        if ctx.steps == Steps::Main && ctx.main_gates == Gates::RunAgain {
            let past = proof::main_gate_commits(&ctx.main, &ctx.main_gated, &ctx.main_head)?;
            if !past.is_empty() {
                let mut err = io::stderr().lock();
                let _ = err.write_all(b"Commits since the gate base:\n");
                let _ = err.write_all(&past);
            }
            return Err(refuse_lines(
                &format!(
                    "the gates of {} must run again for the code on {}.",
                    ctx.issue.id,
                    String::from_utf8_lossy(&ctx.main_branch)
                )
                .into_bytes(),
                &[format!(
                    "Next: run {} close {} and do the steps it prints",
                    String::from_utf8_lossy(&ctx.loop_command()),
                    ctx.issue.id
                )
                .into_bytes()],
            ));
        }
        if ctx.steps == Steps::Branch {
            remove_worktree = git::worktree_entry(&ctx.main, &ctx.worktree);
            delete_branch = git::silent(
                &ctx.main,
                &[
                    OsStr::new("rev-parse"),
                    OsStr::new("-q"),
                    OsStr::new("--verify"),
                    git::os(&format!(
                        "refs/heads/{}",
                        String::from_utf8_lossy(&ctx.branch)
                    ))
                    .as_os_str(),
                ],
            )
            .is_some_and(|out| out.status.success());
        }
        if from_session && (remove_worktree.is_some() || delete_branch) {
            let flag = if ctx.conflict_active {
                "--finish-conflict"
            } else {
                "--finish"
            };
            let mut out = io::stdout().lock();
            let _ = writeln!(
                out,
                "Not committed: {} has closer steps left: {} close {} {}",
                ctx.issue.id,
                String::from_utf8_lossy(&ctx.loop_command()),
                ctx.issue.id,
                flag
            );
            return Ok(());
        }
    } else if ctx.conflict_mode == Some(ConflictMode::Finish) {
        return Err(conflict::conflict_refusal(
            ctx,
            &format!("no conflict approval was saved for {}.", ctx.issue.id).into_bytes(),
            None,
        ));
    }
    if ctx.issue.status == "closed" && remove_worktree.is_none() && !delete_branch {
        if !status::new_case(&ctx.issue) {
            return Err(refuse_lines(
                &format!(
                    "{} is closed and its registry files are committed: the closer has nothing left to do.",
                    ctx.issue.id
                )
                .into_bytes(),
                &[ctx.next_line()],
            ));
        }
        if ctx.session_running() {
            return Err(ctx.pending_refusal());
        }
    }
    let mut lines = Vec::new();
    if ctx.conflict_active && ctx.issue.status == "review" {
        let dir = ctx
            .handoff
            .rsplit_once('/')
            .map(|(dir, _)| dir.to_string())
            .unwrap_or_default();
        if conflict::report(ctx).is_err() {
            return Err(finish_failed(
                ctx,
                &lines,
                format!("the conflict fix report {dir}/conflict-fix.diff").as_bytes(),
            ));
        }
        finish_line(
            &mut lines,
            format!("Conflict fix: {dir}/conflict-fix.diff").into_bytes(),
        );
    }
    if let Some(ref listed) = remove_worktree {
        let removed_ok = issue::command("git", &ctx.main)
            .ok()
            .map(|mut cmd| {
                cmd.args([
                    OsStr::new("worktree"),
                    OsStr::new("remove"),
                    os_from_bytes(listed).as_os_str(),
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .status()
            })
            .is_some_and(|status| status.is_ok_and(|status| status.success()));
        if !removed_ok {
            return Err(finish_failed(
                ctx,
                &lines,
                format!(
                    "git worktree remove {}",
                    String::from_utf8_lossy(&ctx.worktree)
                )
                .as_bytes(),
            ));
        }
        finish_line(
            &mut lines,
            [b"Worktree: removed ".as_slice(), &ctx.worktree].concat(),
        );
    }
    if delete_branch {
        let deleted_ok = issue::command("git", &ctx.main)
            .ok()
            .map(|mut cmd| {
                cmd.args([
                    OsStr::new("branch"),
                    OsStr::new("-d"),
                    os_from_bytes(&ctx.branch).as_os_str(),
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .status()
            })
            .is_some_and(|status| status.is_ok_and(|status| status.success()));
        if !deleted_ok {
            return Err(finish_failed(
                ctx,
                &lines,
                format!("git branch -d {}", String::from_utf8_lossy(&ctx.branch)).as_bytes(),
            ));
        }
        finish_line(
            &mut lines,
            [b"Branch: deleted ".as_slice(), &ctx.branch].concat(),
        );
    }
    if ctx.issue.status != "closed" {
        let note = proof::code_commits(ctx);
        let note_ok = close_code_note_recorded(ctx, &note)
            || blt_run(
                &ctx.issue,
                &[
                    OsStr::new("note"),
                    OsStr::new(&ctx.issue.id),
                    OsStr::new("--by"),
                    OsStr::new("closer"),
                    os_from_bytes(&note).as_os_str(),
                ],
            )
            .is_some();
        if !note_ok {
            return Err(finish_failed(
                ctx,
                &lines,
                format!("blt note {}", ctx.issue.id).as_bytes(),
            ));
        }
        let summary_arg = summary.clone().unwrap_or_default();
        if blt_run(
            &ctx.issue,
            &[
                OsStr::new("close"),
                OsStr::new(&ctx.issue.id),
                OsStr::new("--reason"),
                git::os(&format!("accepted in round {}", ctx.round)).as_os_str(),
                OsStr::new("--summary"),
                os_from_bytes(&summary_arg).as_os_str(),
            ],
        )
        .is_none()
        {
            return Err(finish_failed(
                ctx,
                &lines,
                format!("blt close {}", ctx.issue.id).as_bytes(),
            ));
        }
        finish_line(
            &mut lines,
            format!("Closed: {} (accepted in round {})", ctx.issue.id, ctx.round).into_bytes(),
        );
        ctx.issue = contract_role::reload(&ctx.issue, OsStr::new(&ctx.issue.id))?;
    }
    let added_proposals = proposals::added(&ctx.issue);
    if status::new_case(&ctx.issue) {
        if ctx.session_running() {
            finish_line(
                &mut lines,
                format!(
                    "Commit: blt-loop commits the files of {} when this session ends",
                    ctx.issue.id
                )
                .into_bytes(),
            );
        } else {
            match commit_issue_files(ctx, &proposals::files(&added_proposals)) {
                Ok(committed) => {
                    finish_line(&mut lines, [b"Commit: ".as_slice(), &committed].concat());
                }
                Err(_) => {
                    return Err(finish_failed(
                        ctx,
                        &lines,
                        format!("the commit of the files of {}", ctx.issue.id).as_bytes(),
                    ));
                }
            }
        }
    }
    finish_line(&mut lines, proposals::line(&added_proposals));
    let mut out = io::stdout().lock();
    if from_session {
        for line in &lines {
            if line.starts_with(b"Commit: ") {
                let _ = out.write_all(line);
                let _ = out.write_all(b"\n");
            }
        }
        return Ok(());
    }
    let _ = out.write_all(format!("{}: finished\n", ctx.issue.id).as_bytes());
    for line in &lines {
        let _ = out.write_all(line);
        let _ = out.write_all(b"\n");
    }
    let _ = out.write_all(b"Next: ");
    let _ = out.write_all(&finish_next(ctx));
    let _ = out.write_all(b"\n");
    Ok(())
}

fn load_close(id: &OsStr, self_path: &Path) -> Result<(Issue, Vec<u8>), u8> {
    let here = issue::working_dir_and_tools()?;
    let issue = issue::load(id, &here)?;
    if let Some(code) = crate::write_dirs::refuse(&issue.root) {
        return Err(code);
    }
    Ok((issue, issue::loop_name(self_path)))
}

pub(crate) fn session_commit(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let id = args.first().map(|arg| arg.as_os_str()).unwrap_or_default();
    let own = args.get(1).map(PathBuf::from);
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    let issue = match issue::load(id, &here) {
        Ok(issue) => issue,
        Err(code) => return Ok(code),
    };
    if !status::new_case(&issue) {
        return Ok(0);
    }
    let loop_name = issue::loop_name(self_path);
    let mut ctx = Close::new(issue, loop_name, self_path);
    ctx.own_session = own;
    match finish_run(&mut ctx, None, true) {
        Ok(()) => Ok(0),
        Err(code) => Ok(code),
    }
}

fn lock_command(issue: &Issue, loop_name: &[u8], args: &[OsString]) -> Vec<u8> {
    let mut out = issue::loop_command(issue, loop_name);
    out.extend_from_slice(b" close");
    for arg in args {
        out.push(b' ');
        out.extend_from_slice(&quote(arg.as_encoded_bytes(), true));
    }
    out.extend_from_slice(b" again");
    out
}

fn take_close_lock(
    issue: &Issue,
    loop_name: &[u8],
    kind: &str,
    holder: &str,
    args: &[OsString],
) -> CloseResult<()> {
    let next = lock_command(issue, loop_name, args);
    let timeout = close_lock::wait_duration();
    let result = close_lock::acquire_wait(
        &issue.root,
        issue.blt_dir.as_deref(),
        loop_name,
        kind,
        holder,
        std::process::id(),
        timeout,
        &mut |id| {
            let mut out = io::stdout().lock();
            let _ = writeln!(out, "{}", close_lock::wait_line(id));
            let _ = out.flush();
        },
    )
    .map_err(|error| {
        let _ = error;
        2u8
    })?;
    match result {
        Ok(()) => Ok(()),
        Err(holder) => {
            let mut line = b"Next: ".to_vec();
            line.extend_from_slice(&next);
            Err(refuse_lines(
                format!("{holder} holds the close lock; the wait timed out.").as_bytes(),
                &[line],
            ))
        }
    }
}

fn reload_close_issue(issue: &Issue) -> Result<Issue, u8> {
    issue::load_at(
        OsStr::new(&issue.id),
        issue.root.clone(),
        issue.blt_dir.clone(),
    )
}

fn archive_close_locked(args: &[OsString], issue: &Issue, loop_name: &[u8]) -> io::Result<u8> {
    take_close_lock(issue, loop_name, "archive", &issue.id, args)
        .map_err(|_| io::Error::other("lock"))?;
    let result = crate::archive::close(args, &issue.root, issue.blt_dir.as_deref(), loop_name);
    let _ = close_lock::release_archive(&issue.root, &issue.id, std::process::id());
    result
}

fn close_finish(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let mut finish_id: Option<&OsStr> = None;
    let mut finish_flag = None;
    let mut finish_summary: Option<Vec<u8>> = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_encoded_bytes();
        match arg {
            b"--finish" | b"--finish-conflict" => {
                if finish_flag.is_some() {
                    return Ok(close_usage());
                }
                finish_flag = Some(arg);
            }
            b"--summary" => {
                if index + 1 >= args.len() || args[index + 1].as_encoded_bytes().is_empty() {
                    return Ok(close_usage());
                }
                finish_summary = Some(args[index + 1].as_encoded_bytes().to_vec());
                index += 1;
            }
            _ if arg.starts_with(b"-") => return Ok(close_usage()),
            _ => {
                if finish_id.is_some_and(|id| !id.is_empty()) {
                    return Ok(close_usage());
                }
                finish_id = Some(args[index].as_os_str());
            }
        }
        index += 1;
    }
    let Some(id) = finish_id.filter(|id| !id.is_empty()) else {
        return Ok(close_usage());
    };
    if id.as_encoded_bytes().iter().copied().any(text::c_space) {
        return Ok(refuse_lines(b"invalid issue ID", &[]));
    }
    let (issue, loop_name) = match load_close(id, self_path) {
        Ok(loaded) => loaded,
        Err(code) => return Ok(code),
    };
    match take_close_lock(&issue, &loop_name, "by hand", &issue.id, args) {
        Ok(()) => {}
        Err(code) => return Ok(code),
    }
    let fresh = match reload_close_issue(&issue) {
        Ok(fresh) => fresh,
        Err(code) => {
            let _ = close_lock::release_by_hand(&issue.root, &issue.id);
            return Ok(code);
        }
    };
    let mut ctx = Close::new(fresh, loop_name, self_path);
    if finish_flag == Some(b"--finish-conflict") {
        ctx.conflict_mode = Some(ConflictMode::Finish);
    }
    match finish_run(&mut ctx, finish_summary, false) {
        Ok(()) => {
            let _ = close_lock::release_by_hand(&ctx.issue.root, &ctx.issue.id);
            Ok(0)
        }
        Err(code) => Ok(code),
    }
}

fn close_rebase_entry(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    if args.len() < 2 {
        return Ok(close_rebase_usage());
    }
    let first = args[0].as_encoded_bytes();
    if first.is_empty() || first.starts_with(b"-") || first.iter().copied().any(text::c_space) {
        return Ok(close_rebase_usage());
    }
    let flag = args[1].as_encoded_bytes();
    let mut key: Option<Vec<u8>> = None;
    match flag {
        b"--rebase" => {
            if args.len() != 2 {
                return Ok(close_rebase_usage());
            }
        }
        b"--approve-conflict" => {
            if args.len() != 3 {
                return Ok(close_rebase_usage());
            }
            let check = args[2].as_encoded_bytes();
            let valid = {
                let mut parts = check.split(|b| *b == b':');
                let target = parts.next().unwrap_or_default();
                let digest = parts.next();
                parts.next().is_none()
                    && digest.is_some()
                    && !target.is_empty()
                    && !digest.unwrap_or_default().is_empty()
                    && check
                        .iter()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b) || *b == b':')
            };
            if !valid {
                return Ok(close_rebase_usage());
            }
            key = Some(check.to_vec());
        }
        _ => return Ok(close_rebase_usage()),
    }
    let (issue, loop_name) = match load_close(args[0].as_os_str(), self_path) {
        Ok(loaded) => loaded,
        Err(code) => return Ok(code),
    };
    match take_close_lock(&issue, &loop_name, "by hand", &issue.id, args) {
        Ok(()) => {}
        Err(code) => return Ok(code),
    }
    let fresh = match reload_close_issue(&issue) {
        Ok(fresh) => fresh,
        Err(code) => {
            let _ = close_lock::release_by_hand(&issue.root, &issue.id);
            return Ok(code);
        }
    };
    let mut ctx = Close::new(fresh, loop_name, self_path);
    match conflict::rebase(&mut ctx, key.as_deref()) {
        Ok(()) => Ok(0),
        Err(code) => Ok(code),
    }
}

fn close_gate_entry(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let mut gate_flag: Option<&[u8]> = None;
    let mut gate_check: Vec<u8> = Vec::new();
    let mut gate_id: Option<&OsStr> = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_encoded_bytes();
        match arg {
            b"--check-base" => {
                if gate_flag.is_some() {
                    return Ok(close_gate_usage());
                }
                gate_flag = Some(arg);
            }
            b"--gates-passed" => {
                if gate_flag.is_some() || index + 1 >= args.len() {
                    return Ok(close_gate_usage());
                }
                let check = args[index + 1].as_encoded_bytes();
                if check.is_empty() || !check.iter().all(|b| b.is_ascii_alphanumeric()) {
                    return Ok(close_gate_usage());
                }
                gate_flag = Some(arg);
                gate_check = check.to_vec();
                index += 1;
            }
            _ if arg.starts_with(b"-") => return Ok(close_gate_usage()),
            _ => {
                if gate_id.is_some_and(|id| !id.is_empty()) {
                    return Ok(close_gate_usage());
                }
                gate_id = Some(args[index].as_os_str());
            }
        }
        index += 1;
    }
    let (Some(id), Some(flag)) = (gate_id.filter(|id| !id.is_empty()), gate_flag) else {
        return Ok(close_gate_usage());
    };
    if id.as_encoded_bytes().iter().copied().any(text::c_space) {
        return Ok(refuse_lines(b"invalid issue ID", &[]));
    }
    let (issue, loop_name) = match load_close(id, self_path) {
        Ok(loaded) => loaded,
        Err(code) => return Ok(code),
    };
    match take_close_lock(&issue, &loop_name, "by hand", &issue.id, args) {
        Ok(()) => {}
        Err(code) => return Ok(code),
    }
    let fresh = match reload_close_issue(&issue) {
        Ok(fresh) => fresh,
        Err(code) => {
            let _ = close_lock::release_by_hand(&issue.root, &issue.id);
            return Ok(code);
        }
    };
    let mut ctx = Close::new(fresh, loop_name, self_path);
    match gates::gate_command(&mut ctx, flag, &gate_check) {
        Ok(()) => Ok(0),
        Err(code) => Ok(code),
    }
}

fn filter_steps(rendered: &[u8], start: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut item = 0u32;
    let mut print_item = false;
    for line in text::lines(rendered) {
        let digits = line.iter().take_while(|b| b.is_ascii_digit()).count();
        if digits > 0 && line.get(digits) == Some(&b'.') && line.get(digits + 1) == Some(&b' ') {
            item = String::from_utf8_lossy(&line[..digits])
                .parse::<u32>()
                .unwrap_or(0);
            print_item = item >= start;
            if print_item {
                out.extend_from_slice(line);
                out.push(b'\n');
            }
            continue;
        }
        if item > 0 && line.starts_with(b"   ") {
            if print_item {
                out.extend_from_slice(line);
                out.push(b'\n');
            }
            continue;
        }
        item = 0;
        out.extend_from_slice(line);
        out.push(b'\n');
    }
    out
}

fn show(ctx: &mut Close) -> CloseResult<()> {
    ctx.close_checks()?;
    if ctx.start == ctx.last {
        if ctx.registry_committed() {
            return Err(refuse_lines(
                &format!(
                    "{} is closed and its registry files are committed: the closer has nothing left to do.",
                    ctx.issue.id
                )
                .into_bytes(),
                &[ctx.next_line()],
            ));
        }
        if status::new_case(&ctx.issue) && ctx.session_running() {
            return Err(ctx.pending_refusal());
        }
    }
    let (shown_last, shown_start) = if ctx.steps == Steps::Main {
        (2, ctx.start.min(2))
    } else {
        (4, ctx.start.min(4))
    };
    let close_cmd = ctx.close_command();
    let mut finish_cmd = close_cmd.clone();
    finish_cmd.extend_from_slice(b" --finish");
    if ctx.issue.status == "review" {
        finish_cmd.extend_from_slice(b" --summary TEXT");
    }
    let mut gate_check = Vec::new();
    if ctx.steps == Steps::Main && ctx.main_gates == Gates::RunAgain {
        proof::main_gate_snapshot(ctx)?;
        let check = gates::new_gate_check(&ctx.main_gate_file).and_then(|token| {
            let pending = format!(
                "{} {} {}",
                String::from_utf8_lossy(&token),
                String::from_utf8_lossy(&ctx.main_head),
                String::from_utf8_lossy(&ctx.main_gate_state)
            );
            gates::save_gate_state(
                &ctx.main_gate_file,
                &[
                    ctx.main_gated.as_slice(),
                    pending.as_bytes(),
                    ctx.main_gated_state.as_slice(),
                ],
            )
            .map(|_| token)
        });
        match check {
            Ok(token) => gate_check = token,
            Err(_) => {
                return Err(refuse_lines(
                    &format!(
                        "the gate state of {} could not be saved: {}",
                        ctx.issue.id,
                        ctx.main_gate_file.display()
                    )
                    .into_bytes(),
                    &[b"Next: run this command again".to_vec()],
                ));
            }
        }
    }
    let loop_call =
        text::render_loop_name(&ctx.self_path, &ctx.loop_name, ctx.issue.blt_dir.as_deref());
    let blt = issue::blt_command(&ctx.issue);
    let worktree_q = quote(&ctx.worktree, false);
    let branch_q = quote(&ctx.branch, false);
    let main_q = quote(&path_bytes(&ctx.main), false);
    let main_branch_q = quote(&ctx.main_branch, false);
    let root_q = quote(&path_bytes(&ctx.issue.root), false);
    let config_shown = config::read_project(&ctx.issue.root, ctx.issue.blt_dir.as_deref()).shown;
    let fields: Vec<(&[u8], &[u8])> = vec![
        (b"ID", ctx.issue.id.as_bytes()),
        (b"ROUND", ctx.round.as_bytes()),
        (b"AUDITOR", b""),
        (b"LOOP", &loop_call),
        (b"DOCS", ctx.issue.docs.as_bytes()),
        (b"HANDOFF", ctx.handoff.as_bytes()),
        (b"REPORT", b""),
        (b"DECISION", ctx.decision.as_bytes()),
        (b"PREVIOUS", b"none"),
        (b"DOCUMENT", b"none"),
        (b"BLT", &blt),
        (b"WORKTREE", &worktree_q),
        (b"BRANCH", &branch_q),
        (b"MAIN", &main_q),
        (b"MAIN_BRANCH", &main_branch_q),
        (b"KEY", ctx.issue.key.as_bytes()),
        (b"ROOT", &root_q),
        (b"FILES", &ctx.files),
        (b"FINISH", &finish_cmd),
        (b"CLOSE_COMMAND", &close_cmd),
        (b"CONFIG", &config_shown),
        (b"LOOP_FILE", b""),
    ];
    let mut out = Vec::new();
    out.extend_from_slice(b"Role:  closer\n");
    out.extend_from_slice(format!("Issue: {} ({})\n", ctx.issue.id, ctx.issue.status).as_bytes());
    if !ctx.round.is_empty() {
        out.extend_from_slice(format!("Round: {}\n", ctx.round).as_bytes());
    }
    out.extend_from_slice(b"Root:  ");
    out.extend_from_slice(&path_bytes(&ctx.issue.root));
    out.extend_from_slice(b" (paths below are relative to it)\n");
    out.extend_from_slice(&crate::write_dirs::resolve(&ctx.issue.root, None).header(true));
    out.extend_from_slice(b"Worktree: ");
    out.extend_from_slice(&ctx.worktree);
    out.extend_from_slice(b" (branch ");
    out.extend_from_slice(&ctx.branch);
    out.extend_from_slice(&ctx.removed);
    out.extend_from_slice(b")\n");
    out.extend_from_slice(b"Code:  ");
    out.extend_from_slice(&ctx.state);
    out.push(b'\n');
    out.extend_from_slice(b"Main:  ");
    out.extend_from_slice(&path_bytes(&ctx.main));
    out.extend_from_slice(b" (branch ");
    out.extend_from_slice(&ctx.main_branch);
    out.extend_from_slice(b")\n");
    if ctx.steps == Steps::Main {
        out.extend_from_slice(
            b"Mode:  the code is in the main checkout: no rebase, merge, or removal\n",
        );
        if !ctx.main_past.is_empty() {
            out.extend_from_slice(b"Commits since the handoff:\n");
            out.extend_from_slice(&ctx.main_past);
        }
        out.extend_from_slice(format!("Gates: {}\n", ctx.main_gates.text()).as_bytes());
        if !gate_check.is_empty() {
            let mut save = b"Save the pass: `".to_vec();
            save.extend_from_slice(&close_cmd);
            save.extend_from_slice(b" --gates-passed ");
            save.extend_from_slice(&gate_check);
            save.extend_from_slice(b"`\n");
            out.extend_from_slice(&save);
        }
    } else {
        out.extend_from_slice(
            b"Mode:  the code is on its own branch: rebase, merge, and removal\n",
        );
    }
    if shown_start > 1 {
        out.extend_from_slice(
            format!(
                "Start: step {} of {} (the steps before it are done)\n",
                shown_start, shown_last
            )
            .as_bytes(),
        );
    } else {
        out.extend_from_slice(format!("Start: step 1 of {}\n", shown_last).as_bytes());
    }
    out.extend_from_slice(format!("Decision: accepted ({})\n", ctx.decision).as_bytes());
    out.extend_from_slice(&proposals::line(&proposals::added(&ctx.issue)));
    out.push(b'\n');
    out.extend_from_slice(b"Read:  ");
    out.extend_from_slice(&blt);
    out.extend_from_slice(format!(" show {} (the contract)\n", ctx.issue.id).as_bytes());
    out.extend_from_slice(b"       ");
    out.extend_from_slice(ctx.handoff.as_bytes());
    out.push(b'\n');
    out.extend_from_slice(b"Write: no loop documents\n");
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(&out);
    let _ = text::role_instructions(&mut stdout, &[COMMON, CLOSER], &fields);
    let mut rendered = Vec::new();
    let steps_template = match ctx.steps {
        Steps::Main => CLOSER_MAIN,
        Steps::Branch => CLOSER_BRANCH,
    };
    let _ = text::write_rendered(&mut rendered, steps_template, &fields);
    let _ = stdout.write_all(&filter_steps(&rendered, shown_start));
    let _ = stdout.write_all(b"\n");
    let _ = text::supervised_role_end(&mut stdout, &fields);
    Ok(())
}

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    if let Err(code) = issue::working_dir_and_tools() {
        return Ok(code);
    }
    let mut mode = Mode::Show;
    for arg in args {
        match arg.as_encoded_bytes() {
            b"--finish" => {
                mode = Mode::Finish;
                break;
            }
            b"--finish-conflict" => {
                mode = Mode::FinishConflict;
                break;
            }
            b"--rebase" => {
                mode = Mode::Rebase;
                break;
            }
            b"--approve-conflict" => {
                mode = Mode::ApproveConflict;
                break;
            }
            b"--check-base" => {
                mode = Mode::CheckBase;
                break;
            }
            b"--gates-passed" => {
                mode = Mode::GatesPassed;
                break;
            }
            _ => {}
        }
    }
    match mode {
        Mode::Finish | Mode::FinishConflict => {
            return close_finish(args, self_path);
        }
        Mode::Rebase | Mode::ApproveConflict => return close_rebase_entry(args, self_path),
        Mode::CheckBase | Mode::GatesPassed => return close_gate_entry(args, self_path),
        Mode::Show => {}
    }
    if args.is_empty() {
        return Ok(refuse_lines(b"usage: blt-loop close ID...", &[]));
    }
    for arg in args {
        let bytes = arg.as_encoded_bytes();
        if bytes.starts_with(b"--") {
            return Ok(refuse_lines(b"usage: blt-loop close ID...", &[]));
        }
        if bytes.is_empty() || bytes.starts_with(b"-") {
            return Ok(refuse_lines(
                b"invalid issue ID",
                &[b"Next: blt-loop close ID".to_vec()],
            ));
        }
        if bytes.iter().copied().any(text::c_space) {
            return Ok(refuse_lines(b"invalid issue ID", &[]));
        }
    }
    if args.len() != 1 {
        let mut first: Option<(Issue, Vec<u8>)> = None;
        for arg in args {
            let loaded = if let Some((first_issue, loop_name)) = &first {
                issue::load_at(
                    arg.as_os_str(),
                    first_issue.root.clone(),
                    first_issue.blt_dir.clone(),
                )
                .map(|issue| (issue, loop_name.clone()))
            } else {
                load_close(arg.as_os_str(), self_path)
            };
            let (issue, loop_name) = match loaded {
                Ok(loaded) => loaded,
                Err(code) => return Ok(code),
            };
            if issue.status != "closed" {
                let next = format!(
                    "Next: {}",
                    String::from_utf8_lossy(&status::next_step(&issue, &loop_name))
                )
                .into_bytes();
                return Ok(refuse_lines(
                    &format!(
                        "{} is {}: close takes multiple IDs only for closed issues with an uncommitted summary.md.",
                        issue.id, issue.status
                    )
                    .into_bytes(),
                    &[next],
                ));
            }
            if status::archive_state(&issue) != "uncommitted" {
                let next = format!(
                    "Next: {}",
                    String::from_utf8_lossy(&status::next_step(&issue, &loop_name))
                )
                .into_bytes();
                return Ok(refuse_lines(
                    &format!(
                        "{} is closed and has no uncommitted summary.md: close takes multiple IDs only for uncommitted archives.",
                        issue.id
                    )
                    .into_bytes(),
                    &[next],
                ));
            }
            if first.is_none() {
                first = Some((issue, loop_name));
            }
        }
        let Some((issue, loop_name)) = first else {
            return Ok(refuse_lines(b"usage: blt-loop close ID...", &[]));
        };
        return archive_close_locked(args, &issue, &loop_name);
    }
    let (issue, loop_name) = match load_close(args[0].as_os_str(), self_path) {
        Ok(loaded) => loaded,
        Err(code) => return Ok(code),
    };
    if issue.status == "closed" && status::archive_state(&issue) == "uncommitted" {
        return archive_close_locked(args, &issue, &loop_name);
    }
    match take_close_lock(&issue, &loop_name, "by hand", &issue.id, args) {
        Ok(()) => {}
        Err(code) => return Ok(code),
    }
    let fresh = match reload_close_issue(&issue) {
        Ok(fresh) => fresh,
        Err(code) => {
            let _ = close_lock::release_by_hand(&issue.root, &issue.id);
            return Ok(code);
        }
    };
    let mut ctx = Close::new(fresh, loop_name, self_path);
    match show(&mut ctx) {
        Ok(()) => Ok(0),
        Err(code) => Ok(code),
    }
}

#[cfg(test)]
mod tests {
    use super::preserve_trailing_sep;
    use crate::path_bytes;
    use std::path::Path;

    #[test]
    fn preserve_trailing_sep_keeps_trailing_slash_for_registry_compare() {
        let top = Path::new("C:/Users/runneradmin/case/work");
        let no_slash = preserve_trailing_sep(b"C:/Users/RUNNER~1/case/work", top, true);
        assert_eq!(path_bytes(&no_slash), path_bytes(top));

        let with_slash = preserve_trailing_sep(b"C:/Users/RUNNER~1/case/work/", top, true);
        assert_ne!(path_bytes(&with_slash), path_bytes(top));
        assert_eq!(
            path_bytes(&with_slash).as_ref(),
            b"C:/Users/runneradmin/case/work/"
        );

        let with_backslash = preserve_trailing_sep(b"C:\\Users\\RUNNER~1\\case\\work\\", top, true);
        assert_ne!(path_bytes(&with_backslash), path_bytes(top));
        assert_eq!(
            path_bytes(&with_backslash).as_ref(),
            b"C:/Users/runneradmin/case/work/"
        );

        let drive_root = preserve_trailing_sep(b"C:/", Path::new("C:/"), true);
        assert_eq!(path_bytes(&drive_root).as_ref(), b"C:/");

        let unix_top = Path::new("/tmp/work");
        let unix_slash = preserve_trailing_sep(b"/tmp/work/", unix_top, false);
        assert_ne!(path_bytes(&unix_slash), path_bytes(unix_top));
        assert_eq!(path_bytes(&unix_slash).as_ref(), b"/tmp/work/");
    }
}
