---
id: "8a8eabe49f"
number: 222
title: "Update the yanked serde 1.0.229 in Cargo.lock"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-20T05:04:23Z"
updated_at: "2026-12-21T15:00:35Z"
closed_at: "2026-12-20T05:19:32Z"
release: "1.5.5"
claim_id: null
---

## Closing Summary

> Update serde, serde_core and serde_derive in Cargo.lock to 1.0.230

Cargo.lock holds serde, serde_core and serde_derive 1.0.229. This version is yanked on crates.io. 1.0.230 is not yanked.

Do: update these three packages in Cargo.lock to 1.0.230. Change no other package, unless Cargo needs it; then name it in the handoff.

Done when: Cargo.lock holds no yanked version of these packages, and the README gates pass with --locked.


## History

- 2026-12-20 05:04:23 UTC approved
- 2026-12-20 05:16:14 UTC submitted for review by dev
  summary: round 01: updated serde, serde_core and serde_derive in Cargo.lock to 1.0.230; README gates pass with --locked
- 2026-12-20 05:19:32 UTC closed: accepted in round 01

## Notes

- 2026-12-20 05:09:19 UTC navigator: preparation: designer not needed, architect not needed, contract audit not needed, auditors lead: Navigator under the work contract (cruise.cost 319, cruise.gate 318): small issue with a clear contract; Opus roles only with Adam's yes
- 2026-12-20 05:19:32 UTC closer: code commits: a97ea18f3e880bbd8790e084c2dfea509817bbe5 40109d0a4808b9d7c1fc9d781664ff1374e4c055
- 2026-12-21 15:00:35 UTC archivist: archive: summary written

