# Audit: B129, round 37 (lead)

## Verdict

changes needed

Stage 11 (`receive N --audit-only`) works on Linux and all local gates
pass, but the goldens are red on Windows and on macOS (shell), the macOS
CI failure of the stage 10 commit is not fixed, and four of my mutants on
behavior points live.

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD 118b0b4 diff
26dd09b779ce untracked 11095acd9912)`. I read the diff against `118b0b4`
(the stage 10 commit, QB) with the untracked files. First-round audit for
the stage 11 code (QA).

## Findings

### lead-1 (P1) Windows goldens are red in six receive-audit cases

- Kind: rare system
- Where: `tests/golden/loop/receive-audit/{accepted-and-cache,changes-and-auditor-errors,dirty-main-other-issue,no-jq,workflow,candidate-rebase-renumber}`;
  log `tmp/remote/billet-win-20261212-164602.log` (navigator run on the
  handoff fingerprint).
- Problem: (a) In five cases the `[rust]` file delta of the temporary
  worktree has CRLF where `expected` has LF (the `This project tracks
  work with blt ...\r\n` line, `a\r\n`, `b\r\n`, `feat\r\n`, `on: push\r\n`). I diffed the
  `actual` and `expected` blocks of the log: CRLF is the only difference.
  receive drops all `GIT_*` variables (as 1.5.0, `src/loop/receive/exec.rs:249-264`),
  also the harness's `GIT_CONFIG_NOSYSTEM`, so Git for Windows reads its
  system `core.autocrlf=true` in the checkout. The product keeps 1.5.0
  behavior; the case setup does not fix the line-ending config of the
  repositories, so the delta depends on the host. (b)
  `candidate-rebase-renumber [rust] call 0`: stdout and stderr are as
  expected, but `normalize[1]: file "work/owner/.git/refs/remotes/origin/main"
  is not in the delta`.
- Reproduce: `cargo test --locked --test loop_golden` on Windows (the log
  above, `loop_goldens ... FAILED`, exit 101).
- Expected: all receive-audit goldens pass on Windows (Done when 5, 6),
  with no change of 1.5.0 behavior; the case fixes what the delta depends
  on (line-ending config, ref storage) or leaves Git-internal files out of
  the delta.

### lead-2 (P1) Calls with paths that differ only in case fail on case-insensitive file systems

- Kind: rare system
- Where: `tests/golden/loop/receive-audit/contract-checks/recipe.json`
  call 12 (`.blt` and `.BLT`), `tests/golden/loop/receive-audit/unix-blt-tree/recipe.json`
  call 1 (paths under `.blt` that differ only in case).
- Problem: on macOS the `[shell]` replay of both calls gives another
  refusal than the Linux recording (`blt check fails on the final
  candidate: ... invalid issue key "3ppppp"` and `blt show 1aaaaa failed in
  the checkout: ... missing ## History section`), and on Windows the
  `[rust]` run of `contract-checks` call 12 gives the same `blt check`
  refusal. The checkout of these trees merges the two spellings into one
  folder. Then the normalizer fails (`rule commit has before but no
  after`).
- Reproduce: `tmp/remote/billet-mac-20261212-164602.log` (`[shell] call
  12`, `[shell] call 1`), `tmp/remote/billet-win-20261212-164602.log`
  (`[rust] call 12`).
- Expected: these calls run only where the file system keeps case
  (Linux), and the case name says so (G5 style); the other calls of
  `contract-checks` still run on all systems. No product change.

### lead-3 (P1) macOS CI failure of the stage 10 commit is not fixed

- Kind: rare system
- Where: `tests/cli.rs:13197-13216`
  (`loop_session_does_not_start_a_gone_role_again`), unchanged in this
  round (`git diff 118b0b4 -- tests/cli.rs` adds only lines after 35559).
- Problem: the test sends `kill -KILL -- -PGID` and asserts its success.
  When the process group has already ended, `kill` fails. The navigator
  note of 2026-12-12 15:41:45 makes this a change for this round; the
  handoff does not name it.
- Reproduce: `gh run view 48983916263 --log-failed`: `kill: -63984: No
  such process`, then `test loop_session_does_not_start_a_gone_role_again
  ... FAILED` (macos-latest).
