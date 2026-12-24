# Audit: B296, round 02 (lead)

## Verdict

changes needed

## Code state

The handoff fingerprint matched the worktree before this audit. No audited code file changed during the audit. The contract was updated after the person's answer to resolve lead-2.

## Reports used

I used `.blt/docs/4fa74a6e23/review/round-02/audit-gate.md`. Its three findings were checked. Lead-1 and lead-3 remain open. Lead-2 is resolved by the person's decision and the contract update. The round-01 contract audit has no open finding and the handoff has no contract notes.

## Findings

### lead-1 (P1) `--write` can delete an old compact file during rollback

- Kind: forced failure
- Where: `src/loop/navigate/compact.rs:1322` and `src/loop/navigate/compact.rs:1333-1357`.
- Problem: `fs::read(&file_path).ok()` records an unreadable existing compact file as if no file existed. If draft removal then fails, rollback calls `remove_file` on the newly written path and deletes the old compact file. The refusal still says that the compact file is as before.
- Reproduce: Keep an existing compact file, make it unreadable, make draft removal fail, then run `blt-loop navigate compact DAY --write`. The draft stays but the old compact file is missing.
- Expected: A failed draft removal preserves the old compact file and its bytes even when the old file could not be read, or leaves no file only when none existed before. The message must not claim the old file is unchanged when it was removed.
- Verdict for gate-1: confirmed, changes needed.

### lead-2 (P2) `Loaded before` did not keep the compact form and size

- Kind: normal use
- Where: `src/loop/navigate/load.rs:180-197` and `src/loop/navigate/load.rs:355-369`.
- Problem: The old contract left the compact marker and size undefined when a stored compact day was shown after `--full`, or after an unreadable or all-fallback compact file.
- Reproduce: The previous code printed `DAY (compact)` after `--full` and dropped the marker for an unreadable compact file.
- Expected and decision: The mark `compact` comes only from the loaded-days file and stays in every `Loaded before` case. Without `--full`, a kept compact day is `DAY (N KB, compact)`, where N is the size this load would read, including the normal size on fallback. With `--full`, it is `DAY (compact)`. The person approved this wording, and `blt update B296` changed exact form [13].
- Verdict for gate-2: resolved by the person's answer and contract update.

### lead-3 (P2) An unreadable stored draft is shown as no draft

- Kind: forced failure
- Where: `src/loop/navigate/compact.rs:1299`, `src/loop/navigate/compact.rs:1420-1422` and `src/loop/navigate/compact.rs:1447`.
- Problem: An existing draft that cannot be read is treated as absent. `--write` says there is no draft instead of naming the path and read error. The show command prints `Draft: none` while the file exists and gives no table.
- Reproduce: Create a valid stored draft, remove read permission from the draft, then run `blt-loop navigate compact DAY --write` and `navigate compact DAY`.
- Expected: The commands report that the existing draft cannot be read, include the path and error, and do not claim that no draft exists.
- Verdict for gate-3: confirmed, changes needed.

## Verified claims

- `cargo fmt --check`, `cargo clippy -q --all-targets -- -D warnings`, and `cargo test -q` all passed. The full suite reported 14, 191, 1080 and 23 passing tests, with one ignored CLI test.
- `cargo test -q --test cli loop_navigator_` passed 154 tests, including the new round-02 regression tests.
- D1 was checked in `read_talk` and `load`: `--full` passes `use_compact = false`, and the named full-load test covers all selection orders.
- D2 was checked in `Action::Write` and its regression test. The rollback works for readable old files and for no old file, but lead-1 remains for an unreadable old file.
- D3 was checked in `compact_day` and `list`; the all-sections-fallback test keeps both sizes and passed.
- D4 was checked in `loop/roles/compact.md` and its role-text test. The role text now asks the navigator to propose sections for new talk, gaps and parts of a `Left out:` section.
- Points 1 through 7 and the non-disputed parts of point 8 were covered by the existing round-01 tests and round-02 tests. Point 8's `Loaded before` wording is now recorded in the contract.
- Later-round case groups were checked by the gate report and code review. Files can be missing or malformed, failed writes keep the draft, changed sections fall back with warnings, and a second session or talk after the compact stays in the normal load path.
- Mutants for D1, D2 and D3 were reported and each failed its named regression test. D4 is text-only and its role assertion failed when the new sentence was removed.

## Not verified

Native Windows and macOS runs, CRLF drafts, case-insensitive file systems, and two concurrent compact commands were not run. They do not change the three confirmed findings or the resolved contract wording.

## Contract and scope advice

- Points 1 through 7: keep the current implementation and tests after lead-1 and lead-3 are fixed.
- Point 8: the person's decision is now part of exact form [13]. Keep the compact marker from `loaded/`, show its size without `--full`, omit the size with `--full`, and use the normal size on fallback.
- Scope: no other product or documentation changes are required by this audit.
