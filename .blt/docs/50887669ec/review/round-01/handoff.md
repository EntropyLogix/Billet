# Handoff: B129, round 01

## Summary

Stage 0 is ready for audit. The tests record and replay one sample from
`v1.5.0`: `blt-loop` with no arguments. No command was ported.

## Changes

- Add the recipe runner, file snapshots, normalizer, and Linux recorder in
  `tests/loop_golden.rs` and `tests/loop_golden/`.
- Add a native tool stub built by the tests in a temp folder.
- Add the sample in `tests/golden/loop/usage/no-args/` and mark
  `tests/golden/**` as `-text` in `.gitattributes`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Done when 2; G1, G2, G3: sample and source | `tests/loop_golden.rs:468-549` extracts `git archive v1.5.0 loop`, checks the script's pinned blob, and runs it. `record_flag` rejects record mode outside Linux; `release_script_is_verified` rejects another script and a missing one. The recorded sample passes twice against the shell: exit 0, exact usage text, empty stderr, no file changes. The recorder skips `written` cases; this round has none. |
| Done when 2; G1, G4: files and other tokens | `tests/loop_golden.rs:693-743` checks file additions, changes and deletions, directories, and Unix links. `normalizer_kinds_and_anchors` checks path, time, duration, token count, claim, UUID, PID, temp and version tokens. It checks bytes outside those fields, including CRLF and non-UTF-8 bytes. `git check-attr text -- tests/golden/loop/usage/no-args/expected.json` reports `text: unset`. |
| Done when 2; G4: named commits and unchanged blobs and trees | `tests/loop_golden.rs:971-1070` uses two Git repositories. It checks a recipe name, refs, parents, a moved ref, short IDs, and unknown and ambiguous IDs. Replacing one commit with another from the same repository fails the full comparison. A real blob ID and tree ID stay as printed. |
| G6: native stubs | `tests/loop_golden.rs:1072-1159` checks exact args, stdout, stderr and exit code, two replies for the same args, and refusal for a call with no reply. `tests/loop_golden/stubs.rs` builds and links the stub only in test temp folders. |
| Done when 4, 10; G7: checks | See Checks run. `tests/cli.rs` is unchanged; no command has a Rust path to test in this round. |
| Done when 1, 5-9; G5: port, install, and full coverage | Not verified in stage 0. The Rust binary, hand-off, wider command cases, native Windows runs, install and release work are later stages. No runner from this branch was installed. |
| Q1, Q3, QA, QB | This is stage 0 only. The diff is against the branch base. No commit was made. Audit and later rounds are not part of this handoff. |
| Q2 | No installer change in stage 0. |

## Contract notes

- Not done in stage 0: shared role start rule and `Next:` (stages 2
  and 13); navigator writes, thread count, temp files, name checks and
  topic index rollback (stage 3); final line break in the program path
  (stage 1) and in the working directory (a later command case).

## Checks run

- `BLT_LOOP_GOLDEN=record cargo test --locked --quiet --test loop_golden`: 7 passed.
- `cargo test --locked --quiet --test loop_golden`: 7 passed on each of
  two runs in a row, about 0.13s of test time each.
- `cargo fmt --check` and `cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  437 passed on each toolchain, 0 failed.
- `cargo check --locked --quiet --target x86_64-pc-windows-msvc --test loop_golden`
  and `git diff --check`: pass.
- Not run: macOS and Windows runtime tests. The sample does not exercise
  writes to Git state or replay through the Rust hand-off.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 67a8f6bf3caef0d7bcd782ddabf8b9c58866b904 diff 7ed4483f62ff untracked 820d09e7d83f
