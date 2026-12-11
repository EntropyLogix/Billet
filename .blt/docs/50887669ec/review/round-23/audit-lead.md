# Audit: B129, round 23 (lead)

## Verdict

changes needed

## Code state

`blt-loop status B129` and `blt-loop fingerprint` in the worktree give
the fingerprint of the handoff, before and after the audit: HEAD
`4159bd2`, diff `55e47529fe02`, untracked `0e2361fb8785`. Audited: the
diff since `4159bd2` (stage 5) and the new files, as a first-round audit
(QA, QB).

## Findings

### lead-1 (P2) A command with `--help` as ID fails with no output

- Kind: normal use
- Where: `src/loop/issue.rs:342` (`load_at`), used by `dev`, `audit`,
  `audit ID --extra`, and by `status`, `design` and `arch`.
- Problem: `blt show --help --json` prints help text and exits 0. The
  Rust code cannot read it as JSON and returns 2 with no message. 1.5.0
  goes on with empty fields and prints its own lines. Those are not
  error lines of `jq`, so E1 does not cover them. `status --help` also
  has another exit code and stdout.
- Reproduce: in a project with a registry, run each form with the 1.5.0
  script and with the Rust binary (same result with the hand-off).
  1.5.0 without its `jq:` lines:
  - `dev --help`: exit 2, `blt-loop:  is : there is no work to do.`,
    `Next: none`;
  - `audit --help`: exit 2,
    `blt-loop:  is : the lead can audit only an issue in review.`,
    `Next: none`;
  - `audit --help --extra`: exit 2, `blt-loop:  is : there is nothing to
    audit (an issue is audited while it is in review).`, `Next: none`;
  - `design --help`, `arch --help`: exit 2,
    `blt-loop:  is : the designer works on open issues.` (`architect`);
  - `status --help`: exit 0, stdout `Issue:  ()` and
    `No review rounds yet.`

  Rust: exit 2, stdout and stderr empty, for all of them. `-h` is the
  same.
- Expected: exit code, stdout and `blt-loop:` / `Next:` lines of 1.5.0;
  only the `jq:` lines are left out (E1).

### lead-2 (P2) `status` loses the error line of a worktree with no Git

- Kind: rare system
- Where: `src/loop/status.rs:930` (`code_state(..., false)`), `:622`.
- Problem: when the handoff records a folder that is not in a Git
  repository, 1.5.0 `status ID` prints
  `blt-loop: not inside a git repository` on stderr. Rust `status`
  prints nothing there. This is a `blt-loop:` line, not a shell error
  line (E1). Stage 2 had the fault; this round adds the argument
  `report_git_error` that keeps it, while `audit` prints the line.
- Reproduce: issue in review, handoff with `Worktree: ../plain` (a
  folder with no Git) and `Fingerprint: HEAD a diff b untracked c`; run
  `status ID`. Exit code and stdout are the same; stderr is not.
- Expected: the same stderr as 1.5.0, as `audit ID` gives now.

### lead-3 (P2) Four behavior points of the stage have no test

- Kind: normal use
- Where: `src/loop/review_role.rs:71` (`last_event`), `:399`
  (`contract_notes_ids`), `:546` (`previous_decision`), `:611` (takeover
  from the contract auditor).
- Problem: these mutants pass all `dev` and `audit` goldens, the hand-off
  route test and all 440 tests of `tests/cli.rs`:
  - `last_event` does not know `reopened:` (a reopened issue would get
    `fixes after round-NN` in place of `new work`);
  - `accepted with notes` lists every finding, not only P3;
  - the previous decision is named when its file does not exist;
  - `dev` takes the claim of the contract auditor with a `go to dev` note
    when the verdict is not `changes needed`.

  The product code is correct in all four (same bytes as 1.5.0 in
  probes); only the tests are missing (round 22 D1: "A mutant for each
  behavior point of the stage is caught by its tests").
- Reproduce: make each mutant in a copy; run
  `cargo test --locked --test loop_golden` and `--test cli`.
- Expected: a recorded golden fails for each of the four mutants.

## Verified claims

- Gates, run here: `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets -- -D warnings`, the Windows
  Clippy command, `sh -n loop/bin/loop`, `git diff --check`: pass.
  `cargo test --locked` and `cargo +1.89 test --locked`: 496 pass each,
  440 of them in `tests/cli.rs`.
- Goldens: recording `dev` and `audit` again from `v1.5.0` in a copy
  changed no `expected.json`. All stage 6 cases are `recorded`; the one
  `written` case of `audit` is from stage 5.
- Scope: only stage 6 code and its helpers changed. The shell keeps the
  archive audit and the later stages.
- Probes: about 200 calls in 44 scenarios, each with the 1.5.0 script,
  the hand-off and the Rust binary; exit code, stdout, stderr, files,
  refs and worktrees compared. Differences: lead-1, lead-2, the
  "Rejected points" of the decision, and shell or tool error lines (E1).
- First-round cases:
  - files missing, unreadable, empty, not made by the tool: checked by a
    probe (handoff as folder, no permission, CRLF, no `Fingerprint:`
    line, dangling links, bad `config.json`, broken issue file);
  - a tool that fails in the middle: checked by a probe (`blt claim`, a
    failing `post-checkout` hook, a parent folder with no write
    permission, a round folder with no write permission);
  - parallel work: checked by a probe (12 parallel `--extra` get 12
    numbers with full reports; 4 parallel `dev` give one start);
  - repository: checked by a probe (submodule, nested checkout, linked
    worktree, registry in a subfolder, detached and unborn HEAD, stale
    worktree entry, tag with the name of the branch, 105 rounds);
  - system: line breaks, quotes, spaces and non-ASCII in paths, `HOME`
    unset, empty or not UTF-8, `BLT_DIR`: checked by a probe. Another OS
    and a file system that ignores letter case: see "Not verified";
  - started again or stopped in the middle: checked by a probe (second
    `dev`, second `audit`, existing reports, left branch or folder).
- Mutants: 61 in Rust, 4 in the hand-off lines of `loop/bin/loop`. The
  goldens catch 51 and the route test all 4; `tests/cli.rs` catches 4
  more (worktree of the last round, `done by hand`, `not asked`, contract
  notes of the lead). Two change nothing that a call can show. Four
  survive: lead-3. Points: claim and takeover, all `dev` gates, place and
  worktree, handoff lines, mode and decision, contract notes, report
  numbers, templates, fingerprint, role texts, dispatch.
- Round 22 D1: done, except lead-1 to lead-3.
- `Contract notes:`: none were printed for this round.

## Not verified

- macOS and Windows runs. By the note of 2026-12-11 05:08:03 the lead
  checks no CI.
- A main checkout directly under `/`: 1.5.0 builds the new worktree path
  with `//`, Rust with `/`. This account cannot write to `/`. A run in a
  container with a repository at `/app` would show it.
- The claim that the first recording was made before the Rust code.
