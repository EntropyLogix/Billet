# Handoff: B23, round 06

## Summary

Przywrócono wykrywanie linked worktree przez Git plumbing oraz wybór rejestru z głównego checkoutu. Dodano odmowy dla uszkodzonych i niejednoznacznych przypadków, odmowę `init`, dokumentację i regresje CLI/MCP.

## Changes

- D1: `src/store.rs` używa `git rev-parse` i `git worktree list --porcelain`, usuwa odziedziczone `GIT_*`, kieruje linked worktree do głównego rejestru i odmawia przypadków bare, brakujących, nieumiejscowionych, zawodnych oraz niejednoznacznych. `src/commands.rs` stosuje przekierowanie dla CLI/MCP i odmawia `init`.
- D2: `README.md` i `SPEC.md` opisują własność rejestru głównego checkoutu, plumbing Git, minimalną wersję Git, odmowy, `Next:`, plain checkout oraz zakorzenione polecenia blt-crew.
- D3: `tests/cli.rs` obejmuje zagnieżdżone rejestry, ochronę kopii gałęzi, CLI/MCP, odziedziczone `GIT_*`, odmowę `init` i zachowanie plain checkoutu.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:396` `linked_worktree_cli_and_mcp_use_main_registry`, `tests/cli.rs:493` `linked_worktree_refusals_do_not_use_branch_registry`, `tests/cli.rs:533` `plain_checkout_does_not_run_git_for_discovery` pass. |
| D2 | `README.md` and `SPEC.md` contain the linked-worktree discovery, refusal, `init`, plain-checkout, Git minimum, and blt-crew rules. |
| D3 | `cargo test --all --no-fail-fast` result: 51 tests passed, 0 failed. |

## Checks run

`cargo fmt --check` passed.

`cargo clippy --all-targets -- -D warnings` passed.

`cargo test --all --no-fail-fast` passed.

## Disputed

## Unrelated problems recorded

Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff 1420436c0c42 untracked e69de29bb2d1
