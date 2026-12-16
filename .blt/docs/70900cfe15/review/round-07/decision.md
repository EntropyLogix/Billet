# Decision: B157, round 07

## Verdict

changes needed

## Changes

### D1 (P1) Make the shared name scan match Codex without aborting

- Change: Read the skill name with YAML rules that match Codex,
  including references. Read unused fields without unbounded
  recursion. If a limit stops the name check, refuse before writes
  with a clear error and `Next:`; do not treat the name as free.
  Keep the same roots, built-in checks, and owned alias updates.
- Where: The shared name reader and validation in
  `src/loop/skill.rs:538-1527` and `1602-1665`; alias tests in
  `tests/cli.rs`. Accepts `lead-1` and carries forward round 06 D1.
- Done when: The deep unused field in `lead-1` no longer stops
  `--codex --alias=unrelated-check` from installing. The reference
  probe in the audit refuses the taken name with exit 1 and `Next:`;
  both trees stay the same and Codex still shows one enabled skill
  with that name. The existing quoted-key, plain, flow, nested,
  alias update, removal, no-alias, and README checks still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The lead finding is accepted. |

## Decided by the person

No new decision. Keep the contract and scope. The name check still
needs to match what Codex reads. No change to the name list, roots,
alias text, tools, update, removal, or install without an alias.

## Sources

- `blt show B157` (hash `04d91bd331644e2a`).
- `handoff.md` and `audit-lead.md` in round 07, and `decision.md` in
  round 06.
- `blt-loop status B157` listed no other auditor reports for round
  07. The decision uses only the round 07 lead report.
