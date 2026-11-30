# Audit: B36, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line from crew: matches the handoff (HEAD 9ac7d2efce547ed5e372ecb53866711ed2b530d0 diff 16efe1799444 untracked 6df743cbdc22). Audited in `/config/workspace/Billet-b36`, branch `b36-crew-mode`.

Gates, run by me in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked`: lib 11 passed, cli 110 passed, 0 failed.

## Findings

### lead-1 (P2) No test protects the base branch when crew starts outside the main checkout

- Where: `crew/bin/crew` `make_worktree` (`git worktree add -b "$NEW_BRANCH" "$NEW_WORKTREE" "$MAIN_BRANCH"`); `tests/cli.rs` `crew_project_mode_worktree_makes_and_keeps_the_issue_worktree` (starts crew only in `main/sub`).
- Problem: contract point 2 says the worktree is made "from the branch checked out in the main checkout". The test starts crew inside the main checkout, so "the branch where crew is started" and "the branch of the main checkout" are the same there. Mutant M6b (base = `HEAD` of the directory where crew was started) survives the whole suite. The product code is correct today: my probe started `blt-crew dev B3` in a linked worktree on branch `side` (one commit ahead of `main`), and the new `Proj-b3` was at the tip of `main`, and the line said "made by crew from main".
- Reproduce: in a copy, replace `"$MAIN_BRANCH"` in `make_worktree` with `"$(git -C "$here" rev-parse HEAD)"`, run `cargo test --locked`: 0 failed.
- Expected: a test starts `blt-crew dev ID` in worktree mode from a linked worktree whose branch differs from the main checkout's branch, and asserts that the new worktree's HEAD is the tip of the main checkout's branch and the line names that branch. Mutant M6b fails it.

### lead-2 (P3) A failed `git worktree add` leaves the issue claimed and crew's own branch behind

- Where: `crew/bin/crew` `role_dev` (claim before `make_worktree`), `plan_worktree` (checks only `-e`/`-L` of the path and the branch ref), `make_worktree`.
- Problem: the handoff says "a refusal leaves the issue open and creates no handoff". That is true for every refusal in `plan_worktree`, but not when `git worktree add` itself fails. A path that git still registers as a worktree, but that is gone from disk, passes `plan_worktree`. Then crew claims the issue, `git worktree add -b` creates the branch and fails on the path. The issue stays `claimed` with no handoff, and the branch crew just made blocks the next run: `blt-crew dev` then refuses because "the branch b2-second-one already exists".
- Reproduce (probe, run by me): project in worktree mode; `blt add "Second one"`; `git worktree add -q -b other ../Proj-b2 main && rm -rf ../Proj-b2`; `blt-crew dev B2` → exit 2, `fatal: ... is a missing but already registered worktree`; `blt show B2` → `status: claimed`; `git branch --list 'b2*'` → `b2-second-one`; `blt-crew dev B2` again → refuses because of that branch.
- Expected: crew refuses before it claims or makes anything when the planned path is registered as a worktree in git (and names it, like the other "already exists" cases), so the issue stays open and no branch is left. A test covers that case.

### lead-3 (P3) The dev role text says crew made the worktree when it did not

- Where: `crew/roles/dev.md`, "While you work", first point: "When the line `Crew mode:` says `worktree`, crew made this worktree and its branch for {{ID}}; do not make another one."
- Problem: the `Crew mode:` line shows the project's mode now, not how the issue started. An issue started in checkout mode and kept after the mode changed to worktree prints `Crew mode: worktree (.blt/config.json)` and `Worktree: <main checkout> (branch main)` (the case of `crew_project_mode_change_keeps_an_issue_in_progress`, first part, and `role_dev`: `mode_line` prints `PROJECT_MODE` for every `PLACE`). The text then tells the developer that crew made a worktree and a branch for the issue, while the code is on `main` in the main checkout.
- Reproduce: read `crew/roles/dev.md` together with `role_dev` (`mode_line`, `case $PLACE in kept)`), or run the first part of `crew_project_mode_change_keeps_an_issue_in_progress` and read the full output.
- Expected: the role text says what is true in every case, for example by referring to the `Worktree:` line ("made by crew") and not to the `Crew mode:` line. The developer must not make another worktree in any case where a worktree is recorded.

### lead-4 (P3) No test checks the README and SPEC text about the `crew` key

- Where: `README.md` ("Issue numbers"), `SPEC.md` (config.json paragraph).
- Problem: mutant M19 (README "may also hold a `crew` object" → "an object") survives. Contract point 8 asks these documents to be updated; I checked them by reading, and they say what the code does.
- Reproduce: change the sentence in a copy, run `cargo test --locked`: 0 failed.
- Expected: none beyond the current text; see the decision for the verdict on this point.

## Verified claims

Mutants were run in a copy of the worktree in a temporary directory, with the full `cargo test --locked` each time; the copy is deleted.

| Contract point | Claim / mutant | Result |
| --- | --- | --- |
| 1 | M1 core accepts any top-level key | killed: `config_accepts_a_crew_object_and_no_other_key` |
| 1 | M2 core accepts `crew` that is not an object | killed: same test |
| 1 | M3 crew reports only the first problem | killed: `crew_project_mode_refuses_an_invalid_section_with_every_problem` |
| 1 | M4 no unknown-key check in crew | killed: same test |
| 1 | M5 missing `mode` is not a problem | killed: same test |
| 1 | M12c invalid section works as unset | killed: same test |
| 1 | Probe: `blt list` accepts `{"crew":{}}` and `{"crew":{"mode":"zzz","x":1}}`; refuses `crew: []`, `crew: null` ("crew must be a JSON object") and key `other` ("unknown key"); `blt check` passes with an invalid crew section | as claimed |
| 2 | M6 base is a constant `main` | killed: `crew_project_mode_worktree_makes_and_keeps_the_issue_worktree` |
| 2 | M6b base is HEAD where crew was started | survived: lead-1 |
| 2 | M7 ID not lower case | killed (3 tests) |
| 2 | M10 slug not lower case | killed (3 tests) |
| 2 | M8 no path check | killed: `crew_project_mode_refuses_an_existing_path_or_branch` |
| 2 | M9 no branch check | killed: same test |
| 2 | M16 claim before the mode and place checks | killed: invalid-section and existing-path tests (issue must stay open) |
| 2 | M13 kept place read only from the current round | killed: worktree test, round 02 |
| 2 | Probe: title "Żółć" gives an empty slug and branch `b1`; worktree mode outside git refuses and leaves the issue open | works; branch `b1` is valid |
| 3 | M11 checkout records the registry root, not where crew started | killed (closer tests) |
| 3 | M11b checkout mode acts as worktree | killed (2 tests) |
| 4 | M12 no "not set" line | killed (3 tests) |
| 4 | M12b no section acts as worktree | killed (many tests) |
| 5 | M13b recorded place kept only in worktree mode | killed: `crew_follows_blt_dir`, `crew_linked_worktree`, mode-change test |
| 5 | M13c recorded place ignored | killed (4 tests) |
| 5 | M20 missing recorded worktree not refused | killed: mode-change test |
| 6 | M14 closer always uses `closer-main.md` | killed (6 closer tests) |
| 6 | Probe: worktree made by crew mode (`Proj-b1`, branch `b1`), handoff fingerprint, review, accepted decision, `blt-crew close B1` | prints "Mode: the code is on its own branch: rebase, merge, and removal" and `# Steps: code on its own branch` |
| 7 | M15 `blt-crew config` does not show the mode | killed: `crew_config_role` |
| 7 | M15b config.md without "only after the person confirms" | killed: `crew_config_role` |
| 8 | M17 SKILL.md lists no `config` | killed: `crew_shows_people_only_the_usage_forms` |
| 8 | M19 README text | survived: lead-4 |
| — | M18 crew reads `$ROOT/.blt/config.json` instead of `$BLT_DIR/config.json` | survived, but equivalent: probe shows `blt` requires BLT_DIR to name a `.blt` directory, and crew sets ROOT to its parent, so both paths are the same file. Not a finding. |

Docs read: SPEC.md, README.md, crew/README.md ("Worktrees", "Layout"), crew/SKILL.md, crew/roles/dev.md, crew/roles/config.md match the code, except lead-3. No comments were added in code (AGENTS.md).

## Not verified

- The three decisions that the handoff says the person made in the developer session (minimal `blt-crew config`; only the ID is lower case in the path; the recorded worktree wins in both modes). Nothing in the registry records them, and the issue description still says "both lower case" for the path. Confirmed only by the person.
- `cargo +1.89 test --locked` (MSRV): I did not run it. The Rust change uses `Option::is_some_and` and `matches!`, both older than 1.89; running the command would confirm.
