# Decision: B129, round 41

## Verdict

changes needed

## Changes

Stage 12 (`receive N`, `--no-audit`) has no open code finding: round 40 D1
is done (`audit-lead.md`, "Verified claims"). It is not accepted yet,
because round 39's rule makes the new macOS `renamed_file` failures a
change of this decision, and Done when 4 needs all `tests/cli.rs` tests to
pass. This is a fix round: no new stage (stage rule of the note
`2026-12-09 19:24:38`). Stage 12 stays uncommitted. No push, no CI run and
no install from the branch.

### D1 (P2) Make the macOS `renamed_file` tests pass

- Change: find the cause of the `billet-mac` failures of
  `loop_contribute_again_replays_two_receives_past_changes_to_the_renamed_file`
  and `..._past_adds_and_deletes_of_the_renamed_file` (Git object errors in
  the test's own `git add`/`commit`/`push` in `f.owner`, from round 38 on;
  see lead-1), and fix it. If the cause is outside blt-loop (for example
  Git's background work on the host), make the tests not depend on it,
  with no change to what they check. If blt-loop is the cause, fix the
  product code and add a test that fails on the old code. No new behavior.
- Where: `tests/cli.rs` (`closer_git`, `contribute_replays_two_receives_in_order`
  and its helpers) or the product code found as the cause.
- Done when:
  - The handoff names the cause with its proof from `billet-mac` (for
    example `git --version`, the `maintenance`/`gc` config, a trace of a
    failing run), or says the cause is not known and what was ruled out.
  - The navigator's full `cargo test --locked` runs on `billet-mac` on the
    handoff fingerprint pass three times with no `renamed_file` failure,
    and the two tests pass 20 times alone. Windows and Linux stay green.
  - All goldens, `tests/cli.rs` with no `blt` on `PATH`, the README gates,
    `cargo +1.89 test --locked` and Windows Clippy pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff and report 2: the macOS failures are host or Git flakiness | Not proven: the test and its helpers are the same as on `main`, but on `billet-mac` they failed in 4 of 5 B129 runs from round 38 on, in 0 of 6 before, and in 0 of 2 on `main`. Kept as D1. |
| Report 2: no findings | Its D1, mutant and gate results are right (I got the same); only its macOS view is not taken, see above. |

## Decided by the person

None in this round. No contract point changed, and no point of contract or
scope is open: D1 follows round 39's decision, Done when 4 and 5, and the
stage rule (Q3, note `2026-12-09 19:24:38`). Stage 12 is accepted and then
committed only after D1 is done.

## Sources

- `blt show B129` (Done when 4, 5, 10, Q3, QA, QB; notes of
  `2026-12-09 19:24:38`, `2026-12-13 05:26:39`, `05:33:08`, `07:10:16`,
  `07:52:31`); `architecture.md` stage 12.
- `review/round-39/decision.md` (rejected lead-1), `review/round-40/decision.md`;
  `review/round-41/handoff.md`; reports `review/round-41/audit-2.md` and
  `review/round-41/audit-lead.md`.
- `tmp/remote/billet-mac-*.log` (13 full runs and one run of the two tests alone, 2026-12-12 07:48 to
  2026-12-13 08:52), `tmp/remote/billet-win-20261213-084429.log`.
- My runs: gates, `cargo +1.89 test --locked`, `tests/cli.rs` with no
  `blt` on `PATH`, one mutant of `path_same_or_inside` in a temp copy.
