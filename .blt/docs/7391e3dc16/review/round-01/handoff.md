# Handoff: B209, round 01

## Summary

Fixed `blt-loop` ID argument handling. `blt-loop work --help` and `-h` print the usage and write nothing. `work` refuses a bad ID or option before loading an issue or writing a file. Other ID commands use the same checks, and `Next:` lines were added to the new refusals.

## Changes

- `src/loop/main.rs`: first argument `--help` or `-h` of any command prints the usage and exits 0.
- `src/loop/work.rs`: detect help before project checks; validate the ID and all options first; add `Next:` lines to refusals.
- `src/loop/issue.rs`: add `id_not_option` and `valid_id`; reject `blt show` output without a non-empty `id` and `docs_dir`.
- `src/loop/review_role.rs`, `src/loop/contract_role.rs`, `src/loop/status.rs`, `src/loop/report.rs`, `src/loop/answer.rs`, `src/loop/session.rs`, `src/loop/close.rs`, `src/loop/cruise.rs`, `src/loop/sync/contribute.rs`: reject empty or option IDs before loading, handle `--help`/`-h` for session and cruise forms, and add `Next:` lines to the new refusals.
- `tests/cli.rs`: add `loop_id_commands_reject_help_and_bad_ids_without_writing`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `blt-loop work --help` and `-h` print the usage and write nothing. | `tests/cli.rs:13381` (`loop_id_commands_reject_help_and_bad_ids_without_writing`): cases `work --help`, `work -h`, and `work ID --help` assert exit code 0, stdout equal to `blt-loop --help`, empty stderr, and unchanged `tree_bytes_b23` snapshots of main and root. `cargo test --locked` passed. |
| `blt-loop work` refuses an unknown option or an empty ID before it writes a file. | Same test, `tests/cli.rs:13439`: cases `work`, `work ""`, `work --bogus`, `work --bogus x`, `work ID --bogus x`, `work ID --rounds 0`, and `work ID --rounds` assert exit code 2, work usage text, a `Next:` line, and unchanged snapshots. Same test asserts no root `sessions.jsonl`. `cargo test --locked` passed. |
| Other `blt-loop` commands that take an ID reject help and bad IDs without writing a file. | Same test: help cases for dev, design, arch, audit, status, report, accept, contribute, archive, close, session start/one/wait/stop/answer, navigate cruise, and cruise stop assert usage on stdout, exit 0, empty stderr, and unchanged snapshots. Empty/option-ID cases for the same commands plus work and answer assert exit 2, `blt-loop:` prefix, `Next:` line, and unchanged snapshots. `cargo test --locked` passed. |
| `blt show` help output can no longer become an empty issue. | `src/loop/issue.rs:297`: `load_at` rejects output without a JSON object with non-empty `id` and `docs_dir`; it prints a refusal with a `Next:` line and exits 2. Covered indirectly by the test above. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed; 802 passed and 1 ignored in `tests/cli.rs`, 23 passed in `tests/loop_prompts.rs`, all other test binaries passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b209
Branch: b209-blt-loop-work-help-starts-a-supervisor-with-an-empty-issue-id
Fingerprint: HEAD e51b2fc5bf6ed48a0009ef0545469663976da598 diff 5c071dde725f untracked e69de29bb2d1
Change: f61f15dc3fc9e7aa368303fe9f0e6eda2716eccf
Change base: e51b2fc5bf6ed48a0009ef0545469663976da598
Change tree: 17f6e7951e8371ce5ac9c4b0f83a8b0d98992e49
