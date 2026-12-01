# Decision: B35, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Refuse duplicate role sessions after completion

- Change: make `session start` reject any existing session with the same
  issue, role, review round, and auditor number, including sessions that have
  already ended. Do not create a second question file or launch another
  process for that key.
- Where: `crew/bin/crew`, the duplicate-session check in `session_start`.
- Done when: the reproduced second `session start B1 dev` refuses after the
  first session ends, and the test covers both running and ended sessions.

### D2 (P2) Add coverage for the supervisor row in flow output

- Change: extend the flow test to assert the exact `work` row in the
  person-facing loop.
- Where: `tests/cli.rs`, `crew_review_loop`.
- Done when: removing the `blt-crew work ID` row from `crew/README.md` makes
  `cargo test --locked --test cli crew_review_loop -- --exact` fail.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No audit point was rejected. |

## Decided by the person

- Codex permission wording is pending the person's decision. The handoff
  reports that Codex 0.172.0 rejects the literal pair
  `-s workspace-write --approve-for-me`; the implementation uses
  `--approve-for-me` alone. Recommendation: change contract point 5 to the
  working form.

## Sources

- `blt show B35`
- `.blt/docs/1154ad/architecture.md`
- `.blt/docs/1154ad/review/round-01/handoff.md`
- `/config/workspace/Billet-b35/crew/bin/crew`
- `/config/workspace/Billet-b35/tests/cli.rs`
