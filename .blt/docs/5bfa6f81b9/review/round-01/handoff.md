# Handoff: B293, round 01

## Summary

All six points are done. Gates pass: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` (all green).

## Changes

- `src/loop/navigate/channel.rs`: `own_listening(root)` tells if a wait of this project holds the listen lock.
- `src/loop/navigate.rs` (channel start): always prints `Talk: ask|free` (default `ask`). With `listen always` and a wait running it prints `Listen: always; a wait runs now, do not start another`; else the old start line.
- `src/loop/navigate/save.rs`: issue IDs are kept only when they are issues of this project (registry via `BLT_DIR` or `.blt`, prefix from its config), printed on one line `- B1, B2`. `Date:` and the exchange times use local time (same `talk::local`). On `load` with the talk, the `## Recent exchanges` section is cut from the saved text; without the talk it stays. Old saved states load as before.
- `talk.rs`: `local` and `epoch_of` are `pub(super)`. `stats.rs`: `registry_prefix` is `pub(crate)`.
- `loop/roles/navigator.md`: new sentence in Notes; one sentence in the listen paragraph about `Talk:` and a running wait. Prompt snapshots (`navigate/place`, `navigate/start`) updated.
- README and help: they do not describe this output, so no change.

## Evidence

| Item | Evidence |
| --- | --- |
| 1 wait runs | `loop_navigator_start_shows_talk_and_a_running_wait` (tests/cli.rs): spawns `inbox --wait`, start must say `a wait runs now` and not `start now in the background`; idle start keeps the old line |
| 2 Talk | same test: `Talk: ask`, after `talk free` `Talk: free` |
| 3 issue IDs | `loop_navigator_save_and_load_{claude,codex,agy}_session`: commands hold `SHA-256 P1 A12`; state must hold `- B1, B2\n` and none of the words; claude test also checks absence |
| 4 local time | `loop_navigator_save_uses_local_time_and_load_with_talk_drops_exchanges`: `TZ=XXX-5:30`, now `2026-12-20T20:00:00Z` gives `Date: 2026-12-21 01:30` and `Person (2026-12-16 15:30)` |
| 5 exchanges | same test: `load` keeps `## Recent exchanges`; `load --talk` drops it; `loop_navigator_talk_options_and_setting` checks the exact `--talk` output |
| 6 sentence | `loop_navigator_role_text_and_docs` asserts the sentence |
| 1.5.7 state loads | plain `load` of states in the tests still prints the saved bytes; a state with `Recent exchanges` and UTC date loads with and without the talk |
| Fails without change | with the src/loop changes reverted (`git apply -R`), these failed: the two new tests, `save_and_load_claude_session` (`missing "- B1, B2\n"`), `talk_options_and_setting`, `role_text_and_docs` |

## Contract notes

none

## Checks run

- `cargo fmt --check`: ok
- `cargo clippy --all-targets -- -D warnings`: ok
- `cargo test`: all pass (cli 1052, loop_prompts 23, unit 159)

## Disputed

none. Notes: existing tests used issue IDs that are not issues (`B12`, `B34`, `B77`); they now add issues first. Tests that said the role text has no word `language` now check for `language setting`, as the contract sentence needs the word.

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b293
Branch: b293-make-the-navigator-start-and-load-shorter-and-more-exact
Fingerprint: HEAD b1f64208f915c4c003c951044454fb3959af68d4 diff 25224945a9eb untracked e69de29bb2d1
