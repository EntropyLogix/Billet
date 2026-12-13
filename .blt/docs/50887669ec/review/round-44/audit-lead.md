# Audit: B129, round 44 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (`blt-loop audit B129`: "Code: matches the handoff
(HEAD b7bb02dd7f04 diff b7aae54e8e89 untracked 26f9ff9fd6e6)").
`git status --short` in `/config/workspace/Billet-b129` at the end of
the audit shows the same modified and untracked files. I changed no file
there. Probes and mutants ran in `/config/workspace/Billet/tmp/r44-lead/`
(a clone at `b7bb02d` with the worktree files copied in), now removed.

## Findings

### lead-1 (P1) macOS goldens fail: three `-e1` cases hold GNU text

- Kind: rare system
- Where: `tests/golden/loop/session/one-e1`,
  `tests/golden/loop/session/start-status-e1`,
  `tests/golden/loop/work/refusals-e1` (recorded, run only against the
  shell).
- Problem: their expected stderr is the Linux `dash` and GNU `mkdir` text
  ("mkdir: cannot create directory '...': File exists", "<base>/bin/blt-loop:
  7470: cannot create ...: Is a directory"). On macOS the 1.5.0 script
  prints the BSD and `bash` text ("mkdir: ...: File exists",
  "line 7464: ...: Is a directory"), so `cargo test --locked` is red on
  macOS. Other recorded cases with Linux-only text use `linux_only` or
  `skip_shell_macos` in the recipe (`tests/loop_golden.rs:996-1004`).
- Reproduce: `cargo test --locked --test loop_golden` on `billet-mac`:
  red 3 of 3 (`tmp/remote/billet-mac-20261213-161758.log` lines 594-690,
  `-163512.log`, `-165217.log`; note 2026-12-13 16:09:25).
- Expected: the goldens pass on macOS; the three shell cases do not
  depend on GNU or `dash` error text there (G5: names or recipe say the
  case is Linux only), and their `-e1-rust` cases still run on macOS.

### lead-2 (P1) Windows goldens fail: loop file path and the old-name `Next:` line

- Kind: rare system
- Where: recipes of `session/one`, `session/one-e1-rust`, `work/profile`,
  `work/refusals`, `work/run`; `session/start-status` call 32
  (`session start B1 designer`).
- Problem: (a) these recipes set no `APPDATA`, so on Windows the Rust
  binary reads `<home>/AppData/Roaming/blt/loop.json` (E5,
  `src/loop/config.rs:171-187`), not the case file
  `<case>/xdg/config/blt/loop.json`. All earlier recipes that use a loop
  file set `"APPDATA": "${CASE}/xdg/config"` (for example
  `config/forms`, `navigate/done`). (b) Call 32 has no `entry`, so on
  Windows its `Next:` line names `<home>/loop/bin/blt-loop.exe` and the
  expected `<home>/loop/bin/loop` fails; `renamed/actions` sets `entry`
  for this reason. This is a fault of the recipes, not of the product.
- Reproduce: `cargo test --locked --test loop_golden` on `billet-win`
  (`tmp/remote/billet-win-20261213-161758.log` lines 190-297).
- Expected: all goldens pass on Windows, with the same expected files.

### lead-3 (P2) Required failure and refusal cases have no test

- Kind: normal use
- Where: `tests/golden/loop/session/**`, `tests/golden/loop/work/**`,
  `tests/cli.rs`; round 43 D1 "Done when" items 1 and 3.
- Problem: (a) the handoff says "An empty run file, a foreign run file,
  and a Git failure after a successful start were not checked as separate
  cases"; D1 asks for them (same as 2-1). (b) three refusal kinds of
  `session start` have no golden and no CLI test, and the handoff gives no
  reason for them: `dev` on an issue that is not open or claimed ("B1 is
  review: the developer works on an open or claimed issue."), `audit` on
  an issue claimed by the developer ("complete the developer handoff
  before audit."), and `audit` on a closed issue ("an issue is audited
  while it is in review."). `grep` of these texts in
  `tests/golden/loop/{session,work}/*/expected.json` and `tests/cli.rs`
  finds none (the `audit` and `archive` goldens have other forms).
- Reproduce: the grep above. A probe (shell 1.5.0 against Rust, same
  registry) shows today's Rust bytes are the same for these three
  refusals; only the test is missing.
- Expected: recorded cases from `v1.5.0` for the empty run file, the run
  file not made by the tool, a `git` failure after a successful start,
  and the three refusals; or, for one that cannot be recorded, a written
  case or a reason in the handoff.

### lead-4 (P3) A run file with no `base` line gives other `Run:` bytes

- Kind: forced failure
- Where: `src/loop/session_state.rs` `run_rounds` (`base` missing is 0);
  `work` header. 1.5.0: `run_rounds` (line 7557) gives an empty value.
- Problem: with a run file not made by the tool
  (`garbage\nstate=running\n`) and a roles file, `work B1` prints
  `Run:   attached to the run started ; contract audits: 0 of 3, review
  rounds: 0 of ` where 1.5.0 prints `review rounds:  of `. stdout differs;
  no E1-E8 item allows it.
- Reproduce: new registry with B1 approved, `blt-loop work B1`, write
  `garbage\nstate=running\n` to the run file in
  `$XDG_STATE_HOME/blt-loop/*/*/run`, run `blt-loop work B1` with the
  1.5.0 script and with the Rust binary; compare line 4 of stdout.
- Expected: the 1.5.0 stdout and exit code (E1 may leave out the shell's
  error line); covered by the "not made by the tool" case of lead-3.

## Verified claims

- Gates in the worktree (my runs): `cargo fmt --check` 0;
  `cargo clippy --locked --all-targets -- -D warnings` 0; Windows Clippy
  (`--target x86_64-pc-windows-msvc`) 0; `cargo test --locked` 577
  passed, 0 failed; `cargo +1.89 test --locked` 577 passed, 0 failed.
- Not re-run: `tests/cli.rs` with no `blt` on `PATH` (handoff: 488
  passed); the 20 alone runs of the gone-role test.
- Hand-off: `loop/bin/loop` now runs `work` and `session` in Rust; only
  `audit | close | archive | receive` stay in the shell (diff of
  `loop/bin/loop`).
- P5 / Done when 3, first item: `session start` refuses through
  `SessionState::start_block` (`src/loop/session.rs:855`), and `status`
  uses `session_open_role_allowed`, which calls the same function
  (`src/loop/session_state.rs:494-503`). The table golden
  `session/start-status` pairs `status` and `session start` per shape
  (33 calls); `start-status-e1` and `-e1-rust` hold B8, B11, B13, B16-B19.
- QC: B16 (`start-status-e1-rust` calls 6-7) shows only the lead in
  `Next:` and lets the failed extra auditor reach launch.
- No new tools: the new modules run only `git`, the agent programs and
  the binary itself (`Command::new` in `session.rs`, `session/process.rs`;
  `root_hash` uses `git hash-object`); no `sh`, `jq`, `awk`, `sed`,
  `setsid`, `perl`, `date`, `cksum`.
- No verbatim paths: every `current_dir` uses `paths::plain`; the temp
  dir uses `paths::canonical` then `plain` (`session/process.rs:62-71`).
- Probes, shell 1.5.0 against Rust on the same new registry: empty run
  file (`status`, `work`, `session stop`): same bytes; three untested
  `session start` refusals: same bytes; foreign run file: lead-4.
- Mutants (fresh build in the temp clone; each built, so no compile
  failure):
  - M1 `start_block` ignores a failed last session for a report: caught
    by `session/start-status-e1-rust` and
    `loop_session_starts_a_failed_role_again`.
  - M2 a question stays pending after an answer: caught by
    `session/worker` and `loop_sessions_run_the_agents`.
  - M3 `work` limit stop with `>` for `>=`: caught by
    `loop_work_starts_a_new_run_at_its_limit` (no golden catches it).
  - M4 `session stop` signals no process group (Unix): caught by
    `loop_sessions_run_the_agents` (the "still runs" check); no golden.
  - M5 `status` ignores the start check: caught by `session/start-status`.
  - M6 dev run limit with `>` for `>=`: caught by `session/start-status`.
  - M7 default round limit 2 for 3: caught by `work/run`.
  - No mutant: Windows Job Object stop (cannot run here), `_commit`
    (the handoff lists a mutant caught by the closer CLI test; not
    re-run).
- First-round cases (QA):
  - files missing, empty, not made by the tool: checked by probes (run
    file empty: same; not made by the tool: lead-4); missing run: golden
    `session/start-status`.
  - a tool failing in the middle: not covered by a probe of mine; the
    missing `git`-after-start case is lead-3.
  - parallel work: not used here, because stage 13 state is per issue
    and per root hash; two runs of one issue are covered by the
    "already running" refusal golden.
  - the repository (submodules, renames, long histories): not used here,
    because these commands only read the registry and the state folder.
  - another OS: the navigator's remote runs (lead-1, lead-2); a file
    system that ignores case: not used here (no new path matching).
  - a run started again or stopped: checked by M4 and the gone-role
    test; `work` after a stopped run: golden `work/run`.

## Not verified

- Windows end-to-end stop of a session tree (Job Object): no Windows run
  of a live session; the handoff says the same. A Windows CLI test or a
  run on `billet-win` would confirm it.
- macOS behavior of the Rust session code past the goldens: the cli
  suite passed on `billet-mac` in the navigator's runs (note 16:09:25),
  which I did not repeat.
