# Audit: B129, round 33 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD `9a450cc`, diff `9722569f3659`,
untracked `34229cb3acd9`). Read as the diff since the stage 8 commit
`9a450cc` (QB), with the new files `src/loop/sync.rs`,
`src/loop/sync/merge.rs` and `tests/golden/loop/sync/**`.

## Findings

### lead-1 (P2) sync commits the new numbers when `git add` failed

- Kind: forced failure
- Where: `src/loop/sync.rs:966-992` (`renumber`: `git add` and `git commit`
  both run; only their results are joined)
- Problem: 1.5.0 runs `git add -- PATHS && git commit ... -- PATHS ||
  fork_stop ...`: when `git add` fails, it makes no commit. The port runs
  `git commit -- PATHS` also after a failed `git add`. A commit with
  paths takes the files from the work tree, so the commit is made, and then
  blt-loop says "the commit of the new numbers failed" and asks the person
  to commit files that are already committed. The handoff says this
  failure was not tested.
- Reproduce: probe in a temporary folder: upstream with B1; a fork with a
  local issue B2 in a commit; the owner adds B2 upstream; in the fork a
  `git` on `PATH` that exits 1 for `add -- ` and runs the real `git`
  for the rest; `blt-loop sync`. Rust: exit 2, the refusal above, and `git
  log -1` is `Renumber local issues after sync`, `git status` clean.
  `v1.5.0` script (same setup): exit 2, same refusal, no new commit,
  `git status` shows ` M .blt/open/KEY.md`.
- Expected: as in 1.5.0: after a failed `git add` no `git commit` runs;
  the changed issue files stay not committed; same stdout, refusal and
  exit code. A test with a `git` that fails only this `add` checks HEAD
  and `git status` for the shell and the hand-off.

### lead-2 (P3) a number with a leading zero is read as an integer

- Kind: forced failure (a hand-edited issue file)
- Where: `src/loop/sync.rs:137-147` (`number_of` parses to `u64`), and its
  use at `806-808`, `866`, `889`, `1418-1433`
- Problem: 1.5.0 takes the number as the text of the `number:` line
  (`awk ... print $2`) and compares it as text with the new number. The
  port parses it, so `number: 02` is the same as `2`. In the renumber step
  1.5.0 runs `blt update KEY --number 2`, which fails on this file, and
  refuses; the port prints `numbers: no change` and `Next: none`. The
  `Dropped:` line and the `B<old> (KEY) -> B<new>` line also print the
  parsed number, not the file text.
- Reproduce: probe: upstream with B1; fork with a local issue whose
  file says `number: 02` (blt warns that it skips this file), committed;
  `blt-loop sync`. Rust: exit 0, `numbers: no change`. `v1.5.0`:
  `blt: ...: field number must be a positive integer; got "02"`, then
  `blt-loop: blt update KEY --number 2 failed.` and its `Next:` line, exit
  2.
- Expected: the number text of the file is used and printed as in 1.5.0
  (compare as text, `used` list as text); a test with a leading-zero
  number gives the 1.5.0 result.

### lead-3 (P1) CI of the stage 8 commit is red on Windows

- Kind: normal use (Windows)
- Where: CI run 48934295163 on `9a450cc` (navigator note of 2026-12-12
  05:18:36): ubuntu and macOS pass, `check (windows-latest)` fails in
  `loop_goldens`. Code: `fs::canonicalize` results given to Git, for
  example `src/loop/archive.rs:1414`, the `GIT_INDEX_FILE` of
  `src/loop/close.rs:1058`; and the main checkout path compared with the
  registry path in the close registry check.
- Problem: 13 Windows golden cases fail against Rust:
  `archive/lifecycle`, `archive/no-summary-final-lf`, `close/branch`,
  `close/branch-empty`, `close/branch-gates`, `close/conflict`,
  `close/gitlink`, `close/main`, `close/main-empty`, `close/main-gates`,
  `close/mismatch`, `close/refusals`, `close/registry`. The log shows two
  causes:
  1. A verbatim path (`\\?\C:\...`) goes to Git: `fatal: could not open
     '\\?\C:\...\.blt\docs\500000000e\old.md' for reading` (archive) and
     `fatal: Unable to create '\\?\C:\...\.git\worktrees\code\loop-close-index.5888.lock':
     Invalid argument` (close branch forms).
  2. Long and short (8.3) names of one folder are not the same path:
     `the registry C:/Users/runneradmin/.../work/.blt ... is not in the
     repository of the main checkout C:/Users/RUNNER~1/.../work`
     (`close/main`, `main-empty`, `main-gates`).
  The CI proof of D1 of round 29 is therefore still open.
