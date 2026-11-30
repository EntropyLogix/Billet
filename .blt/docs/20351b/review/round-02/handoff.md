# Handoff: B36, round 02

## Summary

Fixes for the four items of the round 01 decision. D1: a new test shows that crew makes the new worktree from the branch of the main checkout, also when crew starts in a linked worktree that is ahead of it. D2: `plan_worktree` refuses, before the claim, a planned path that git still registers as a worktree after its directory is gone. D3: the dev role text no longer says that crew made the worktree just because the mode is `worktree`. D4: crew recorded `../Billet-b36` for round 02, and the gates pass. No product code changed for D1, as the decision says.

## Changes

- `crew/bin/crew` `plan_worktree` (D2): when the planned path is not on disk, crew looks for the line `worktree <path>` in `git worktree list --porcelain`. If git registers it, crew refuses: it names the path, says it does not reuse or remove it, and the `Next:` line tells a person to run `git worktree prune` in the main checkout. This runs in `place_code`, before `blt claim`, so nothing is claimed or made.
- `crew/roles/dev.md` "While you work", first point (D3): the sentence tied to `Crew mode:` is gone. Now: "Do not make another worktree or branch for {{ID}}. When the `Worktree:` line says "made by crew", crew made that worktree and its branch for {{ID}} in this run."
- `crew/README.md` "Worktrees": the refusal list also names a path that git still registers after its directory is gone, and `git worktree prune`.
- `tests/cli.rs`: two new tests, `crew_project_mode_worktree_starts_from_the_main_checkout_branch` (D1) and `crew_project_mode_refuses_a_path_git_still_registers` (D2); three new assertions in `crew_project_mode_change_keeps_an_issue_in_progress` (D3).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `crew_project_mode_worktree_starts_from_the_main_checkout_branch` tests/cli.rs:8976. The linked worktree `Side` on branch `side` has a commit that `main` does not have (:8995). `blt-crew dev B1` is started in `Side`. The `Worktree:` line says "made by crew from main" (:9001), and the HEAD of the new worktree is the tip of `main` (:9007). Mutant run by me: in `make_worktree`, `"$MAIN_BRANCH"` replaced with `"$(git -C "$here" rev-parse HEAD)"`; `cargo test --locked --test cli crew_project_mode` gave 6 passed, 1 failed (this test). The script was then restored. |
| D2 | `crew_project_mode_refuses_a_path_git_still_registers` tests/cli.rs:9016. Setup: `git worktree add -q -b other ../Proj-b1 main`, then the directory is removed. `blt-crew dev B1` refuses with exit 2 (via `crew_refused`, which asserts code 2) and names the path and `git worktree prune` (:9039); the issue is still `open` (:9044); `.blt/docs/<key>` does not exist (:9045); there is no branch `b1-*` (:9047). After `git worktree prune`, `blt-crew dev B1` makes `../Proj-b1` on `b1-stale` (:9056), and the issue is `claimed` (:9061). Mutant run by me: the new `elif` in `plan_worktree` removed; the same command gave 6 passed, 1 failed (this test). Restored. |
| D3 | `crew_project_mode_change_keeps_an_issue_in_progress` tests/cli.rs:9161, first part (checkout → worktree, code in the main checkout): the output has no "made by crew from" (:9176), no "crew made this worktree" (:9177, the old sentence), and has the new sentence tied to the `Worktree:` line (:9179). With the old dev.md text, :9177 fails, because the old text holds those words. |
| D4 | `blt-crew dev B36` run from `/config/workspace/Billet-b36`: it printed `Worktree: /config/workspace/Billet-b36 (branch b36-crew-mode), recorded in the handoff (was: /config/workspace/Billet (branch main))`. The round 02 handoff was first made by a run in the main checkout. The gates: see "Checks run". The fingerprint below was made after the last edit and check. |

## Checks run

All in `/config/workspace/Billet-b36`, after the last edit:

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: lib 11 passed, cli 112 passed, 0 failed
- `cargo +1.89 test --locked` (MSRV): lib 11 passed, cli 112 passed, 0 failed

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b36
Branch: b36-crew-mode
Fingerprint: HEAD 9ac7d2efce547ed5e372ecb53866711ed2b530d0 diff 11e517ffec45 untracked 6df743cbdc22
Change: 9684f3aaed38d895da14e61d9965175949fb8082
