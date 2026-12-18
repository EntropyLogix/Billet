# Handoff: B192, round 04

## Summary

Added the three tests asked for in round 03 D1 and D2. No product code
changed in this round.

## Changes

- `tests/cli.rs:57855`: `loop_engine_session_limit_usage_mark_ends_with_round`
  checks that an agent with a usage limit in round 01 is tried again in
  round 02.
- `tests/cli.rs:57931`: `loop_engine_session_limit_again_clears_used_marks`
  checks that `blt-loop answer ID again` after `no agent left` starts the
  agents of the role list again.
- `tests/cli.rs:58000`: `loop_engine_failed_closer_start_releases_close_lock`
  checks that the close lock is free after a closer start that starts no
  session: `blt-loop close` by hand of another accepted issue goes on at
  once.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: agent with a usage limit in round 01 is tried again in round 02 | `tests/cli.rs:57855` `loop_engine_session_limit_usage_mark_ends_with_round`: `dev` list `claude`, `codex`; `CRUISE_LIMIT=dev:claude`, `CRUISE_VERDICT_R01=changes needed`; round 01 gives `dev claude usage limit`, then `dev codex handoff written`, then `Stop: ... changes needed`; `answer rework`; round 02 gives `dev claude usage limit` again, then `dev codex handoff written`, then closer closed. `dev claude {id}` calls count is 2. Pass. |
| D1: test fails when the used mark has no round in its key | With a backup in `tmp/`, changed `used_prefix` to `format!("used-{role}-")` and ran `cargo test --locked --quiet --test cli -- loop_engine_session_limit_usage_mark_ends_with_round`: failed at `tests/cli.rs:57899`; round 02 started `dev codex` directly with no round 02 `dev claude` usage limit line. Original file restored and backup removed. |
| D1: `again` after `no agent left` starts the agents again | `tests/cli.rs:57931` `loop_engine_session_limit_again_clears_used_marks`: `dev` list `claude`, `codex`; `CRUISE_LIMIT=dev:claude dev:codex`; both get usage limit and `Stop: ... no agent left` with `Agents tried: claude, codex`; `answer again`; `dev claude` and `dev codex` each start again (2 calls each) and both usage limit lines occur twice. Pass. |
| D1: test fails when `again` does not clear the used marks | With a backup in `tmp/`, removed the `progress_clear_prefix` line for the used marks in `process_answer` and ran the test above: failed at `tests/cli.rs:57978` with call counts `left: 1 right: 2` for `dev claude`. Original file restored and backup removed. |
| D2: close lock is free after a closer start that starts no session | `tests/cli.rs:58000` `loop_engine_failed_closer_start_releases_close_lock`: B1 and B2 are accepted and in review; the cruise run has `TMPDIR` pointing to a regular file, so `launch_session` returns `Ok(Err(...))` from `make_tmp`; the closer step prints `Stop: B1 round 01: failed`, no `closer ... started` line, `cruise-calls` does not exist, and `close.lock` does not exist; `blt-loop close B2` with `BLT_LOOP_CLOSE_WAIT=0` starts with `Role:  closer` and no wait line. Pass. |
| D2: test fails when the `Ok(false)` arm does not release the lock | With a backup in `tmp/`, changed the `Ok(false)` arm of the close step to `{}` and ran the test above: failed at `tests/cli.rs:58028` with `failed closer start kept the close lock: kind=run\nid=B1\npid=...`. Original file restored and backup removed. |
| Contract points not changed in this round | All session limit tests from rounds 01-03 pass in the full suite; text and `config --show` tests pass. |

## Contract notes

No contract note IDs in the header.

## Checks run

In `/config/workspace/Billet-b192`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0, no warnings.
- `cargo test --locked --quiet`: exit 0; unit tests 14 and 63 passed; `tests/cli.rs` 755 passed with 1 ignored; doc tests 23 passed; 0 failed. A first full run failed once in `loop_modes_same_steps_and_stops` (round limit printed a duplicate preparation stop under load, as noted in round 03); the test passed alone and on the rerun.
- `blt-loop fingerprint`: `HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff df56cf15acbc untracked e69de29bb2d1`; no untracked file warning.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b192
Branch: b192-limit-sessions-of-one-agent-at-the-same-time-in-a-loop-run
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff df56cf15acbc untracked e69de29bb2d1
Change: 40e5d383f0b142f0067bd5626118a72dd47c0477
Change base: 59357a9e4261248d96deb0eb3673b006910871fa
Change tree: 0b24e86759e11a6d18625c722c56869bf1802d7a