- Reproduce: `gh run view 48934295163 --log-failed` (read in this audit).
- Expected: all goldens pass on Windows CI. No path that blt-loop gives
  to Git (argument, `-C`, `GIT_INDEX_FILE`) or prints is in verbatim
  form, and the two spellings of one folder compare as the same folder.

### lead-4 (P3) No test for a conflict on an issue file not open upstream

- Kind: normal use
- Where: `src/loop/sync.rs:1206-1219` (`resolve`: only a key open upstream
  goes to `merge_issue`; any other unmerged file is named as it is)
- Problem: mutant M5 (send every issue key to `merge_issue`) passes all
  tests. The case is reachable: a closed issue file that the fork changes
  and upstream removes. Probe: Rust and `v1.5.0` both refuse `the rebase of
  main on upstream/main stopped at a conflict in: .blt/closed/KEY.md. Main
  is unchanged.` Under M5 the message names `.blt/open/KEY.md`.
- Reproduce: in a copy, change `Some(key) if
  self.up.open.contains_key(&key) =>` to `Some(key) if !key.is_empty()
  =>`; `cargo test --locked -q --test cli sync` and `--test loop_golden
  loop_goldens` pass.
- Expected: a golden recorded from `v1.5.0` (or a CLI test for shell and
  hand-off) where the fork changes a closed issue file that upstream
  removed; it checks the refusal and that main is unchanged; M5 fails it.

### lead-5 (P2) No test that the replay map keeps its earlier lines

- Kind: normal use
- Where: `src/loop/sync.rs:1439-1460` (`save_map`)
- Problem: mutant M7 (write only the new lines, drop the lines of earlier
  runs) passes all tests. 1.5.0 appends (`cat "$FORK_REPLAY_MAP"` then the
  new lines). `contribute` follows the map from the commit named in the
  issue note to the commit on main; after a second sync that replays it
  again, the first line is needed. The goldens and CLI tests check the map
  only after one replay.
- Reproduce: in a copy, change `Ok(prior) =>
  content.extend_from_slice(&prior),` to `Ok(_prior) => {}`; the sync CLI
  tests and all goldens pass.
- Expected: a test with two syncs that each replay the same local commit
  checks the full map after the second run (both lines, in order) and,
  better, that shell `contribute` then finds the pick; M7 fails it.

## Verified claims

Gates (run by me in the worktree, exit codes read once):

- `cargo fmt --check`: 0. `cargo clippy --locked -q --all-targets -- -D
  warnings`: 0. The same with `--target x86_64-pc-windows-msvc`: 0.
- `cargo test --locked -q`: 0; 13 + 23 + 473 + 26 tests passed (535).
- `cargo +1.89 test --locked -q`: 0; the same 535 tests passed.

Handoff claims:

- D1 reference: in a scratch copy (clone of the repository at `9a450cc`
  plus the worktree files) I ran `BLT_LOOP_GOLDEN=record
  BLT_LOOP_GOLDEN_RECORD_PREFIX=sync/ cargo test --locked -q --test
  loop_golden loop_goldens -- --exact`: exit 0, and `diff -r` of
  `tests/golden/loop/sync` against the worktree is empty. All 12 recipes
  say `"source": "recorded"`; no `written` case.
- Commit tokens: the 12 `expected.json` files have named tokens
  (`<commit:up1>`, `<commit:base>`, `<commit:renum>`, `<commit:newmain>`,
  ...) and no 40-hex id.
- Hand-off: `loop/bin/loop:11296` takes `sync` out of the shell list, so
  only `sync` goes to Rust; `src/loop/main.rs` routes `sync` to
  `sync::run`.
- Git options: I read `src/loop/sync.rs` against `v1.5.0:loop/bin/loop`
  lines 9087-9664. Same forms: `worktree list --porcelain`, `ls-remote
  --symref upstream HEAD`, `fetch -q upstream +refs/heads/MB:UPREF`,
  `rev-list --reverse --no-merges --cherry-pick --right-only`,
  `cherry-pick -n`, `commit -q --no-verify -C`, `diff-tree -r
  --no-renames --name-only -z`, `read-tree`, `update-index --index-info`,
  `write-tree`, `commit-tree -p -m filtered`, `reset -q --hard`, `archive
  UPREF -- REG`. The one order difference is lead-1.
