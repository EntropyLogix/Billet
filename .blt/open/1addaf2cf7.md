---
id: "1addaf2cf7"
number: 116
title: "Let the closer finish after a person approves a conflict fix"
status: open
priority: 1
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-07T06:45:06Z"
updated_at: "2026-12-07T06:45:06Z"
closed_at: null
release: null
claim_id: null
---

When the closer meets a conflict in `git rebase`, it stops. If a person then lets the closer fix the conflict, the diff is no longer the accepted diff, and `blt-loop close ID --finish` refuses. The closer must do the finish steps by hand. This happened in B111 and B113.

## Change

- The closer may fix a rebase conflict only when the person says yes in the session. It keeps both sides where it can.
- After the fix, the closer runs the gates again. A failed gate stops it.
- A finish form for this case (name for the designer) checks that the person's yes and the gate run are recorded, and then does the same steps as `--finish`.
- The tool puts the conflict fix (the difference between the accepted diff and the merged diff) in the closer note or in a document of the issue, so that a person can read what was merged without an audit.
- Without the person's yes, the closer stops on a conflict as now.

## Done when

- Tests cover: a conflict with no yes (stop as now); a conflict fixed with a yes and passing gates (finish works, the fix is recorded); a failed gate after the fix (stop).
- The gates from the README pass.


## History

- 2026-12-07 06:45:06 UTC approved

## Notes

