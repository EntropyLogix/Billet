---
id: "8a8eabe49f"
number: 222
title: "Update the yanked serde 1.0.229 in Cargo.lock"
status: open
priority: 2
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-20T05:04:23Z"
updated_at: "2026-12-20T05:04:23Z"
closed_at: null
release: null
claim_id: null
---

Cargo.lock holds serde, serde_core and serde_derive 1.0.229. This version is yanked on crates.io. 1.0.230 is not yanked.

Do: update these three packages in Cargo.lock to 1.0.230. Change no other package, unless Cargo needs it; then name it in the handoff.

Done when: Cargo.lock holds no yanked version of these packages, and the README gates pass with --locked.


## History

- 2026-12-20 05:04:23 UTC approved

## Notes

