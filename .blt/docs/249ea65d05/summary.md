# Archive: B200

## Work

Test-only fix in `tests/cli.rs` and `tests/loop_prompts.rs`. The receive test fixture showed the old pull request head on the first read after a push and ran `$GH_DIR/mutate` only after that read, so `wait_own_pushed_head` slept one fixed second after each push. `RECEIVE_GIT` in `tests/cli.rs` now runs `$GH_DIR/mutate` once after a successful `git push`, with `RECEIVE_GIT_SYNCED` guarding nested calls, keeping the push exit code. All three 30 second test limits (`RECEIVE_TEST_LIMIT` in `tests/cli.rs` and `tests/loop_prompts.rs`, and `wait_for_events` in `tests/cli.rs` via `LONG_LIMIT`) were raised to 120 seconds. Verified with 200 of 200 passes under 4 parallel full `cli` suites, plus `fmt`, `clippy`, and `cargo test`.

## Decisions

None.

## Rejected points

None.

## Commits

a5fe69cde18e73f6a03d4bd176db77b0ed88de13 Make the contribute and receive test stable under load

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/249ea65d05/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/249ea65d05/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/249ea65d05/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/249ea65d05/sessions.jsonl'
