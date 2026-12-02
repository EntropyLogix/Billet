# Handoff: B53, round 01

## Summary

The first workflow rule no longer says "Run `blt start`.". The rest of the rule is the same. The workflow text now has no `blt start` in it, so an agent that has the text gets no reason to run `blt start` again.

## Changes

- `src/instructions.rs:12`: first rule now starts with "- `blt ready` lists approved work that is ready to do." ("Run `blt start`." removed).
- `SPEC.md` (the `blt start` workflow text list, third item): "run `blt start`;" removed; added that the text does not tell the agent to run `blt start`, because an agent that reads it already has it.
- `tests/cli.rs` `start_covers_workflow_rules_in_order`: order token "Run `blt start`" replaced by "- `blt ready` lists approved work that is ready to do"; new assertion that the workflow has no "blt start"; full sentence check for the first rule.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Workflow text gives no reason to run `blt start` | `tests/cli.rs:2809-2812` asserts `!workflow.contains("blt start")`; `./target/debug/blt start \| grep -c "blt start"` printed `0` |
| Rest of the first rule kept | `tests/cli.rs:2818-2821` checks the full first rule sentence; `src/instructions.rs:12` diff removes only "Run `blt start`. " |
| Rule order kept | `tests/cli.rs:2781` order token, test `start_covers_workflow_rules_in_order` passes |
| Hook and `--json` carry the same text | same test compares `start`, `start --json` and `start --hook-json` (unchanged assertions) |
| SPEC.md updated | `git diff SPEC.md`: third item of the workflow text list |
| `cargo fmt`, `cargo clippy -D warnings`, full tests pass | see Checks run |

## Checks run

In `/config/workspace/Billet-b53`:

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0, no output.
- `cargo test -q`: exit 0; 11 + 159 passed, 0 failed.

## Disputed

- Worktree: blt-loop recorded `/config/workspace/Billet` (branch `main`). AGENTS.md says each issue works on its own branch in `../Billet-bN`, and AGENTS.md comes before loop rules. B52 did the same. Work is in `/config/workspace/Billet-b53`, branch `b53`, not committed.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b53
Branch: b53
Fingerprint: HEAD 5738f248229866a2cf4f1f7a509b32ed2e2d73b6 diff 737296299a3d untracked e69de29bb2d1
Change: 4c209ca598b756d600cef5ff85b04800959762db
