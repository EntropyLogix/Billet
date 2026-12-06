# Handoff: B95, round 02

## Summary

The eight changes D1 to D8 of round 01 are done. D1 and D6 changed `loop/bin/loop`; D2 to D5, D7 and D8 are tests. Each D has a test, and I ran the mutants of the "Done when" lines (below). All gates pass. Q1 A, Q2 A and Q3 A of `questions/09-lead.md` are used as written.

## Changes

- D1 (`loop/bin/loop`, `fork_branch`, `fork_push`): the lease is the local `contribute/KEY`. When `origin` has a `contribute/KEY` that is not the local tip (no local branch: any commit), contribute stops before the gates with `blt-loop: origin has a commit on contribute/KEY that blt-loop did not push: HASH7.` and the `Next:` of the contract, exit 2, nothing pushed. `fork_push` leases on the local tip (`--force-with-lease=refs/heads/BR:LOCAL`). `loop/README.md` ("Work in a fork") says what is leased.
- D6 (`loop/bin/loop`, `fork_lock`, `fork_clear`, `fork_mark`, `fork_setup`, `fork_tmp_begin`, `fork_gates`): `.git/blt-loop-fork` is now a lock. `fork_setup` makes it with `mkdir` and writes `.pid` (process id and the running command). If it exists and its process runs, the second command stops: `blt-loop: blt-loop contribute B97 runs in this repository (process PID).` (or `blt-loop sync`) and `Next: wait for it, then run blt-loop sync again` (`blt-loop contribute B97` for contribute). A directory with no running process (stale, or no `.pid`) is removed (CA1). `fork_tmp_begin` now clears only the worktree and files inside, not the lock. `fork_gates` stops with `the temporary worktree ... is gone` if its worktree is not there, so `Gates: passed` is never printed without a run. `loop/README.md` names the new stop.
- Tests in `tests/cli.rs`: D2, D3, D4, D5, D7, D8 and the tests of D1 and D6 (table). `Closer` has a new method `loop_cmd` (the old `blt_loop` uses it).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (a): another commit on `origin`'s `contribute/KEY` between two runs; also with no local branch; `origin` keeps it; after the branch on `origin` is deleted the run pushes | `loop_contribute_again_stops_for_a_commit_on_origin_that_it_did_not_push` (exact stop text and `Next:`, `f.state()` equal before and after, `origin` rev equal to the other commit, no `pr edit`) |
| D1 (b): `origin` moves during the run (a gate pushes there) | `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run` (`git push to origin failed:`, its `Next:`, `origin` keeps the other commit, local `contribute/KEY` unchanged, no `pr edit`) |
| D1 mutants | `--force-with-lease=...` -> `--force`: caught. Stop removed (lease from `ls-remote`, no stop): caught by (a). Lease value `$FORK_REMOTE_OLD` with the stop kept: survives, and cannot be told apart: the stop makes it equal to the local tip (see Disputed). |
| D2: first `--finish` adds the note and `blt close` fails, second closes with one note | `loop_closer_second_finish_adds_no_second_code_commits_note` (a `blt` shim fails `close` while a flag file exists; exit 2 with `blt close B1 failed`; status `review`, 1 note; then closed, 1 note). Mutant `false \|\|` at the note check: caught |
| D3: `updated_at` of A4, both directions | `loop_sync_merges_notes_in_time_order_and_keeps_the_fork_s_later_update_time` (fork later: merged value is the fork's) and `loop_sync_keeps_the_owner_s_later_update_time` (owner later: merged value is the owner's). Both pause 1.1 s first, so the times differ from the base. Mutants `return o` and `return t` in `later`: each caught (3 runs of `return t`, all caught) |
| D4: dependency open upstream | `loop_contribute_stops_for_a_dependency_that_is_open_upstream` (`B3 depends on B2, which is not upstream.` and its `Next:`). Mutant: `open/KEY.md` counted as upstream: caught |
| D5: every A10 pattern, a near name, a renamed-to file | `loop_contribute_marks_every_secret_pattern_and_the_name_a_file_was_renamed_to` (11 patterns marked, `env.txt` not marked, `R config.txt -> config.pem (looks like a secret)`, stop names `config.pem`). Mutants: each of `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `*.pfx`, `id_rsa`, `id_dsa`, `id_ecdsa`, `id_ed25519`, `credentials.json` removed: each caught. Old name of a rename checked: caught |
| D6: sync (and a second contribute) while contribute runs its gate | `loop_sync_and_contribute_do_not_remove_the_worktree_of_a_run_that_goes_on` (slow gate on a flag file; sync exit 2 with the new text and `Next:`, the same for `contribute`; the worktree is still there; then contribute ends with exit 0, `Gates: passed` and `Pushed:`; `.git/blt-loop-fork` is gone; sync runs). Mutant: `kill -0` -> `false`: caught. The stale case of `loop_sync_with_nothing_new_changes_nothing` passes |
| D7: upstream note between two fork notes, time order | same test as D3 fork-later (order: `dev: first fork note`, `owner: owner note between`, `dev: last fork note`). Mutant: no sort in `mergelines`: caught |
| D8: closer `Next:` with `upstream`, archive step not offered | `loop_closer_names_contribute_when_the_archive_step_is_not_offered` (reads `Next: optional: blt-loop contribute B1 (a pull request to upstream)`). Mutant `none) printf "%s" "$step"`: caught. See Disputed for how the test reaches this state |
| Q1 A (site at 320, 760, 1280 px, both layouts) | `questions/09-lead.md`: the person checked the site with Playwright; the "Done when" site point is done. Not checked by me |
| Gates | `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked` 13 + 285 passed; `cargo +1.89 test --locked` 13 + 285 passed; `./target/debug/blt check`: `registry is clean` |

## Contract notes

- CA1: done, as in round 01. A temporary worktree of a run that no longer runs is still removed, now by `fork_lock` (stale: `loop_sync_with_nothing_new_changes_nothing`, stale worktree case, passes). A worktree of a run that goes on is not removed (D6 test).
- CA2: done, as in round 01 (`CONTRIBUTING.md`, "With `blt-loop`").

## Checks run

- Gates as in the table. No new code comments in the diff (grep of added lines: only two Markdown headings).
- Mutants: run one at a time on a copy of `loop/bin/loop` made in the project's `tmp/`; the original was put back after each and compared (`diff`: same). `tmp/` is removed.

## Disputed

- D1, the mutant "lease from `git ls-remote`": with the stop of D1 kept, `ls-remote` and the local tip are the same value whenever the push runs, so the two leases act the same; no test can tell them apart. The mutant that also drops the stop is caught (a), and `--force` is caught by (a) and (b).
- D8: after `--finish`, the issue always has files in its docs directory (the decision file that the closer needs), so `archive_state` is never `none` in the real flow, and the branch `none) printf '%s' "$offer"` in `finish_next` is not reached by a normal run. The test makes the state with a `post-commit` hook that removes the docs of the issue and amends the commit; then the line is the design's. A person may decide to remove that branch as dead code, or keep it.
- Open from round 01 (not changed): the A13 path is printed absolute; the conflict stop keeps the design words about `git rebase`; the real `gh` against GitHub is not run (shim only).

## Unrelated problems recorded

None. The person's notes of Q3 outside B95 (diagram width at 760 px, `--no-loop` line break in the install text) are for a person to turn into issues.

Worktree: /config/workspace/Billet-b95
Branch: b95-send-issues-from-a-fork-with-blt-loop-contribute-and-sync
Fingerprint: HEAD f43c1c587ada7519d47c113e245e31926d109937 diff ce5c95f9a0f1 untracked e69de29bb2d1
