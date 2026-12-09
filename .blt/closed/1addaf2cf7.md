---
id: "1addaf2cf7"
number: 116
title: "Let the closer finish after a person approves a conflict fix"
status: closed
priority: 1
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-07T06:45:06Z"
updated_at: "2026-12-09T14:40:45Z"
closed_at: "2026-12-09T05:10:08Z"
release: "1.5.0"
claim_id: null
---

## Closing Summary

> Finish after an approved conflict fix and keep a later gitlink stop.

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
- 2026-12-08 15:05:42 UTC submitted for review by dev
  summary: round 01: finish after a saved conflict approval and gate pass
- 2026-12-08 15:40:42 UTC rework requested: round 01: see .blt/docs/1addaf2cf7/review/round-01/decision.md
- 2026-12-08 15:55:54 UTC submitted for review by dev
  summary: round 02: prove fast-forward and handle more than one conflict
- 2026-12-08 16:06:11 UTC rework requested: round 02: see .blt/docs/1addaf2cf7/review/round-02/decision.md
- 2026-12-08 16:27:05 UTC submitted for review by dev
  summary: round 03: bind the saved yes to one rebase and turn off rerere at each stop
- 2026-12-08 16:52:38 UTC rework requested: round 03: see .blt/docs/1addaf2cf7/review/round-03/decision.md
- 2026-12-08 17:11:58 UTC submitted for review by dev
  summary: round 04: require a new yes when the first rebase conflict changes
- 2026-12-08 17:26:31 UTC rework requested: round 04: see .blt/docs/1addaf2cf7/review/round-04/decision.md
- 2026-12-08 17:46:57 UTC submitted for review by dev
  summary: round 05: restore the branch when a retry finds no matching conflict
- 2026-12-08 17:57:09 UTC rework requested: round 05: see .blt/docs/1addaf2cf7/review/round-05/decision.md
- 2026-12-08 18:11:13 UTC submitted for review by dev
  summary: round 06: keep ignored files safe before a conflict retry
- 2026-12-08 18:25:12 UTC rework requested: round 06: see .blt/docs/1addaf2cf7/review/round-06/decision.md
- 2026-12-08 18:53:46 UTC submitted for review by dev
  summary: round 07: keep ignored files safe on the first rebase and retry
- 2026-12-08 19:02:46 UTC rework requested: round 07: see .blt/docs/1addaf2cf7/review/round-07/decision.md
- 2026-12-08 19:16:32 UTC submitted for review by dev
  summary: round 08: separate checkout and replay paths when checking ignored files
- 2026-12-08 19:43:15 UTC rework requested: round 08: see .blt/docs/1addaf2cf7/review/round-08/decision.md
- 2026-12-08 19:58:16 UTC submitted for review by dev
  summary: round 09: keep gitlinks in rebase checks and conflict reports
- 2026-12-08 20:09:07 UTC rework requested: round 09: see .blt/docs/1addaf2cf7/review/round-09/decision.md
- 2026-12-08 20:20:13 UTC submitted for review by dev
  summary: round 10: keep gitlinks in the proof of the accepted change
- 2026-12-08 20:25:53 UTC rework requested: round 10: see .blt/docs/1addaf2cf7/review/round-10/decision.md
- 2026-12-08 20:49:15 UTC submitted for review by dev
  summary: round 11: hand gitlink conflicts and changes to the person
- 2026-12-08 21:06:18 UTC rework requested: round 11: see .blt/docs/1addaf2cf7/review/round-11/decision.md
- 2026-12-08 21:18:41 UTC submitted for review by dev
  summary: round 12: save a later gitlink stop before the rebase ends
- 2026-12-09 05:10:08 UTC closed: accepted in round 12

## Notes

- 2026-12-08 20:19:08 UTC navigator: Person's decision: when the conflict or the change touches a gitlink (submodule), close --finish refuses and gives it to the person; submodules are out of scope and go to B121. The lead accepts when the rest works; more cases of this kind go to B121 or B129.
- 2026-12-09 05:10:08 UTC closer: code commits: 38bb46d018df227081a5da67d429e390f06b608d 6abe97b0b244a3b8cd6bb6024b5b7472b6abd2ca