- Expected: the test does not depend on the time at which the group ends
  and still shows the `ended, the process is gone without an exit code`
  result; it passes on macOS CI.

### lead-4 (P2) No test catches a lost clean environment of the audit agents

- Kind: normal use
- Where: `src/loop/receive/audit.rs:781-789` (`.env_clear()` and
  `AGENT_ENV_NAMES`).
- Problem: 1.5.0 runs each agent with `env -i` and only the names of
  `RECEIVE_AGENT_ENV_NAMES` (line 6173). Mutant L9 (drop `.env_clear()`,
  so the agent gets every variable of the caller, for example `GH_TOKEN`)
  lives: `loop_goldens` exit 0, `cargo test --test cli -- loop_receive`
  exit 0 (53 passed), `cargo test --bin blt-loop -- receive` exit 0.
- Reproduce: in a copy, remove `.env_clear()` in `run_agent`; run the
  three commands above.
- Expected: a test fails when an agent sees a variable that is not in the
  1.5.0 list (and when `PATH` is not the filtered one).

### lead-5 (P2) No test catches a lost PATH filter

- Kind: normal use
- Where: `src/loop/receive.rs:515-525` (`filter_path`).
- Problem: 1.5.0 keeps only absolute `PATH` entries (lines 7253-7262), so
  no tool runs from a relative folder such as the pull request checkout.
  Mutant L8 (`if dir.is_absolute()` to `if true`) lives: `loop_goldens`
  exit 0, `cli -- loop_receive` exit 0, `--bin blt-loop -- receive` exit 0.
- Reproduce: as lead-4, with mutant L8.
- Expected: a test fails when a relative `PATH` entry with a `git`, `gh`,
  `blt` or agent in it is used.

### lead-6 (P2) No test catches a cached decision reused for another patch

- Kind: normal use
- Where: `src/loop/receive/audit.rs:405-410` (`audit_recall`, the `patch`
  rule; 1.5.0 lines 6401-6408).
- Problem: mutant L11 (when base or candidate differ, accept the record
  without the `patch` check) lives: `loop_goldens` exit 0,
  `cli -- loop_receive` exit 0, `--bin blt-loop -- receive` exit 0. So no
  case has a stored record with the same origin and contract but another
  base, candidate and patch. A wrong rule gives an `accepted` verdict
  that no auditor gave for this candidate.
- Reproduce: as lead-4, with mutant L11.
- Expected: a test (golden recorded from `v1.5.0` where possible) shows
  that such a record is not used and receive audits again, and that a
  record with another base but the same patch is used.

### lead-7 (P2) No test shows a git or blt time-out

- Kind: forced failure
- Where: `src/loop/receive.rs:323-326` (`timed_out`), its `git` and `blt`
  callers (for example `src/loop/receive/contract.rs:209`).
- Problem: round 36 D1 asks for tests of `git`, `gh`, `blt` or an agent
  that "fails or times out in the middle". Goldens have `gh did not answer
  in time` and `the audit session of lead did not answer in time`, but no
  `git` or `blt` time-out. Mutant L12 (`timed_out` prints another tool
  name for anything but `gh`) lives: `loop_goldens` exit 0,
  `cli -- loop_receive` exit 0.
- Reproduce: in a copy, change the message of `timed_out` for tools other
  than `gh`; run the two commands.
- Expected: one case each where `git` and `blt` time out in the middle,
  with the 1.5.0 output and cleanup.

## Verified claims

- Gates, run by me on the handoff state: `cargo fmt --check` exit 0;
  `cargo clippy --locked -q --all-targets -- -D warnings` exit 0;
  `cargo test --locked -q` exit 0 (483 cli, 39 blt-loop, 13 lib, 31
  loop_golden); `cargo +1.89 test --locked -q` exit 0; Windows Clippy
  (`--target x86_64-pc-windows-msvc`) exit 0; `tests/cli.rs` with no
  `blt` on `PATH`: 483 passed, exit 0. Linux goldens pass in shell and
  hand-off mode.
- Hand-off: `loop/bin/loop` hands off a `receive` call only when an
  argument is `--audit-only`; the usage golden covers `--audit-only`
  alone, `0`, `000`, `abc`, 11 digits, `2147483648`, an extra argument,
  both flags in both orders, and the flag first; all match 1.5.0
  (`role_receive`, lines 7226-7242).
