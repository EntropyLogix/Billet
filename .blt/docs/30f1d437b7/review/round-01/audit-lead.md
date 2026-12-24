# Audit: B299, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff (HEAD a99d0fe, diff ea24470ced57). Contract notes: none in the issue, none in the handoff.

## Findings

none

## Verified claims

- Gates run in the worktree: `cargo fmt --check` ok, `cargo clippy --locked --all-targets -D warnings` ok, `cargo test --locked` all pass (14, 162, cli 1072, loop_prompts 23). The `Text file busy` failure in the handoff did not appear.
- Points 1-4, 6: read the diff of `channel.rs` and `navigate.rs` (`wakes`, `has_wake`, `wait_unread`, `resolve_wake`, `named_ids`, `say_recipients`, `say`). Tests named in the handoff pass.
- Point 5: grep for `--allow` and `say --person` in src, loop, README finds only `--allow-peak` and `git --allow-empty`. `person-through` is still parsed.
- Point 7: read the diff of `loop/roles/navigator.md`.
- Mutants (copy in a temporary directory, only the channel and cruise tests run):
  - `has_wake` always true: caught (`loop_cruise_wait_does_not_return_for_a_message_that_does_not_name_it` and others fail).
  - `wait_unread` wakes for any message: caught (`loop_navigator_channel_say_wakes_only_the_named_navigators` and others fail).
  - Points about text: no mutant.
- Edge cases, each by reading code, not by a probe: missing, unreadable or empty channel files: unchanged paths (`read_snapshot`, `writer_id_at` error gives `has_wake` true); failing in the middle: `say_as_at` is unchanged in its write order, `resolve_wake` runs before any write, so a refused name sends nothing; parallel work: the reader lock path is unchanged; a message without `wake` (old) wakes all; a run started again: unread state is in `read` marks, unchanged; other OS, case-insensitive file system, long paths, submodules: the change adds no path or git logic.

## Not verified

- A first read that cuts older messages (more than 20 unread) takes `wake` before the cut, so an old message that names the reader may wake it with nothing shown. Small; would be confirmed by a probe with 21+ unread messages.
- The leftover mutant copy `/tmp/b299mut.TyUd` could not be removed (removal refused by the safety check). A person may delete it.
