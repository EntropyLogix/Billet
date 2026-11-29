# Decision: B16, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Protect the README Antigravity integration contract

- Change: Extend the CLI/documentation tests to assert that `README.md` names Google Antigravity (`agy`) and records the `AGENTS.md` workflow, `.agents/hooks.json` SessionStart behavior, the lack of Claude/Codex hook imports, the `agy mcp add blt blt mcp` command, and the shown Antigravity crew command.
- Where: `tests/cli.rs`, `README.md`
- Done when: A temporary mutant removing the README Antigravity section or its name makes the targeted test fail, and the current tree passes it.

### D2 (P2) Cover the Antigravity `blt init` decision

- Change: Add executable coverage for a fresh `blt init` that verifies the Billet line in `AGENTS.md` is sufficient for `agy` and that no Antigravity hook is created. Cover the documented no-hook rationale so a future change to the initialization decision is detected.
- Where: `tests/cli.rs`, `README.md`
- Done when: A mutant that makes initialization add an Antigravity hook or changes the documented no-hook decision is detected by the targeted test, and the current tree passes it.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No additional auditor reports were available in `blt-crew status B16`. |

## Decided by the person

None. No finding changes the contract or scope.

## Sources

- `blt show B16`
- `.blt/docs/471d1b/review/round-01/handoff.md`
- `.blt/docs/471d1b/review/round-01/audit-lead.md`
