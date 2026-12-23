# Handoff: B287, round 02

## Summary

Two text changes, as the decision and the navigator note say. D1: the README sentence now names the local file. New rule: `--person` only for words the person asked to send, in the channel paragraph of the navigator role.

## Changes

| Text | Old | New | Reason |
| --- | --- | --- | --- |
| `loop/README.md:145-146` | `It is never read from a linked worktree or a contribution in receive.` | `The local file is never read from a linked worktree or a contribution in receive.` | D1: `It` could mean the person's loop file |
| `loop/roles/navigator.md` channel paragraph | `... need no --allow. The signature is no proof ...` | `... need no --allow. Use --person only for words the person asked you to send. The signature is no proof ...` | Rule 6 of B268 was in no role text |

Tests: the channel paragraph assertion in `tests/cli.rs` (`loop_navigator_role_text_and_docs`) has the new sentence; snapshots `tests/snapshots/loop/navigate/{place,start}/expected.json` have the new wrapped text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 text | `loop/README.md:145-146` shows the new text |
| `--person` rule | `loop/roles/navigator.md:38-40`; assertion in `tests/cli.rs` `loop_navigator_role_text_and_docs` |
| Snapshots | `cargo test -q`: all pass (1050 + others, 0 failed) |

## Contract notes

None.

## Checks run

`cargo fmt --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; same with `--target x86_64-pc-windows-msvc` ok (no output); `cargo test -q` ok.

## Disputed

None.

## Unrelated problems recorded

None this round (B289 from round 01).

Worktree: /config/workspace/Billet-b287
Branch: b287-check-the-agent-texts-changed-since-b282-against-the-basic-english-rule
Fingerprint: HEAD bc258f14a83310be5ad328c28b3d4812f7a8f2e3 diff fc71558c0920 untracked e69de29bb2d1
Change: 8207a77bbdbc95f27cb4a7d704b00fe7c1123dcf
Change base: bc258f14a83310be5ad328c28b3d4812f7a8f2e3
Change tree: 0eb3109703cea840c3755fa95e05052c85a48428
