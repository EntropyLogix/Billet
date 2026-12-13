# Audit: B129, round 42 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129` and `blt-loop status B129` (at the start and at the
end): `Code: matches the handoff (HEAD fd0a9f0 diff d582b391ebaa untracked
7eda44c192ed)`. On top of round 41, the only change is
`tests/cli.rs:30392-30393` (one comment and
`fork_git(&f.owner, &["config", "maintenance.auto", "false"])`); I read it
in `git diff tests/cli.rs`. Stage 12 stays uncommitted.

## Findings

### lead-1 (P2) Golden `receive/ci-gates` depends on the speed of the host

- Kind: normal use (seen on `billet-mac` with no forcing; I reproduced it
  on Linux with a forced slow `date`)
- Where: `tests/golden/loop/receive/ci-gates/recipe.json:3198` (call 11,
  `{"receive":{"ci_wait_seconds":1}}`), with call 12 after it; the stub
  claims each reply once per case (`tests/loop_golden/stub.rs:350`,
  `used-{name}-{index}`; `tests/loop_golden.rs:757-763` writes the stub
  state once per case, not per call).
- Problem: call 11 waits for CI with a deadline of one second
  (1.5.0 `loop/bin/loop:7425`, `RECEIVE_DEADLINE=$(( $(date +%s) + 1 ))`).
  Each later `gh` call goes through `receive_timed_in`, which exits 124
  with no call when the deadline has passed (1.5.0 lines 4521-4523). So
  the number of `gh` replies call 11 takes depends on wall time. The
  output of call 11 is the same in both cases ("did not finish in time"),
  but the replies it did not take stay unclaimed, and call 12 takes them
  in place of its own (first unclaimed match). Call 12 then reads an
  "open" pull request after the merge and stops with "receive cannot
  confirm the merge". This is the `billet-mac` failure of the navigator
  note `2026-12-13 09:36:30` (run 3, `[shell] call 12`, log
  `tmp/remote/billet-mac-20261213-101348.log:595-599`). It is not the case
  folding of round 37 and not the Git repack race of D1. The case is new
  in stage 12, so Done when 4 (all goldens pass after each stage) and
  Done when 5 (goldens pass on macOS) do not hold for it.
- Reproduce: in a clone of the repository in a temp folder with the
  handoff state, keep only the golden case `receive/ci-gates` (and
  `usage/no-args`, which the test includes), and put first on `PATH` a
  `date` that runs `sleep 0.6` and then the real `date`. Then
  `cargo test --locked --quiet --test loop_golden loop_goldens` fails:
  `receive/ci-gates [shell] call 12 normalize[1]: rule commit anchor not
  found`, stderr `blt-loop: receive cannot confirm the merge; the pull
  request may already be merged.` (the same bytes as on `billet-mac`).
  With no slow `date`: 6 of 7 runs pass (the first run failed in 9.9 s; I
  did not keep its output, see "Not verified"). With a slow `jq`
  (0.15 s): 3 of 3 pass.
- Expected: every golden case gives the same result on a fast and a slow
  host. A call whose 1.5.0 result depends on a short wall-clock limit
  shares no stub replies with a later call (for example, it is the last
  call of its case, or in a case of its own), recorded again from
  `v1.5.0`; and the `ci-gates` case passes with the slow `date` above.

## Verified claims

- Round 41 D1, cause: `tmp/remote/billet-mac-20261213-092211.log` (I
  read it): Git 2.54.0 (Apple Git-157); in pure Git repos with no `blt` or
  `blt-loop`, 260 `add`/`commit` steps start 260 detached
  `git maintenance run --auto`; one default repo fails `git fsck` (exit 2,
  `missing commit 6215c6b...`, 104 failed geometric repacks); both repos
  with `maintenance.auto=false` start no maintenance and `fsck` exits 0.
  The cause is outside blt-loop, so the round 41 rule (make the test not
  depend on it, with no change to what it checks) applies.
- Round 41 D1, the change keeps the test: `git diff tests/cli.rs` adds
  only the comment and the config call in
  `contribute_replays_two_receives_in_order`; no assertion or step
  changed. The comment names an outside constraint (Git), which AGENTS.md
  allows.
- Round 41 D1, Mac runs: `tmp/remote/r42-mac1.out`, `r42-mac2.out`,
  `r42-mac3.out`: CLI 467 passed in all 3 (so both `renamed_file` tests
  passed 3 times); goldens 28 passed in runs 1 and 2, run 3 failed
  `receive/ci-gates` (lead-1). `billet-mac-20261213-102955.log`: `20 ok`
  for 20 runs of the two tests alone. `r42-win.out`: green (CLI 75,
  goldens 20). So the `renamed_file` part of D1 is done; the red golden in
  run 3 is lead-1.
- Gates, run by me in the worktree: `cargo fmt --check` exit 0;
  `cargo clippy --locked --all-targets -- -D warnings` exit 0;
  `cargo test --locked`: 13, 45, 488, 31 passed; `cargo +1.89 test
  --locked`: 13, 45, 488, 31 passed; Windows Clippy
  (`--target x86_64-pc-windows-msvc`) exit 0; `cargo test --locked --test
  cli` with `PATH` of only the toolchain, `/usr/bin`, `/bin` (no `blt`,
  no `blt-loop`): 488 passed.
- Contract notes: the header has no `Contract notes:` IDs; the handoff
  says no contract change, which matches the diff.
- Mutants: none in this round. The only change is a Git setting in a test
  fixture, not a contract point about behavior; the stage 12 behavior
  points had their mutants in rounds 40-41 and did not change since
  (the diff hash outside `tests/cli.rs:30392-30393` is the same as in
  round 41, per report 2 and the two handoff fingerprints).
- Past the handoff: I searched all recipes for a short `ci_wait_seconds`
  on a call that is not the last of its case; only `receive/ci-gates`
  call 11 has one.

## Not verified

- Whether the `[rust]` and hand-off runs of `receive/ci-gates` can fail
  the same way on a very slow host: the slow `date` does not slow the
  Rust code. The fix of lead-1 removes the shared replies, which covers
  both.
- The first run of my probe with no slow `date` failed (`0 passed; 1
  failed`, 9.9 s) right after the first build of the clone; I filtered its
  output and lost the reason. The next 6 runs passed. Running the probe
  again and keeping the full output would show if this is lead-1 too.
- The macOS Git race itself: I can not run `billet-mac`; I used its logs.
- The probe clone, its build folder and the stub `date`/`jq` were in
  `/tmp/tmp.zp0dQ2nqdI/probe` and are deleted at the end.
