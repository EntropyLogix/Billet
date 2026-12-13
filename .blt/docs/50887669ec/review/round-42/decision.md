# Decision: B129, round 42

## Verdict

changes needed

## Changes

Round 41 D1 (macOS `renamed_file` tests) is done: the cause is Git 2.54
background maintenance, shown with pure Git on `billet-mac`; the tests
passed in 3 full runs and 20 runs alone there, and Windows and Linux stay
green (`audit-lead.md`, "Verified claims"). Stage 12 is still not accepted:
one of the three Mac runs had a red golden, and that is a fault of a
stage 12 case (lead-1). This is a fix round: no new stage (stage rule of
the note `2026-12-09 19:24:38`). Stage 12 stays uncommitted. No push, no CI
run and no install from the branch.

### D1 (P2) Make golden `receive/ci-gates` independent of host speed

- Change: call 11 of `receive/ci-gates` (`ci_wait_seconds` 1) takes a
  number of `gh` replies that depends on wall time, and the replies it
  leaves are taken by call 12 (lead-1). Make the case so that no call
  whose 1.5.0 result depends on a short wall-clock limit shares stub
  replies with a later call (for example: that call is the last of its
  case, or in a case of its own). Record the changed cases again from
  `v1.5.0` (G2; no hand edit of `expected`). Keep every result the case
  covers now. No change to product code, and no new behavior.
- Where: `tests/golden/loop/receive/ci-gates/` (recipe and expected), a new
  case folder if you split it.
- Done when:
  - The handoff names the case change and the record command.
  - The `ci-gates` case passes on Linux with a slow `date` first on
    `PATH` (a `date` that runs `sleep 0.6`, then the real `date`), with
    only that case (and `usage/no-args`) in the golden folder of a temp
    copy; the handoff gives the command and result. It fails before the
    change (as in lead-1).
  - All goldens, `tests/cli.rs` with no `blt` on `PATH`, the README gates,
    `cargo +1.89 test --locked` and Windows Clippy pass.
  - The navigator's full `cargo test --locked` runs on `billet-mac` on the
    handoff fingerprint pass three times, and Windows stays green.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2: no findings | Its checks of D1, the gates and the mutant point are right (I got the same). Its view that the red `receive/ci-gates` golden of Mac run 3 is the 1.5.0 shell on macOS, as in round 37, is not taken: I reproduced it on Linux with a slow `date`; it is a stage 12 case fault (lead-1, now D1). |

## Decided by the person

None in this round. No contract point changed, and no point of contract or
scope is open: D1 follows Done when 4 and 5, G2 and the stage rule (Q3,
note `2026-12-09 19:24:38`). Stage 12 is accepted and then committed only
after D1 is done.

## Sources

- `blt show B129` (Done when 4, 5, 10, Q3, QB; notes `2026-12-09
  19:24:38`, `2026-12-13 08:20:59`, `08:41:17`, `09:36:30`);
  `architecture.md` G2, G4, stage 12.
- `review/round-41/decision.md`; `review/round-42/handoff.md`; reports
  `review/round-42/audit-2.md` and `review/round-42/audit-lead.md`.
- `tmp/remote/billet-mac-20261213-092211.log`, `-093917.log`, `-101348.log`,
  `-102955.log`; `tmp/remote/r42-mac1.out`, `r42-mac2.out`, `r42-mac3.out`,
  `r42-win.out`.
- My runs: README gates, `cargo +1.89 test --locked`, Windows Clippy,
  `tests/cli.rs` with no `blt` on `PATH`; the `ci-gates` probe in a temp
  clone (normal, slow `jq`, slow `date`); `v1.5.0` `loop/bin/loop` lines
  4512-4556, 6934-6995, 7120-7160, 7415-7448.
