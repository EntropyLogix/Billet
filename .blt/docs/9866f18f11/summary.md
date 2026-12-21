# Archive: B238

## Work

Made the `loop_prompts` snapshot pass on Windows (`billet-win`).

- `tests/loop_prompts/sandbox.rs`: on Windows only, map a `roles` file to `Entry::Link("run")` only when the sibling `run` entry is a file with equal bytes. Unix symlink handling stays unchanged.
- `tests/loop_prompts.rs`: added a Windows-only test that accepts equal mirror bytes and rejects different `roles` bytes.
- No product writer changed.

## Decisions

- Preparation (navigator, under the work contract): no designer, architect, or contract audit; lead auditor only, because it is a small test fix with a clear contract.

## Rejected points

None.

## Commits

5b2da02 Make the loop_prompts snapshot pass on Windows

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9866f18f11/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9866f18f11/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9866f18f11/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9866f18f11/sessions.jsonl'
