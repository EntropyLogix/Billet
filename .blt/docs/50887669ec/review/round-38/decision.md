# Decision: B129, round 38

## Verdict

changes needed

Stage 11 (`receive N --audit-only`) is not accepted yet. D1-D7 of round
37 are done on Linux and Windows, with their mutants killed; only the
macOS proof is missing. This is a fix round of stage 11 (Q3): fix D1
only; do not start stage 12. No push, no CI run and no install from the
branch.

## Changes

### D1 (P1) macOS `cargo test --locked` passes

- Change: find why the navigator's two macOS runs of the round 38
  fingerprint lose Git objects in the setup of
  `loop_contribute_again_replays_two_receives_past_adds_and_deletes_of_the_renamed_file`
  and `..._past_changes_to_the_renamed_file` (`unable to read 0e2263...`,
  `remote unpack failed: eof before pack header`, `invalid object ... for
  'moved.txt'`; lead-1). Use the logs
  `tmp/remote/billet-mac-20261212-230118.log` and `-230713.log`. Check
  first what lead-1 lists under "Not verified" (host disk space, the two
  tests alone, `--test-threads=1`); the navigator runs the remote tests.
  If the cause is in the tests or the product, fix it with no change of
  1.5.0 behavior. If it is the host, say so in the handoff with the
  evidence, and change no code.
- Where: `tests/cli.rs:30364-30520` and its helpers, or no code (host).
- Done when: the navigator's macOS run of the new fingerprint passes
  `cargo test --locked` (cli and goldens: this also proves round 37 D1,
  D2 and D3 on macOS); Windows and Linux stay green; the handoff names
  the cause and its evidence.

For all changes: the README gates, `cargo +1.89 test --locked`, Windows
Clippy and `tests/cli.rs` with no `blt` on `PATH` pass.

## Rejected points

None. Round 37 D1-D7 are done on Linux and Windows (`audit-lead.md`,
"Verified claims").

## Decided by the person

None in this round. No contract point changed, and no point of contract
or scope is open.

## Sources

- `blt show B129` (Done when 4, 5; Q3, QA, QB; notes of 2026-12-11
  05:08:03 and 2026-12-13 01:41:26); `architecture.md` (G2, G3).
- `review/round-37/decision.md`; `review/round-38/handoff.md`;
  `review/round-38/audit-lead.md`, the only report of this round.
- `tmp/remote/billet-mac-20261212-230118.log`, `-230713.log`,
  `-164602.log`; `tmp/remote/billet-win-20261212-230118.log`.
- My runs: gates, `cargo +1.89 test --locked`, cli with no `blt` on
  `PATH`, mutants L8, L9, L11, L12, and a new recording of
  `receive-audit/` from `v1.5.0` in a temp clone.
