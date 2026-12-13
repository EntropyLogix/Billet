# Audit: B129, round 38 (lead)

## Verdict

changes needed

Stage 11 (`receive N --audit-only`), fix round of round 37 D1-D7. All
local evidence is good: Linux gates, Windows Clippy, Rust 1.89, the four
mutants, and a new recording from `v1.5.0` that gives the same bytes. One
open point: the navigator's macOS run of this fingerprint is red twice
(lead-1). So the macOS parts of D1, D2 and D3 have no proof.

## Code state

`blt-loop audit B129`: `Code:  matches the handoff (HEAD 118b0b45bffdbb859cbc4279db708564af78497d diff 02b0f3eb0e5f untracked 280686b25d25)`.
Read as the diff against `118b0b4` (stage 10 commit), with the files not
committed (`src/loop/receive.rs`, `src/loop/receive/`,
`tests/golden/loop/receive-audit/`). `src/` and `loop/bin/loop` have the
round 37 stage 11 code; round 38 changed only tests and goldens, as the
handoff says.

## Findings

### lead-1 (P1) macOS `cargo test --locked` is red on the handoff fingerprint

- Kind: rare system
- Where: `tests/cli.rs:9859` (`closer_git` helper), in
  `loop_contribute_again_replays_two_receives_past_adds_and_deletes_of_the_renamed_file`
  (run 1) and
  `loop_contribute_again_replays_two_receives_past_changes_to_the_renamed_file`
  (run 2), from `tests/cli.rs:30364-30520`.
- Problem: the navigator's two macOS runs of this fingerprint
  (`tmp/remote/billet-mac-20261212-230118.log`, `-230713.log`; summaries
  `tmp/remote/r38-mac.out`, `r38-mac2.out`) fail in test setup Git on the
  owner repository: run 1 `git push -q origin main`: `fatal: unable to
  read 0e22638610185ff9f39f1455256ccec27cc15c27` and `remote unpack
  failed: eof before pack header was fully read`; run 2 `git commit -qm
  "Update the renamed file"`: `invalid object 100644 766f4d14... for
  'moved.txt'`. So Git objects of the test repositories go missing or are
  cut short. `cargo test` stops there, so the macOS goldens did not run.
  The same tests passed on billet-mac at 12:59 and 16:46 (round 37 log
  `billet-mac-20261212-164602.log`: cli 462 ok).
- What I checked: round 38 did not change the code these tests run.
  `git diff 118b0b4 -- loop/bin/loop` hands only `receive ... --audit-only`
  to Rust; the tests use full `receive` (shell), `contribute` and `sync`
  (stage 10 and 9, committed). The `tests/cli.rs` diff touches only
  13205-13236 (D3), 35568-35725 and 40195-40387 (new tests). The new
  tests use their own `Fork` folders; the Rust temp folders are new unique
  folders (`src/loop/receive/exec.rs:21-73`) and cleanup removes only
  them (`src/loop/receive.rs:340-375`); no `gc`, `prune` or `repack` in
  `src/` or `loop/bin/loop` (grep). On Linux the two tests and all
  `loop_receive_audit_only*` tests passed 3 times together (10 passed
  each run), and the full suite passed 3 times (stable, no `blt` on
  `PATH`, 1.89). I could not reproduce it.
