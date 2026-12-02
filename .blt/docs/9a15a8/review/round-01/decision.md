# Decision: B50, round 01

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| A hint for an old `"crew"` key in `.blt/config.json` | The contract asks for no migration; `unknown key "crew"` names the key. |
| Removing old blt-crew installs | No migration; a person removes them by hand. |

## Decided by the person

- No aliases, no migration, no backward compatibility (contract).
- Rule for every change: write text for agents in simple Basic English, with as few tokens as possible, clear and with one meaning.

## Sources

- `.blt/docs/9a15a8/review/round-01/audit-lead.md` (lead, no findings).
