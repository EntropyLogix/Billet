# Decision: B76, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Refuse `config ""` (lead-1)

- Change: `blt-loop config` takes no argument or the one argument
  `--show`. Any other argument list, also one empty argument, is refused
  with `blt-loop: usage: blt-loop config [--show]`, exit 2.
- Where: `loop/bin/loop`, `role_config` (line 1051, `case $* in`); a test
  in `tests/cli.rs` next to the other `config` refusals
  (`tests/cli.rs:15391`).
- Done when: a test runs `config ""` and gets the refusal and exit 2;
  the gates from the README pass.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

Nothing. No contract or scope point is open: D1 is inside the contract
("Other arguments: refusal ..., exit 2"). The contract is not changed.

## Sources

- `.blt/docs/9baacd/review/round-01/audit-lead.md` (the only report; no
  other auditor reports in this round)
- lead-1: accepted, D1
