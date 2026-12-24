# Audit lead: B288, round 01

## Verdict

changes needed

## Code state

matches the handoff (HEAD 6aafbf2 diff 5a317d5c26c2 untracked e69de29bb2d1).

## Findings

lead-1 and lead-2 below.

## Verified claims

- Diff read (`git diff main`): `fingerprint_value` in `src/loop/issue.rs` reads the six fields and returns only `HEAD H diff D untracked U`. `recorded_fingerprint`, `recorded_fingerprint_text`, accept preflight and handoff check use it. Status, close, report and engine read through `recorded_fingerprint`.
- `cargo test --locked -q --test cli loop_fingerprint_with`: 2 passed. `cargo fmt --all -- --check`: exit 0.
- Contract "remark after value closes": test `loop_fingerprint_with_a_remark_after_the_value_closes` asserts `Code:  matches` on status and close, and `c.finish(0)`. Mutant 1 (return whole rest of the line): both new tests FAIL. Caught.
- Contract "changed hash refused": test `loop_fingerprint_with_a_changed_hash_and_remark_is_refused` asserts the CHANGED text and refusal. Caught by mutant 1.
- Contract "line with no such value refused as today": only old tests (missing, `none`). Mutant 2 (drop the hex check of the `untracked` token): `cargo test --test cli fingerprint` 9 passed. NOT caught. See lead-1.
- Gates: clippy and the full suite were not re-run by me. I ran only the two tests, the fingerprint filter and fmt. The full run in the mutant copy had 3 engine failures (`loop_engine_*other_version*`), in a copy under `tmp/`, with a changed `issue.rs`. Not tied to this change; the handoff names a known `Text file busy` race.

Cases (first round):
- files missing, unreadable, empty: covered by old tests; code returns `None`. Not probed by me (reading only).
- tool failing in the middle: not used here, the change reads text only, no writes.
- parallel work: not used here, no shared state.
- repository (submodules, renames, long history): not used here, parser reads one handoff line.
- system (OS, git, case): not used here, text parser.
- run again or stopped: not used here, no state.

### lead-1 (P3, normal use): no test for a malformed value

Place: `src/loop/issue.rs` `fingerprint_value`.
Case group: a `Fingerprint:` line that starts with `HEAD ` but has a bad shape (non-hex token, missing `untracked`, wrong keyword). Cases: bad `diff` token, bad `untracked` token, missing field.
Wrong: the contract says such a line is refused as today. No test shows it. Removing the `untracked` check keeps all fingerprint tests green.
Expected: a test with a malformed value that is refused as missing or changed.

### lead-2 (P3, normal use): a bad last line falls back to an older line

Place: `recorded_fingerprint_text` (`.rev().find_map`).
Case group: a handoff with two `Fingerprint:` lines where the last one is malformed. Before: `last_value` took the last line starting `HEAD `, so a later bad line gave a mismatch. Now the bad line is skipped and an older valid line is used. (Read from the code; not run.)
Expected: decide if "refused as today" means the last `Fingerprint:` line must be valid. `closer_lines` in `report/proof.rs` and `close/proof.rs` anchor on the last line starting `Fingerprint:`, so the two rules differ.

## Not verified

- Full clippy and full test suite by me. Confirm: run both in the worktree.
- lead-2 by a run. Confirm: a handoff with a valid line then a malformed line, then `blt-loop status`.
