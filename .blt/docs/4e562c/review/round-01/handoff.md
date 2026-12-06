# Handoff: B95, round 01

## Summary

`blt-loop sync` and `blt-loop contribute ID [--force]` are done as tools in `loop/bin/loop`. The closer records `code commits:` and names contribute in its `Next:` line when the remote `upstream` exists. `blt check` reports a gap in the numbers, and CI runs `blt check`. The PR template, `loop/install.sh` (gh warning), SPEC, README, `loop/README.md` (row 9 and a new "Work in a fork" section), `loop/SKILL.md`, CONTRIBUTING and the site (diagram in both layouts, "Work in a fork" block) follow the design. All gates pass.

## Changes

- `src/check.rs`, `src/names.rs`: problem kind `NumberGap` (`Names::gaps`), text and hint as design section 4. `.github/workflows/ci.yml`: step `cargo run --locked -- check`.
- `loop/bin/loop`:
  - closer: `code_commits` and the note `code commits: HASH CHANGE, ...` or `none` (by `closer`, once, before `blt close`); `finish_next` adds contribute to the last `Next:` line when `upstream` exists. For code on a branch it finds the range by the change ID from the branch tip (up to 200 commits back).
  - `fork_checks`: remotes, `gh` (contribute), main checkout and branch, uncommitted changes, running sessions, A13 stop. `fork_sync_run`: fetch, replay in a temporary worktree in the Git directory (`fork_replay`, `fork_pick`, `fork_filtered`: files of issues closed upstream stay as upstream has them, empty commits dropped, `--cherry-pick` drops commits upstream has), A4 merge (`issue_merge`, awk) of conflicting issue files, then `fork_renumber` (A6, `blt update --number`, commit `Renumber local issues after sync`).
  - `fork_contribute`: A14 checks, sync, already upstream, stops, A5 lookup (`fork_code_commits`), branch (`fork_branch`: code commits without `.blt`, `Close TITLE`, `Renumber TITLE`), `fork_files` (A10), `fork_gates` (A8), `fork_push` (A11, lease), `fork_pull_request` (create or edit, A9 text).
  - usage and dispatch.
