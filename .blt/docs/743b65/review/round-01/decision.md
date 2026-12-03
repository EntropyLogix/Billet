# Decision: B72, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Make branch finish status check independent of random key order

- Change: In `loop_closer_finish_commits_only_issue_files_on_branch_and_main`, compare the two `git status --porcelain --untracked-files=all` lines independent of random Billet key sort order (for example, sort the expected lines), and assert that the worktree directory no longer exists and branch `b1` is deleted.
- Where: `tests/cli.rs:14025-14029`
- Done when: `loop_closer_finish_commits_only_issue_files_on_branch_and_main` passes reliably regardless of key order, checks worktree and branch removal, and `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test -q` pass.

### D2 (P2) Assert unchanged state for the open issue refusal in finish test

- Change: In `loop_closer_finish_refuses_invalid_states_and_before_merge`, around the `close <open> --finish --summary done` refusal, assert that `c.state()` and `HEAD` do not change and that `open` stays in status `"open"`.
- Where: `tests/cli.rs:14049-14056`
- Done when: `loop_closer_finish_refuses_invalid_states_and_before_merge` verifies unchanged `Closer::state()`, `HEAD`, and `"open"` status for the open issue case and passes.

### D3 (P3) Update outdated closer step sentence in loop/README.md

- Change: Replace the outdated sentence "With that proof, `blt close` counts as done and is not printed, and blt-loop prints the other steps that are not done." in `## Role details` with Basic English describing the new behavior (blt-loop prints the finish step without `--summary TEXT`, and `--finish` skips `blt close`).
- Where: `loop/README.md:543-545`
- Done when: `loop/README.md:543-545` matches the current `--finish` closer flow in Basic English.

## Rejected points

| Point | Reason |
| --- | --- |
| none | — |

## Decided by the person

None (no contract or scope changes).

## Sources

- `.blt/docs/743b65/review/round-01/audit-lead.md` (no other auditor reports)
- `blt show B72`, `.blt/docs/743b65/architecture.md`, `.blt/docs/743b65/review/round-01/handoff.md`
