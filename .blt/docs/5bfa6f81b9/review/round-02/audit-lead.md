# Audit: B293, round 02 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B293`: `Code: matches the handoff (HEAD b1f64208f915c4c003c951044454fb3959af68d4 diff ce146ae6f871 untracked e69de29bb2d1)`. Audited the worktree `/config/workspace/Billet-b293` as a diff against `b1f6420` (main), changes not committed.

## Findings

none

## Verified claims

Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets -q -- -D warnings` exit 0; `cargo test -q` exit 0 (cli 1054 passed 1 ignored, unit 159, loop_prompts 23, other 14).

Contract notes: the handoff says `none`; the issue has no `Contract notes:` IDs (`blt show B293`).

Items of the round 01 decision:

- D1 (bad registry file keeps IDs): read `src/check.rs` `usable_issue_numbers` (uses `scan`, the same scan as `blt list`, open and closed) and `project_issue_ids` in `src/loop/navigate/save.rs`. Test `loop_navigator_save_keeps_issue_ids_when_one_registry_file_is_bad` asserts `- B1, B2\n` (`tests/cli.rs:58894`) with `.blt/open/broken.md` bad. Cause: one failing load emptied the known IDs. Case group "a file in the registry that is not a good issue", checked by a probe (project with B1, B2 open, B3 closed; transcript names `B1 B2 B3 SHA-256 P1 A12`, worktree build): bad file in `.blt/closed`, empty file in `.blt/open`, file with mode 000 in `.blt/open`, a directory `dir.md` in `.blt/open`: each save gives `- B1, B2, B3`, the same as without the bad file; `blt list` skips the bad files with a warning.
- D2 (`listen start` with a running wait): read `src/loop/navigate.rs` (`listening` now for both settings, new `Listen: start; ...` line) and `channel::own_listening`. Test `loop_navigator_start_with_listen_start_says_a_wait_runs` asserts the new line (`tests/cli.rs:85240`) and no line while idle; `loop_navigator_start_shows_talk_and_a_running_wait` still passes. Case group "is a wait of this project running", checked by a probe with `listen start`: idle: no `Listen:` line; wait of another project on the same channel (`- other: listens now`): no line; own `inbox --wait` running: `Listen: start; a wait runs now, do not ask the person for another`; after `kill -9` of the wait: no line; after `listen always`, idle: `Listen: always; start now in the background: blt-loop navigate inbox --wait`. Role text `loop/roles/navigator.md:47-48` says it for both settings; the two prompt snapshots changed only in this text.
- D3 (README): `loop/README.md` listen paragraph (`Talk:` and the running wait line for either setting), save paragraph (`issue IDs of this project ... (on one line)`, `Times are local.`), load paragraph (`With --talk, the state is printed without Recent exchanges`). Basic English kept. One new prose line has 88 characters; the README already has prose lines longer than 80 on main, so no finding.
- D4 (wrap): `awk 'length>78'` on `loop/roles/navigator.md` lists no line of the listen paragraph (lines 37-48).

Contract points of round 01 (Talk line, local time, exchanges cut, role sentence, 1.5.7 state loads) are in code not changed by this round except as above; gates pass and their tests pass.

Mutants (in a copy of the worktree in `tmp/`, only the tests for the point):

| Mutant | Tests | Result |
| --- | --- | --- |
| M1 `usable_issue_numbers` returns no numbers when `scan` has any problem | `loop_navigator_save_keeps_issue_ids` | caught (panicked at `tests/cli.rs:58894`) |
| M2 `listen start` branch only when `listen_always` (`else if listening && listen_always`) | `loop_navigator_start_` (4 tests) | caught (1 failed, `tests/cli.rs:85240`) |

D3, D4: text points, no mutant.

## Not verified

- `navigate cruise --wait` as the running wait: `src/loop/cruise.rs:777` takes the same listen lock (`begin_listen`) that `own_listening` reads, so the start should say `a wait runs now`; a probe with a running cruise would confirm it.
- Local time on Windows and macOS (as in round 01): needs a run there of `loop_navigator_save_uses_local_time_and_load_with_talk_drops_exchanges`.