- `loop/install.sh`: gh warning, last line, exit status unchanged.
- Docs: `.github/pull_request_template.md` (`Issue:` line, `With blt` item), `SPEC.md`, `README.md` (check text, fork paragraph), `loop/README.md`, `loop/SKILL.md`, `CONTRIBUTING.md`, `site/index.html`, `site/styles.css`.
- `tests/cli.rs`: new tests (below); the check harness lists `NumberGap` as not seedable (gaps are checked by their own test).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Gate: fmt, clippy, tests | `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked --lib --test cli` 13 + 276 passed; `cargo +1.89 test --locked` 13 + 276 passed |
| `blt check` passes on this repository | `./target/debug/blt check`: `registry is clean`, exit 0 |
| V10 / check: gap of one, of more, before the first issue, no gap | `check_reports_a_gap_in_the_numbers` (exact text, hint, exit 1; `B3 comes after B0; B1 to B2 are not used`; json) |
| CI runs `blt check` | `.github/workflows/ci.yml` last step |
| closer: one commit in the main checkout | `loop_closer_records_the_code_commit_from_the_main_checkout` (hash and change ID equal the handoff `Change:`; one note) |
| closer: code on its own branch, 3 hashes oldest first, `.blt`-only commit not listed | `loop_closer_records_the_commits_of_a_branch_oldest_first` |
| closer: empty change gives `none` | `loop_closer_records_none_for_an_empty_change` |
| closer: second `--finish` adds no note | `loop_closer_finish_failed_commit_keeps_index_and_reports_in_session` (`code_commit_notes(&c).len() == 1`) |
| closer `Next:` with and without `upstream` (V9) | `loop_closer_names_contribute_only_with_an_upstream_remote`; the existing closer tests, without `upstream`, keep `Next: optional: blt-loop archive ID` |
| sync: no change | `loop_sync_with_nothing_new_changes_nothing` (exact output, state unchanged); a stale temporary worktree of a killed run is removed |
| sync: local issues after upstream grew (mapping lines, one history line each, commit) | `loop_sync_gives_local_issues_numbers_after_upstream` |
| sync: after a merged contribution, one copy, upstream number | `loop_sync_after_a_merged_contribution_ends_with_one_copy` |
| sync: commit with files of two issues, one upstream | `loop_sync_keeps_the_files_of_the_other_issue_in_a_shared_commit` |
| sync: owner's note on an issue open upstream, fork status, notes in time order | `loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream`; also several commits: `loop_sync_merges_each_commit_of_an_issue_open_upstream` |
| sync: body changed on both sides, or claimed on both: conflict stop naming the file; `main`, files, branches unchanged, no temporary worktree | `loop_sync_stops_when_both_sides_changed_an_issue_in_a_way_it_cannot_merge` |
| sync: stop for a running session, no remote, wrong branch or checkout, uncommitted changes | `loop_sync_and_contribute_stop_for_the_checkout_and_the_sessions` |
| sync: A13 stop for a linked worktree, a detached worktree and a branch not on main; no stop for `contribute/*` and a merged branch | `loop_sync_stops_for_work_that_would_stay_on_the_old_main` |
| contribute: `gh` missing, `gh auth status` fails; both stop before sync | `loop_contribute_checks_gh_before_it_syncs` |
| contribute: free number, exact output, PR text, `gh` call | `loop_contribute_sends_a_local_issue_with_a_free_number` |
| contribute: taken number (`Renumber` commit), code found by change ID after sync | `loop_contribute_gives_a_taken_number_on_the_branch_and_finds_the_code_by_its_change` |
| contribute: issue open upstream (removes `open/KEY.md`, keeps the owner's note, same number, no `Renumber`) | `loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream` (second half) |
| contribute: file of another local issue not on the branch; `code commits: none` | `loop_contribute_leaves_out_the_files_of_other_issues_and_a_missing_code_commit` |
| contribute: archived and not archived | `loop_contribute_uses_the_handoff_or_the_archive_summary`; handoff in the free-number test |
| contribute: `Files:` list, secret stop, `--force` | `loop_contribute_lists_the_files_and_stops_for_secrets` |
| contribute: gate pass, gate fail, no gate | `loop_contribute_runs_the_gates_of_the_template` |
| contribute: rerun (`rebuilt`, `(replaced)`, `gh pr edit`, new `Issue:`) | `loop_contribute_again_rebuilds_the_branch_and_updates_the_pull_request` |
| contribute: already upstream | `loop_sync_after_a_merged_contribution_ends_with_one_copy` (last lines) |
| contribute: stops (open issue, no note, code commit not found: none and two, dependency not upstream) with `Next:` | `loop_contribute_stops_for_an_issue_that_cannot_go_upstream` |
| contribute: cherry-pick conflict (main checked out, no branch, nothing pushed) | `loop_contribute_stops_when_a_code_commit_does_not_apply_upstream` |
| `loop/install.sh` without `gh` | `loop_install_warns_when_gh_is_missing` (warning is the last line, exit 0; none with `gh`) |
| V11 help, SKILL, README row 9, template | usage in `loop/bin/loop`; `loop/SKILL.md`; `loop/README.md` row 9; `.github/pull_request_template.md`; the existing documentation tests pass |
| V12 site at 320 px, 760 px, 1280 px | not verified in a browser (see Disputed); coordinates checked by hand against design section 7 |
| Tests use local bare repositories and a `gh` shim, no network | `Fork` fixture in `tests/cli.rs` (`GH_SHIM`, `upstream.git`, `origin.git`) |

## Contract notes

- CA1: done. A13 prints `worktree PATH (detached)` for a detached worktree (`loop_sync_stops_for_work_that_would_stay_on_the_old_main`). A temporary worktree from an earlier run is removed at the start of every sync and contribute, so it is never listed (`loop_sync_with_nothing_new_changes_nothing`, stale worktree case); "its own" is only the one of this run. On INT, TERM, HUP and on every stop, the EXIT trap removes the worktree (the stop tests assert no `.git/blt-loop-fork`). The interrupt traps are not tested.
- CA2: done in `CONTRIBUTING.md` ("With `blt-loop`"): it says to take upstream's copy of the files of each issue closed upstream in the manual rebase and fix only the files Git names. The `Next:` line of the conflict stop keeps the design text.

## Checks run

- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --lib --test cli`, `cargo +1.89 test --locked`: all pass (above).
- `./target/debug/blt check`: clean.
- By hand, in a scratch directory (deleted): `merge(f, f, f)` of the awk merge returns each of the 110 issue files of this registry byte for byte.
- `blt-loop fingerprint` in the worktree is below.

## Disputed

- A13 text: the example in the architecture shows a relative path (`worktree ../Billet-b96`); the tool prints the path as Git lists it (absolute). The example says "for example".
- The conflict stop keeps the design words `the rebase of main on upstream/main stopped at a conflict in: FILES. Main is unchanged.` and `Next: rebase by hand ...`, although sync replays and does not run `git rebase` (A3). Contribute prints the same stop, as the design row says ("as in sync").
- Not verified: the site at 320 px, 760 px and 1280 px. No browser runs on this machine (the headless Chromium in the cache lacks system libraries). I checked the coordinates: nothing passes the viewBox (wide 1124 x 728, tall 400 x 1152), the dashed lines run in free columns, the labels at x 28 (tall) and x 900 end-anchored (wide) do not meet a node or a line. A person should look at the page.
- Not verified: `gh` against GitHub. Tests use a shim, so `gh pr list --head`, `gh pr create --repo ... --head OWNER:BRANCH` and `gh pr edit URL --body-file` are not run against the real `gh`. For a remote URL that is not a GitHub form (a local path), the tool passes the URL as `--repo` and the branch name alone as `--head`.
- `Gates:` run with `BLT_DIR` removed from their environment, in the temporary worktree.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b95
Branch: b95-send-issues-from-a-fork-with-blt-loop-contribute-and-sync
Fingerprint: HEAD f43c1c587ada7519d47c113e245e31926d109937 diff f6ae9ebd8e00 untracked e69de29bb2d1
