# Audit: B95, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B95` printed `Code: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff f6ae9ebd8e00 untracked e69de29bb2d1)`. The work is not committed: HEAD of `/config/workspace/Billet-b95` is `main` (f43c1c5), and the change is in its working tree (14 files). I read it as `git diff` against HEAD. After my audit, `blt-loop fingerprint` in the worktree printed the same line.

## Findings

### lead-1 (P3) No test puts the merged notes in time order

- Where: `loop/bin/loop:4596` (`mergelines`, the sort); `tests/cli.rs:23529` (`loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream`) and `loop_sync_merges_each_commit_of_an_issue_open_upstream`.
- Problem: A4 and Change 1 say `## History` and `## Notes` are "in time order". In both tests, every upstream line is later than every fork line, so the lines are in order with no sort. A mutant with no sort survives. The code itself is right: a probe of `issue_merge` (copied from `loop/bin/loop:4509-4652`) with fork notes at 09:00 and 11:00 and an owner's note at 10:00 printed 09:00, 10:00, 11:00.
- Reproduce: in a copy of the worktree (own target directory), change line 4596 `while (j >= 1 && ...` to `while (0 && ...`. Run `cargo test --locked --test cli loop_sync_takes_the_owner` and `loop_sync_merges_each_commit`: both pass.
- Expected: a sync test where an upstream note is between two fork notes in time; after sync the file has the three notes in time order.

### lead-2 (P3) No test marks a renamed-to file as a secret

- Where: `loop/bin/loop:5324` (`fork_files`); `tests/cli.rs:24094` (`loop_contribute_lists_the_files_and_stops_for_secrets`).
- Problem: A10 says a secret-like file is "an added, changed or renamed-to file". The test has only added files. A mutant that checks the old name of a rename (`fork_secret "$ff_one"`) survives. By reading, the code checks the new name, which is right.
- Reproduce: in a copy, change line 5324 to `fork_secret "$ff_one"`. Run `cargo test --locked --test cli loop_contribute_lists_the_files`: 1 passed.
- Expected: the test renames a file to a secret-like name (for example `config.txt` -> `config.pem`). The `Files:` line is `R config.txt -> config.pem (looks like a secret)`, and contribute stops without `--force`.

### lead-3 (P3) No test for the closer's `Next:` line with `upstream` when the archive step is not offered

- Where: `loop/bin/loop:1810` (`finish_next`, case `none`); `tests/cli.rs:22995` (`loop_closer_names_contribute_only_with_an_upstream_remote`).
- Problem: design section 3 gives two texts with `upstream`: with the archive step, and `Next: optional: blt-loop contribute B97 (a pull request to upstream)` when the archive step is not offered. The test checks only the first. A mutant that prints the old step (`none`) in the second case survives. By reading, the code prints the design's text.
- Reproduce: in a copy, change line 1810 to `none) printf "%s" "$step" ;;`. Run `cargo test --locked --test cli loop_closer_names_contribute`: 1 passed.
- Expected: the test also finishes an issue with `upstream` where the archive step is not offered, and reads `Next: optional: blt-loop contribute ID (a pull request to upstream)`.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b95`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q`: 13 + 276 passed; `./target/debug/blt check`: `registry is clean`, exit 0.

Contract notes:

- CA1: in the handoff as done. `worktree PATH (detached)`: code `loop/bin/loop:4824`, and a mutant that drops it is caught (below). A temporary worktree of an earlier run is removed at the start (`fork_setup`, `fork_cleanup`); this also removes the worktree of a run that is still going (finding 2-7 of report 2).
- CA2: in the handoff as done. `CONTRIBUTING.md`, "With `blt-loop`", says to take upstream's copy of the files of each issue closed upstream in the manual rebase and fix only the files that Git names (read in the diff).

Points with mutants (each in a copy in a temporary directory, with its own target directory, only the tests for that point):

| Point | Mutant | Result |
| --- | --- | --- |
| contribute stops for an issue that is not closed (control) | stop removed | caught |
| A4: notes in time order | no sort | survived (lead-1) |
| A13: detached worktree listed | line removed | caught |
| A5 closer: commits oldest first | no `--reverse` | caught |
| A10: renamed-to file | old name checked | survived (lead-2) |
| D8 / design 3: `Next:` with `upstream`, no archive step | old step printed | survived (lead-3) |
| A4: both sides changed the body: stop | take upstream's body | caught |
| Change 2: `Close` commit removes `.blt/open/KEY.md` | `git rm` skipped | caught |
| Change 2 last item: no temporary worktree after a stop | EXIT trap removed | caught |
| design 1: `origin` the same as `upstream` stops | stop removed | caught |

Points without mutants, and why: texts (usage, `loop/SKILL.md`, `loop/README.md` row 9 and "Work in a fork", README, SPEC, CONTRIBUTING, `install.sh`): read in the diff against design sections 3, 5, 6 and A14; they match, and they are in Basic English. Report 2 made mutants for A3, A6, A5 stops, A1 filters, A13 branches, A8, A11, A14, D6 and `blt check`; I did not repeat them.

## Not verified

- The site at 320 px, 760 px and 1280 px (as report 2, 2-3): no browser runs on this machine. A person who opens `site/index.html` at the three widths would confirm it.
- The real `gh` against GitHub (only the shim runs in tests).
