# Handoff: B268, round 02

## Summary

Implemented the navigator channel contract after round-01 rework. Channel files are per writer, settings are independent from shared notes, read marks are per writer, signatures distinguish person messages, and listener status is visible.

## Changes

- `src/loop/navigate/channel.rs` now creates one machine ID atomically, derives a checkout writer ID, writes only writer JSON and JSONL files under a local writer lock, preserves unknown fields, reads writers by read marks, sorts messages by time, warns on malformed records and state, limits first use to the newest 20 messages, and coordinates two waits with listener locks.
- `src/loop/config.rs`, `src/loop/navigate.rs`, and `src/loop/cruise.rs` add independent `channel` and `listen` settings, channel status output, person signatures, listener output, and channel-aware cruise waits.
- Help, README, role documents, usage snapshots, and CLI tests were updated for the new contract. The previous single-file channel test was replaced with a per-writer test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Per-writer files and independent numbering | `tests/cli.rs:83636`, `cargo test -q --test cli loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` passed |
| Old channel file ignored and malformed writer does not hide another writer | `tests/cli.rs:83636`, same test passed |
| Channel settings, shared-note separation, signatures, and status output | `tests/cli.rs:80845`, `tests/cli.rs:82910`, full CLI suite passed |
| Cruise waits and one-message consumption by two waits | `tests/cli.rs:84706` and `tests/cli.rs:85234`, full CLI suite passed |
| Usage and prompt snapshots | `cargo test -q --test loop_prompts` passed, 23 tests |
| Full suite | `cargo test -q` passed, 1018 CLI tests and all other suites passed |

## Contract notes

- CA1 done. `collect` treats a missing read mark as zero. First use keeps the newest 20 messages, advances marks for older messages, and prints the older-message count. Covered by the per-writer channel test and full CLI suite.
- CA2 done. Both `person` and `person-through` are unread for the navigator of their own project and advance that writer mark when shown. Covered by signature and inbox paths in the full CLI suite.
- CA3 done. Both waits may hold the shared listener lock. The writer lock and read marks let the first wait consume a message once while the other continues. Covered by `loop_cruise_two_waiters_and_one_message_return_it_once`.
- CA4 done. Machine ID creation uses a create-new temporary file and an atomic hard-link winner, then every caller reads the winning file. The per-writer test exercises concurrent writer setup. Full CLI suite passed.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `cargo test -q` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b268
Branch: b268-give-the-navigator-channel-own-files-separate-settings-and-show-who-listens-and-has-read
Fingerprint: HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff 509aa6017d02 untracked e69de29bb2d1