- Agent runner: argument lists of `claude`, `codex`, `agy`, the env name
  list, the 300 s and 120 s limits, the verdict rule (one `Verdict:` line,
  last non-empty line) match 1.5.0 lines 6163-6250 and 6678-6685 (read).
  `audit_recall` and `audit_store` match lines 6395-6424 (read).
- Developer mutants, run again by me in a copy: M2 (`parse_number` takes
  `0`) fails `src/loop/receive.rs:780`; M12 fails `workflow [handoff]
  call 0`; M13 fails `accepted-and-cache [handoff] call 1`; M14 fails
  `changes-and-auditor-errors [handoff] call 5`. The others I did not
  repeat.
- My mutants (scratch copy; goldens in hand-off mode only):
  - L1 lock held taken as "cannot make the lock": caught,
    `preflight-state [handoff] call 9`.
  - L2 draft accepted: caught, `merge-and-live-refusals call 11`.
  - L3 auto-merge accepted: caught, `merge-and-live-refusals call 11`.
  - L4 `ci.yml` state not checked: caught, `merge-and-live-refusals call 11`.
  - L5 "ci.yml workflow changed during the run" never given: lives, but
    the check is not reached in `--audit-only` (1.5.0 calls
    `receive_workflow_id` once in this mode, line 7358; lines 6969, 7421,
    7441 are take and CI wait). Not a finding for stage 11.
  - L6 temporary worktree not removed: caught,
    `accepted-and-cache call 1`, `candidate-rebase-renumber call 0`.
  - L7 no pruning of old reports: caught, `accepted-and-cache call 1`.
  - L8, L9, L11, L12: live (lead-5, lead-4, lead-6, lead-7).
  - L10 cache ignores the contract hash: caught, `tests/cli.rs:35763`.
- Points with no mutant: text of usage and refusal lines (covered by
  goldens byte for byte); Windows-only code (`taskkill`, verbatim paths):
  no Windows machine here; the Windows log diffs of lead-1 show no `\\?\`
  path.
- Probes (first-round list):
  - files missing or not made by the tool: `HOME` and `XDG_STATE_HOME`
    unset (probe case recorded from `v1.5.0` and replayed on Rust in a
    copy): both give `blt-loop: HOME is not set.` exit 2; with only
    `XDG_STATE_HOME` unset both use `HOME/.local/state` and accept.
    Checked by a probe. Unreadable or empty files: covered by goldens
    (`preflight-state` call 12 bad loop file, `accepted-and-cache` call 2
    unusable stored decision).
  - a tool failing in the middle: goldens cover failed `git rev-parse`,
    `git ls-remote`, `gh pr checkout`, `blt show`, `blt update`,
    `blt check`, agent failure and time-out; `git` and `blt` time-outs
    missing (lead-7).
  - parallel work: lock held (`preflight-state` call 9), live fork-tool
    lock and session (`tests/cli.rs` and `preflight-state` call 8).
    Checked by tests I ran.
  - the repository: linked worktree refusal (`preflight-repo`), case
    aliases and symlinks under `.blt` (`unix-blt-tree`), renumbering
    (`candidate-rebase-renumber`). Submodules: Git options
    `submodule.recurse=false` checked by the unit test.
  - the system: Windows and macOS through the navigator's remote runs
    (lead-1, lead-2); case-insensitive file systems (lead-2).
  - a run stopped in the middle: signal test
    `loop_receive_audit_only_signal_cleans_up_worktree_and_lock` passes
    here.
- Contract notes: the handoff lists none, and `blt-loop audit` names no
  `Contract notes:` IDs.
- Code rules: no comments in `src/loop/receive*.rs` or in the new test
  code; `Cargo.toml` and `Cargo.lock` unchanged.

## Not verified

- Root cause of the missing `refs/remotes/origin/main` delta in
  `candidate-rebase-renumber` on Windows (lead-1 b): a Windows run with
  the case kept would show whether the ref went to `packed-refs` or was
  not updated.
- Windows-only behavior of time-outs (`taskkill /F /T`) and of paths given
  to Git and agents: needs green Windows goldens first (lead-1).
- The other eleven developer mutants (M1, M3-M11, M15): not repeated;
  the four I repeated behaved as the handoff says.
