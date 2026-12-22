# Handoff: B247, round 06

## Summary

Fixed the channel cursor loss after `navigate say` and added the four contract tests requested by round-05 D2. Shared edits keep unread foreign records available, and the new tests cover outside-Git project-note overlap, the default talk permission, shared commit exclusion and refused setup state.

## Changes

- `src/loop/navigate/channel.rs:305-349` now compares the current cursor with unread foreign records before the new message. It advances past the new own record only when no such record is pending.
- `tests/cli.rs:75311-75324` places project notes outside Git and checks equal, child and symlink shared paths against the exact overlap refusal.
- `tests/cli.rs:75355-75359` checks that a missing `talk` key refuses `say` with `talk is set to ask.`.
- `tests/cli.rs:76504-76529` checks that shared edits with `navigator_commit: on` emit no commit result. A controlled Git executable makes the test fail if the shared edit enters the commit path.
- `tests/cli.rs:76462-76470` checks the two-message cursor case. `tests/cli.rs:76572-76707` runs twelve parallel messages, then checks all six foreign messages per project and no own messages.
- `tests/cli.rs:75422-75441` checks that a refused foreign setup leaves the new project's loop entry without `shared`.

## Evidence

| Item | Evidence |
| --- | --- |
| D1 fault reproduced before the fix | After adding the regression case and before changing `channel.rs`, `cargo test --locked --test cli loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit -- --exact --nocapture` exited 101. The new B-says-then-B-inbox assertion failed because B's inbox was empty. |
| D1 fixed case group | The two-message case and the twelve-message parallel case pass in `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`. Each project receives every foreign message once and receives none of its own messages. The second inbox call is empty. |
| D1 mutant check | The old cursor write mutant, `read_cursor(&cursor).max(message.seq)`, fails the focused channel test at the B inbox assertion. |
| D2 overlap | `loop_navigator_shared_setup_refusal_config_and_compatibility` passes with exact refusal text for an external notes path, a child path and a symlink into the notes. L1, which drops the containment check, exited 101 at the child-path assertion. |
| D2 default talk | The setup test passes with no `talk` key. L11, which changes the fallback from `ask` to `free`, exited 101 because `say` succeeded instead of refusing. |
| D2 shared commit exclusion | The channel test passes with `navigator_commit: on`, no commit output and no repository changes. L12, which disables the shared early return, exited 101 with `Not committed: merge and rebase and cherry-pick in progress`. |
| D2 refused setup state | The setup test passes with a foreign file in the target and no `shared` key for that project. L20, which writes the setting before setup, exited 101 because the loop entry contained `shared`. |

## Contract notes

- CA1: done. The setup test passes shared unreadable-section output with the named repair command.
- CA2: done. The routing test passes shared edits during a project pause and refuses project and cross-notebook project-note edits.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed.
- `cargo test --locked -- --quiet`: passed, 896 CLI tests passed and 1 was ignored.
- `cargo +1.89 test --locked -- --quiet`: passed, 896 CLI tests passed and 1 was ignored.
- `git diff --check`: passed.
- No added Rust comments were found.
- Focused D1 and D2 tests passed after the fix.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b247
Branch: b247-share-navigator-notes-and-a-message-channel-between-projects
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 11519c636b3a untracked 296fd6a2a27f
Change: 7e970da08346ef0d03f76866a0734a019bd5bc5f
Change base: da586d9b846cfa53ed25834b064d792d78bd98fd
Change tree: f6b15a6c69f76addfb6c3a5f50a2b570dc4e53e9
blt-loop fingerprint warning: untracked src/loop/navigate/channel.rs is part of the handoff code; commit it with the change, remove it, or add it to .git/info/exclude