- Reproduce: on billet-mac, `cargo test --locked` on this fingerprint
  (the navigator's remote run).
- Expected: `cargo test --locked` passes on macOS, cli and goldens. If
  the failure stays, the handoff names its cause (for example host disk
  space or a fault of the test setup) with evidence; a fault of the
  tests or product is fixed.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b129`:

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked -q --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked -q`: exit 0 (13 + 39 + 485 cli + 31 loop_golden).
- `cargo +1.89 test --locked -q`: exit 0 (same counts).
- `tests/cli.rs` with no `blt` on `PATH` (handoff command): 485 passed.

Previous decision (round 37):

- D1 (Windows receive-audit goldens): `core.autocrlf false` on
  `work/owner` is in the setup of the six cases (grep of `recipe.json`);
  `candidate-rebase-renumber` fetches `origin main` in setup. Windows:
  navigator's run `tmp/remote/billet-win-20261212-230118.log` exit 0,
  golden harness 20 passed; the six cases have no `unix_only`, so they ran.
  Linux shell and hand-off: pass (my `cargo test`). macOS: not run
  (lead-1). Done on Windows and Linux.
- D2 (case-folding calls Linux only): `receive-audit/linux-case-paths`
  has `linux_only: true` and two calls (`.BLT` alias and paths that
  differ only in case); `contract-checks` has 14 calls and
  `unix-blt-tree` 1, without them (read of `expected.json`). Harness
  skips `linux_only` off Linux (`tests/loop_golden.rs:992`). Windows
  green; macOS goldens not run (lead-1).
- D3 (macOS gone-session test): `tests/cli.rs:13208-13223` waits up to
  5 s for two pids in `pids`, then `kill`, and accepts `gone(&pid)`. The
  handoff reason (perl `setpgrp` in `loop/bin/loop` detach runs after the
  pid is printed) fits the 1.5.0 code. Passes on Linux; macOS not run to
  this test (lead-1).
- D4 (clean agent environment): `tests/cli.rs:40201-40324`. Mutant L9
  (drop `.env_clear()`, `src/loop/receive/audit.rs:782`): the test fails
  at `tests/cli.rs:40304`. Killed.
- D5 (PATH filter): golden `receive-audit/unix-path-filter` and
  `tests/cli.rs:40282-40292`. Mutant L8 (`if dir.is_absolute()` to
  `if true`, `src/loop/receive.rs:519`): cli fails at
  `tests/cli.rs:40288`; goldens fail `receive-audit/unix-path-filter
  [handoff] call 0` (stderr `git rev-parse --show-toplevel failed:
  RELATIVE_PATH_GIT`). Killed by both.
- D6 (cached decision patch rule): golden `receive-audit/cache-patch-rule`.
  Mutant L11 (never refuse a record that is not exact,
  `src/loop/receive/audit.rs:407`): fails `cache-patch-rule [handoff]
  call 1` (case a). Extra mutant (refuse every record that is not exact):
  fails `call 2` (case b). Both cases checked.
- D7 (git and blt time-outs): `tests/cli.rs:40328-40387`. Mutant L12
  (`timed_out` prints `other` for tools other than `gh`,
  `src/loop/receive.rs:325`): fails at `tests/cli.rs:40355`. Killed.
- Recorded cases not edited by hand (G2): in a clone of the worktree
  (temp folder), `BLT_LOOP_GOLDEN=record
  BLT_LOOP_GOLDEN_RECORD_PREFIX=receive-audit/` recorded all
  `receive-audit/` cases from `v1.5.0`; `diff -r` with the worktree: no
  difference.
- Written case: only `receive-audit/no-jq` (round 37 reason, E1, G3);
  changed only by the `core.autocrlf` setup step.

Mutants: L8, L9, L11 (and its reverse), L12 as above, all killed, made in
a clone in a temp folder. No mutants for D1, D2 (golden setup and case
split, no product change) and D3 (test timing, no product change).

First-round cases: not used here, because this is a later round of
stage 11; the round 37 audit did them for the stage 11 code, and round 38
changed no product code.

`Contract notes`: the handoff says `None`; the header lists no
`Contract notes:` IDs.

## Not verified

- The cause of lead-1. Points to: Git objects lost or cut short in two
  different tests of one family, after 2 green macOS runs of the same
  test code. Would confirm: free disk space of billet-mac's temp folder
  during the run; a run of only these two tests on billet-mac; a run with
  `--test-threads=1`.
- D1, D2, D3 on macOS: need a green macOS run of the next fingerprint.
