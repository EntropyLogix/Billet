# Audit: B95, round 02 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B95 --extra 2` printed `Code: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff ce5c95f9a0f1 untracked e69de29bb2d1)`. I read the work as `git diff f43c1c5` in `/config/workspace/Billet-b95` (no commits on the branch; 14 changed files, no untracked files). After the audit, `git status --short --ignored` shows the same 14 files and `target/` only.

## Findings

### 2-1 (P3) No test for the lock of a run that was killed

- Where: `loop/bin/loop:4753` (`fork_lock`, `kill -0 "$fl_pid"`); `tests/cli.rs:23385` (stale case of `loop_sync_with_nothing_new_changes_nothing`).
- Problem: D6 says a temporary worktree of a run that no longer runs is still removed. Since round 02, `fork_setup` writes `.pid` just after `mkdir`, so a killed run leaves `.git/blt-loop-fork/.pid` with a process id that does not run. The only stale test makes `.git/blt-loop-fork/work` with no `.pid`, so the `kill -0` check is never reached with a dead process. The mutant `kill -0 "$fl_pid" 2>/dev/null` -> `true` (every lock counts as running) passes `loop_sync_and_contribute_do_not_remove_the_worktree_of_a_run_that_goes_on` and `loop_sync_with_nothing_new_changes_nothing`. With this mistake, every later sync and contribute would stop with `... runs in this repository` after one killed run. The code now acts correctly: my probe (below) passes on the handoff code.
- Reproduce: in a copy of the worktree, change line 4753 to `if [ -n "$fl_pid" ] && true; then`; run `cargo test --locked --test cli -- --exact loop_sync_with_nothing_new_changes_nothing` and `... --exact loop_sync_and_contribute_do_not_remove_the_worktree_of_a_run_that_goes_on`: both pass. Probe test (copy only): `Fork::new`, add the worktree `.git/blt-loop-fork/work`, write `.git/blt-loop-fork/.pid` with the id of a process that has ended and `blt-loop sync`, run `sync`: it ends with `Next: none` and `.git/blt-loop-fork` is gone. With the mutant, the probe fails.
- Expected: a test with a `.pid` that names a process that does not run: sync (or contribute) removes the old worktree and goes on; the mutant above fails it.

### 2-2 (P3) No test for the stop when the gate worktree is gone

- Where: `loop/bin/loop:5374` (`fork_gates`: `[ -d "$FORK_WT" ] && : >"$FORK_TMP/passed" || refuse "the temporary worktree $FORK_WT is gone."`).
- Problem: D6 asks that contribute never prints `Gates: passed` when its gates did not run in their worktree; the handoff names this check as part of D6. No test reaches it: the mutant that removes `[ -d "$FORK_WT" ] &&` passes `loop_sync_and_contribute_do_not_remove_the_worktree_of_a_run_that_goes_on`, and no test in `tests/cli.rs` has the text `is gone`.
- Reproduce: `grep -n 'is gone' tests/cli.rs` (no line); in a copy, change line 5374 to `: >"$FORK_TMP/passed" ||` and run the test above: it passes.
- Expected: a test where the temporary worktree is not there when the gates start (for example, a step before the gates removes it): contribute stops with `blt-loop: the temporary worktree ... is gone.`, exit 2, nothing pushed, no `Gates: passed`; or the lead decides that the D6 test is enough and the check needs no test.

### 2-3 (P3) The handoff says test (a) catches the `--force` mutant; it does not

- Where: `review/round-02/handoff.md:42` (Disputed: "`--force` is caught by (a) and (b)").
- Problem: in (a) the stop comes before the push, so the push mode is not used. With `--force-with-lease="refs/heads/$BR:$fp_old"` -> `--force` at `loop/bin/loop:5400`, `loop_contribute_again_stops_for_a_commit_on_origin_that_it_did_not_push` passes; only `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run` fails (exit 0, not 2, `tests/cli.rs:24584`). D1's "Done when" holds (one test fails); only the claim is wrong.
- Reproduce: in a copy, make the change above and run the two tests with `--exact`.
- Expected: the handoff names only test (b) for the `--force` mutant.

