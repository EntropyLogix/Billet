# Handoff: B70, round 01

## Summary

Step 3 of the closer (`loop/roles/closer-branch.md`) now runs the gates only when main changed files outside `.blt` since the base on which the gates last passed (first the audited base). A `git merge --ff-only` that fails because main moved is not a stop: the closer does step 2 and step 3 again, keeps GATED, and stops after 3 failed merges. The stop rule in `loop/roles/closer.md` lets a step name a failure that is not a stop. `loop/README.md` says the same. `loop/bin/loop` did not change: it renders the role text and its step detection is the same.

## Changes

- `loop/roles/closer-branch.md`: new step 3 (GATED, NEW, the `git diff` rule, merge again when main moved, stop after 3 failed merges). Step 3 still has one `cd` command (the merge), as the test parser needs.
- `loop/roles/closer.md`: stop rule: "stop at once, unless the step says that this failure is not a stop".
- `loop/README.md`: Role details of the closer: the gate rule, the merge again, the limit of 3; the list of stops leaves out the moved branch.
- `tests/cli.rs`: `Closer::shell` (taken out of `run_step`), `Closer::gate_files` (runs the printed `git diff` command with GATED and NEW put in), new prose rules in `loop_closer`, new test `loop_closer_merges_again_when_main_moves`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Commit on main with only `.blt` files during the gates: no stop, gates do not run again | `tests/cli.rs:11679` (`moved(&c.other_file)`: a registry commit on main, the printed merge fails, `git merge-base --is-ancestor main HEAD` fails, rebase again) and `tests/cli.rs:11680-11684` (printed `git diff` prints nothing); the checks of the failed merge are in `moved`, `tests/cli.rs:11667-11677` |
| Commit on main that changes code during the gates: rebase and gates again | `tests/cli.rs:11686-11692` (`code2.txt` committed on main, merge fails, rebase, printed `git diff` prints `code2.txt`); then the merge and steps 4-7 pass and the issue is closed, `tests/cli.rs:11694-11706` |
| Rule text: gate rule, merge again, stop after 3 failed merges, stop rule exception | `tests/cli.rs:11473-11482` (prose rules in `loop_closer`) |
| First rebase onto a base with a code change runs the gates | `tests/cli.rs:11523-11527` (`gate_files(&out, &base)` is `other.txt`) |
| Closer stops after 3 failed merges | Rule text only, `tests/cli.rs:11482`. Not verified as behavior: the count is done by the agent that runs the steps; `loop/bin/loop` has no state for it |
| A rebase conflict and a failed gate still stop at once | Text unchanged in step 2 and in step 3 ("If a gate fails, stop."); asserted at `tests/cli.rs:11473` and `tests/cli.rs:11480` |
| Gates from the README | `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 |

## Checks run

- `cargo fmt --check` → exit 0
- `cargo clippy --locked -q --all-targets -- -D warnings` → exit 0
- `cargo test --locked -q` → exit 0 (lib 11, cli 167 passed)
- `cargo test -q --test cli loop_closer` → 30 passed

## Disputed

- The contract gives `git diff --name-only GATED NEW -- . ':(exclude).blt'`. The step uses `':(glob,exclude)**/.blt/**'`, the same pathspec as step 1, so a registry in a subdirectory (BLT_DIR, `main/sub`) is also left out. It also leaves out a top-level `.blt`: the test commits `.blt/open/<key>.md` and the diff prints nothing (`tests/cli.rs:11679-11684`).
- After a stopped closer is started again, GATED starts again at the audited base, so the gates can run once more. This is safe; the contract does not ask to keep GATED between sessions.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b70
Branch: b70-let-the-closer-rebase-again-when-main-moves-during-the-merge
Fingerprint: HEAD 4e5fee296bd7b59b519337bdc69d37e6c52cd081 diff 18ff3895ae44 untracked e69de29bb2d1
