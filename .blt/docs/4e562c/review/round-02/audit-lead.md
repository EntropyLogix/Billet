# Audit: B95, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B95` printed `Code: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff ce5c95f9a0f1 untracked e69de29bb2d1)`, and `blt-loop status B95` printed the same after the audit. I read the work as `git diff f43c1c5` in `/config/workspace/Billet-b95` (14 changed files, no untracked files; `git status --short` gives the same 14 files after the audit). The local `main` is now at `347f981`, four commits after the base: the branch needs `git rebase main` before the merge.

## Findings

### lead-1 (P3) No test reads the local `contribute/KEY` after a failed push that had a new tip

- Where: `loop/bin/loop:5403-5408` (`fork_push`: after a failed push, `git branch -f "$BR" "$fp_old"`); `tests/cli.rs:24567` (`loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run`, line `assert_eq!(fork_git(&f.fork, &["rev-parse", &branch]), pushed)`).
- Problem: Change 2 says that on a stop the local `contribute/KEY` is as before, and the handoff gives test (b) as evidence ("local `contribute/KEY` unchanged"). In test (b), upstream does not move between the two runs, so the rebuilt tip is the same commit as the pushed tip, and the assertion cannot fail. The mutant that does not put the local branch back (line 5405 `git -C "$MAIN" branch -f "$BR" "$fp_old"` -> `:`) passes test (b). With this mistake, a failed push leaves the local `contribute/KEY` on a tip that `origin` does not have, so the lease of the next run is wrong.
- Reproduce: in a copy of the worktree (temporary directory), change line 5405 as above and run `cargo test --locked --test cli -- --exact loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run`: `1 passed`.
- Expected: a test where the push of a rerun fails and the rebuilt tip is not the pushed tip (for example upstream moved before the rerun): exit 2, `git push to origin failed:`, and the local `contribute/KEY` is still the tip of the first push; the mutant above fails it.

## Verified claims

Gates, run by me in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (13 + 285 passed); `cargo +1.89 test --locked` exit 0 (13 + 285 passed, own target directory); `blt check` in the main checkout and `./target/debug/blt check` in the worktree: `registry is clean`.

Mutants, each in a copy of the worktree in `tmp/` of the main checkout (own `CARGO_TARGET_DIR`; `loop/bin/loop` put back and compared with `cmp` after each), each with only the tests of its point:

| Point | Mutant | Tests | Result |
| --- | --- | --- | --- |
| D6 killed run (2-1) | `kill -0 "$fl_pid" 2>/dev/null` -> `true` (`loop/bin/loop:4753`) | `loop_sync_with_nothing_new_changes_nothing`, `loop_sync_and_contribute_do_not_remove_the_worktree_of_a_run_that_goes_on` | both pass: survives (2-1 confirmed) |
| D6 gate worktree (2-2) | remove `[ -d "$FORK_WT" ] &&` (`5374`) | `loop_sync_and_contribute_do_not_remove_the_worktree_of_a_run_that_goes_on` | passes: survives (2-2 confirmed) |
| D1 lease (2-3) | `--force-with-lease="refs/heads/$BR:$fp_old"` -> `--force` (`5400`) | (a) `loop_contribute_again_stops_for_a_commit_on_origin_that_it_did_not_push`, (b) `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run` | (a) passes, (b) fails: caught by (b) only (2-3 confirmed) |
| Change 2, local branch on a stop | put-back after a failed push -> `:` (`5405`) | (b) | passes: survives (lead-1) |

Points without my own mutant: D2, D3, D4, D5, D7, D8 and the D6 lock (`mkdir -p`, `.pid` removed): report 2 ran these mutants and each was caught; I read the tests it names and did not run them again. The D1 mutant "lease from `ls-remote` with the stop kept": not made, as the handoff and report 2 say: `loop/bin/loop:5287` stops unless `FORK_REMOTE_OLD` equals the local tip, so both values are the same at `fork_push` (code read).

Previous decision (`review/round-01/decision.md`), item by item:

- D1: code read at `loop/bin/loop:5277-5296` (stop before the gates) and `5394-5415` (lease on the local tip). Stop text and `Next:` equal Change 2 and V4. Done; lead-1 and 2-3 for its tests and claims.
- D2 to D5, D7, D8: done (report 2's mutants; tests read).
- D6: code read at `loop/bin/loop:4726-4783` and `5370-5392`. Done; 2-1 for a test. On 2-2: each gate runs as `cd "$FORK_WT" && ...` (`5383`), so with the worktree gone a gate fails and contribute stops with `the gates fail`; `Gates: passed` cannot print without a run when the template has gates.

Contract notes: CA1 and CA2 are `done` in `Contract notes` of the handoff. CA1: `loop/bin/loop:4852` prints `worktree PATH (detached)` (test text at `tests/cli.rs:23805`); a stale temporary worktree is removed by `fork_lock`, a running one gives the D6 stop. CA2: `CONTRIBUTING.md`, "With `blt-loop`". No finding.

Probe (lock race of report 2's "Not verified"): `fork_clear`, `fork_cleanup`, `fork_mark` and `fork_lock` copied from `loop/bin/loop` into a script with stub `refuse` and `fork_again`; 60 runs started at the same time on one repository, five times: each time only one run got the lock. The race was not reproduced.

## Not verified

- The lock race between `mkdir` and `fork_mark`, and a second window: the second `fork_mark` in `fork_contribute` (after sync) writes `.pid` again with `>`, so for a moment `.pid` is empty while the run goes on, and another run would take the lock as stale and remove the running worktree. Neither was reproduced (probe above). A probe that makes `fork_mark` slow between the truncate and the write would confirm it.
- A process id used again by another process (lock seen as running): not probed.
- The site at 320, 760 and 1280 px: the person's answer Q1 A in `questions/09-lead.md`; not checked by me. The real `gh` against GitHub: not run.