## Verified claims

Gates, run by me in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (13 + 285 passed); `./target/debug/blt check` in the worktree and `blt check` in the main checkout: `registry is clean`. Not run: `cargo +1.89 test`. Added lines in `loop/bin/loop`, `loop/install.sh`, `src` and `tests` have no comments (grep of `^+` lines for `#` and `//`, only `#[...]` attributes).

Mutants, each in a copy of the worktree in a temporary directory (`loop/bin/loop` put back after each), each with only the tests of its point:

| Point | Mutant | Result |
| --- | --- | --- |
| D1 stop with no local branch | stop only when a local `contribute/KEY` exists | caught by (a) (`tests/cli.rs:24550`, the stop with no local branch: the run fails at the push with `stale info`) |
| D1 lease | `--force-with-lease=...` -> `--force` | caught by (b) only; (a) passes (2-3) |
| D1 lease from `ls-remote` with the stop kept | not made | the handoff's reason holds: `loop/bin/loop:5287` stops unless `FORK_REMOTE_OLD` equals the local tip, so both values are the same at `fork_push` |
| D2 | `false \|\|` at the note check (`loop/bin/loop:1778`) | caught |
| D3 | `later` returns `o`; returns `t` | each caught (one by each of the two tests) |
| D4 | `open/KEY.md` upstream counts as upstream | caught |
| D5 | remove `*.p12`; remove `.env.*`; check the old name of a rename | each caught |
| D6 lock | `mkdir` -> `mkdir -p` | caught (sync gets the A13 stop for the running worktree) |
| D6 lock | `fork_tmp_begin` also removes `.pid` | caught (sync exit 0, not 2) |
| D6 killed run | `kill -0` -> `true` | survives (2-1) |
| D6 gate worktree | remove `[ -d "$FORK_WT" ] &&` | survives (2-2) |
| D7 | no sort in `mergelines` | caught (`tests/cli.rs:24652`, notes out of time order) |
| D8 | `none) printf '%s' "$step"` | caught |

Previous decision, item by item:

- D1: code read at `loop/bin/loop:5277-5296` (stop before gates, after `ls-remote`), `5394-5415` (lease on the local tip, local branch put back on a failed push). Stop line and `Next:` equal Change 2 and V4 of the contract; the tests read them exactly (`tests/cli.rs:24515`, `24567`). `loop/README.md` "Work in a fork" says what is leased. Done.
- D2 to D5, D7, D8: tests at `tests/cli.rs:24431`, `24619`, `24666`, `24694`, `24712`, `24485` read; mutants above. Done.
- D6: code read at `loop/bin/loop:4726-4783`; `fork_clear` keeps `.pid` (the glob `*` does not match it); stop text and `Next:` as the decision. Test `tests/cli.rs:24767` read (pid of the running child, worktree kept, contribute then ends with `Gates: passed` and `Pushed:`). Probe: a dead pid is removed. Done, with 2-1 and 2-2 for tests.
- Q1 (site): the person's answer; not checked by me.

Past the handoff: `issue_merge` keeps continuation lines (`  summary: ...`) with their history line (`loop/bin/loop:4555-4566`), so the time sort does not move them; front matter of every issue in the registry is in the one-line form that `readside` reads (awk over `.blt/open` and `.blt/closed`).

## Not verified

- A race in `fork_lock`: between `mkdir` and `fork_mark` of one run, a second run finds no `.pid`, takes the lock as stale and removes it, so both runs go on. I did not reproduce it (the window is a few shell lines). A probe that stops a run between `mkdir` and `fork_mark` (for example a slow `loop_command_str`) and starts a second run then would confirm it.
- A process id used again by another process keeps the lock "running" until that process ends. Not probed.
- `cargo +1.89 test --locked`, the site at 320, 760 and 1280 px, and the real `gh` against GitHub: not run by me.