- `issue_merge`: I compared `src/loop/sync/merge.rs` with the awk program
  of `v1.5.0` lines 8942-9086 point by point: front matter read (last
  value of a repeated key, first-seen order theirs then ours), last `##
  History` and first `## Notes` after it, entry joining, three-way rule,
  `updated_at` later value with `null`, body rule, dedup and insertion
  sort on bytes 3-25, output blank lines. No difference found.
- The named tests exist (`tests/cli.rs:30640`, `30687`, `30734`, `30835`,
  `30948`, `31132`, `31170`, `31226`, `31286`, `31314`, `31358`, `31396`)
  and pass in the full run.

First-round cases (QA) for the stage 9 code:

- Files: checked by a probe. An existing replay map with mode 000: Rust
  and `v1.5.0` both refuse `cannot save the replayed commits of main.` with
  the same `Next:`, main unchanged (1.5.0 adds `cat: ... Permission
  denied`, E1). A file at `.git/blt-loop-fork`: both remove it and sync
  with the same output. An issue file with a bad number: lead-2.
- A tool failing in the middle: checked by a probe (lead-1); the other
  steps are in the dev's fault tests, which pass.
- Parallel work: not used here, because a live lock of shell `contribute`
  and of a second run is in `tests/cli.rs:30835` and `31226`, which pass;
  changes on main stop at the dirty-main and session checks (goldens
  `sync/checks`).
- The repository: a registry below the Git top is `sync/sub` (passes).
  Submodules, renames and long histories: not used here, because sync
  hands them to Git with the 1.5.0 options (`--no-renames`, `cherry-pick`)
  and reads only the registry tree.
- The system: Windows is lead-3 (CI log). `src/loop/sync.rs:1626` also
  makes the lock folder path with `fs::canonicalize` and gives it to Git
  (`worktree add`, `GIT_INDEX_FILE` of the filter step); see "Not
  verified". Case-insensitive file systems: not used here, because no new
  name comparison of files is in this stage except Git's.
- Started again or stopped: `loop_sync_ends_on_term_and_the_next_run_works`
  and the retry parts of the fault tests pass.

Mutants (in the scratch copy; each runs `cargo test --locked -q --test
cli sync` and `--test loop_golden loop_goldens`):

| Mutant | Point | Result |
| --- | --- | --- |
| M1 `later` gives always ours (`merge.rs:106`) | `updated_at` choice | caught: `loop_sync_merges_notes_in_time_order_and_keeps_the_fork_s_later_update_time`, `sync/issue-merge` |
| M2 filter drops the delete line of a path not in the parent (`sync.rs:1052`) | dropped files of closed issues | caught: `loop_sync_keeps_the_files_of_the_other_issue_in_a_shared_commit`, `sync/replay-many` and one more CLI test |
| M3 a live lock is taken as dead (`sync.rs:313`) | lock | caught: `loop_sync_and_contribute_do_not_remove_the_worktree_of_a_run_that_goes_on` |
| M4 `contribute/*` branches not left out (`sync.rs:690`) | work left on main | caught: 4 CLI tests |
| M5 every unmerged issue file goes to the issue merge, not only one open upstream (`sync.rs:1209`) | conflict report | **not caught**: lead-4 |
| M6 each dropped key counts 1 (`sync.rs:1354`) | `Dropped:` count | caught: `loop_sync_after_a_merged_contribution_ends_with_one_copy` |
| M7 the saved map drops the earlier lines (`sync.rs:1448`) | replay map | **not caught**: lead-5 |
| M8 closed upstream issues do not raise the upstream maximum (`sync.rs:769`) | numbers | caught: `loop_sync_keeps_the_files_of_the_other_issue_in_a_shared_commit` |
| M9 the old number stays in the used list (`sync.rs:926`) | numbers that wait | caught: `sync/numbers` |
| M10 no dirty-main check (`sync.rs:569`) | checks | caught: `sync/checks` and 2 CLI tests |

Points without an own mutant: the renumber commit (lead-1 shows the
missing test), the number text (lead-2), signals (the handoff's TERM
mutant and its test pass), fetch and `ls-remote` refusals (goldens
`sync/checks-remote` compare the full text).

The handoff's own 11 mutants were not run again.

## Not verified

- Sync on Windows and macOS: no CI run of this round (no push, note of
  2026-12-11 05:08:03). `common_of` (`src/loop/sync.rs:1626`) gives a
  verbatim path on Windows, and it goes to `git worktree add` and to
  `GIT_INDEX_FILE` of the filter step, the same pattern as cause 1 of
  lead-3. The Windows run of `sync/*` after the stage 9 commit confirms or
  clears it.
- Symlinks in the upstream registry archive (named in the handoff):
  not probed.
