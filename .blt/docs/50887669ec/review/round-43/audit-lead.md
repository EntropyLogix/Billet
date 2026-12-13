# Audit: B129, round 43 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD fd0a9f0476ec2781a778c64b6adb77674b9d8c77 diff d582b391ebaa untracked 71c1030855af)`.
I changed nothing in the worktree: `git status --short` in
`Billet-b129` has the same 14 entries at the start and at the end.

## Findings

None.

## Verified claims

Round 42 decision, D1 (P2) "Make golden `receive/ci-gates` independent of
host speed": done.

- Case change (read): `receive/ci-gates/recipe.json` has 12 calls, none
  with `ci_wait_seconds`; call 11 writes `{}` and does the merge
  (`expected.json` entry 11: status 0, `Main: fast-forwarded to
  <commit:pr_head>`, `Verdict: merged`). The timeout is now the only call
  of `receive/ci-gates-timeout` (one call, `{"receive":{"ci_wait_seconds":1}}`,
  19 `gh` replies). So no call with a short wall-clock limit shares stub
  replies with a later call. `grep ci_wait_seconds` over all
  `tests/golden/loop/*/*/recipe.json`: the other hits are only
  `config`, `invoke` and `navigate` cases that check the loop file, not
  a CI wait.
- Why the left replies do no harm (read): the stub
  (`tests/loop_golden/stub.rs`, `main`) takes the first unused matching
  reply and does not check unused replies at the end. In `v1.5.0`
  (`loop/bin/loop` 4517-4565, 6934-6995, 7425) every timed tool call
  exits 124 when the deadline is past, and `receive_timed_out` gives the
  same "ci ... did not finish in time" text while `RECEIVE_DEADLINE` is
  set; the Rust code does the same (`src/loop/receive.rs:341-353`,
  `src/loop/receive/take.rs:654`). So 1 or 2 loop turns give the same
  bytes.
- Recorded, no hand edit (probe): in a clone of the repository at
  `fd0a9f0` plus the worktree changes, under `tmp/b129-r43-lead/probe`,
  `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=receive/ci-gates
  cargo test --locked --quiet --test loop_golden loop_goldens`: exit 0;
  `cmp` of both `recipe.json` and both `expected.json` with the worktree:
  the same bytes.
- Slow host (probe): same clone, golden folder with only `usage/no-args`,
  `receive/ci-gates`, `receive/ci-gates-timeout`. `cargo test --locked
  --quiet --test loop_golden loop_goldens`: normal exit 0; with a `date`
  first on `PATH` that runs `sleep 0.6` then `/usr/bin/date`: exit 0;
  with `sleep 1.2`: exit 0 (the shim logged 60 calls, so the 1.5.0 side
  used it). The "before" failure of the old recipe is lead-1 of round 42
  (reproduced then); the old files are not in Git, so I did not run it
  again.
- Gates (my runs in `Billet-b129`): `cargo fmt --check` 0,
  `git diff --check` 0, `cargo clippy --locked --all-targets --quiet --
  -D warnings` 0, `cargo test --locked --quiet` 0 (13 lib, 45 loop unit,
  488 cli, 31 golden), `cargo +1.89 test --locked --quiet` 0 (same
  counts), `cargo clippy --locked --all-targets --target
  x86_64-pc-windows-msvc --quiet -- -D warnings` 0, `cargo test --locked
  --quiet --test cli` with `PATH=<stable toolchain>/bin:/usr/bin:/bin`
  (no `blt`, no `blt-loop`): 488 passed.
- Windows (log): `tmp/remote/billet-win-20261213-113903.log`: all green
  (cli 75, golden harness 20).
- macOS (logs, note `2026-12-13 11:04:35`):
  `tmp/remote/billet-mac-20261213-113904.log` all green (cli 467, golden
  harness 28). `-115541.log` and `-120001.log`: one cli test red,
  `loop_closer_conflict_handles_two_stops_in_one_rebase`
  (`tests/cli.rs:16906`), a plain `git rebase --continue` in the test
  gives "you have staged changes"; goldens did not run. Not a fault of
  B129: the test body and the `new_with_committed_code` fixture are the
  same bytes as on the merge base (`diff` of the two function texts:
  none), and the same test failed the same way on `main` `49c5ce0` on
  the Mac (`tmp/remote/r41-mac-main2.out`, `tests/cli.rs:16871`; note on
  B160 `2026-12-13 08:02:28`). This is the macOS flake of proposed B160.
  So the D1 point "three full Mac runs pass" is met for all that B129
  changed, but not word for word (see "Not verified").

Mutants (in the probe clone, only the three cases above):

- `src/loop/receive.rs:556` CI deadline `ci_wait_secs * 3` (the wait
  limit is not used as set): caught, `receive/ci-gates-timeout [handoff]
  call 0: unexpected tool call`.
- `src/loop/receive/take.rs:654` deadline check in `wait_ci` removed:
  not caught, but this mutant gives the same bytes: the next `gh` call
  meets the passed deadline (`src/loop/receive/exec.rs:199-223`), exits
  124 and `timed_out` prints the same CI text, as 1.5.0 does through
  `receive_timed_in`. Not a finding.
- No other mutants: the round changes no product code; the only changed
  point is the case split above.

Contract notes: the round 42 decision named no `Contract notes:` IDs; the
handoff says "No contract change". Nothing missing.

## Not verified

- The goldens ran on the Mac only once on this fingerprint (run 1), as
  `cargo test` stops after the red cli test in runs 2 and 3. A full
  `cargo test --locked --test loop_golden` run two more times on
  `billet-mac` on this fingerprint would confirm them; the Linux probe
  with a slow `date` and the Windows run show the fix. Later done by the
  navigator (note `2026-12-13 11:42:05`): `tmp/remote/billet-mac-20261213-121729.log`
  and `-122938.log`, 28 passed each; I read both.
- The cause of the macOS `loop_closer_conflict_handles_two_stops_in_one_rebase`
  failures (B160 scope).
