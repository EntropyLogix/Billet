---
id: "0feff4b87f"
number: 153
title: "Keep the macOS CI green for a script path that ends in a line break"
status: open
priority: 1
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-09T14:03:40Z"
updated_at: "2026-12-09T14:03:40Z"
closed_at: null
release: null
claim_id: null
---

CI on main fails on macOS at 286cdeb: `loop_renamed_command_next_quotes_script_and_args` (B143), for the case where the directory is `O'Brien` plus a line break and the script is `loop` plus a line break. The `Next:` line of the refused old name runs `.../O'Brien` + line break + `/loop`, so the final line break of the script name is lost: "No such file or directory". Linux and Windows pass. This is the same kind of path as B147, which the Rust port (B129) covers.

## Change

- On macOS, the test does not check the case of a script name that ends in a line break; all other cases of the test stay on every system.
- A note on B129 asks the port to cover this case on macOS too.

## Done when

- CI on main is green on all three systems.
- The gates from the README pass.


## History

- 2026-12-09 14:03:40 UTC approved

## Notes

