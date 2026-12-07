# Decision: B124, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Make the fallback path one shell word

- Change: Accept `lead-1`. Make the skill form and path instructions keep
  the full fallback executable path as one shell word, even if that path
  has spaces. Keep home expansion for the default paths, the `PATH`
  check, the same arguments in both branches and no retry on error.
- Where: `loop/SKILL.md:8-21`.
- Done when: With no `blt-loop` on `PATH`, the installed skill's form with
  `flow` prints the flow table and exits `0` for a Claude Code config path
  with a space. The four default paths still run the right command once,
  including on a nonzero exit. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The only finding is accepted. |

## Decided by the person

None. No contract or scope change.

## Sources

- B124 contract (`blt show B124`).
- Round 01 `handoff.md` and `audit-lead.md`. No other auditor reports.
