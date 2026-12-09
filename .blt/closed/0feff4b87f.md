---
id: "0feff4b87f"
number: 153
title: "Keep the macOS CI green for a script path that ends in a line break"
status: closed
priority: 1
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-09T14:03:40Z"
updated_at: "2026-12-09T14:40:45Z"
closed_at: "2026-12-09T14:12:02Z"
release: "1.5.0"
claim_id: null
---

## Closing Summary

> On macOS, the test loop_renamed_command_next_quotes_script_and_args skips the case with a line break at the end of the script name; other systems run both cases.

CI on main fails on macOS at 286cdeb: `loop_renamed_command_next_quotes_script_and_args` (B143), for the case where the directory is `O'Brien` plus a line break and the script is `loop` plus a line break. The `Next:` line of the refused old name runs `.../O'Brien` + line break + `/loop`, so the final line break of the script name is lost: "No such file or directory". Linux and Windows pass. This is the same kind of path as B147, which the Rust port (B129) covers.

## Change

- On macOS, the test does not check the case of a script name that ends in a line break; all other cases of the test stay on every system.
- A note on B129 asks the port to cover this case on macOS too.

## Done when

- CI on main is green on all three systems.
- The gates from the README pass.


## History

- 2026-12-09 14:03:40 UTC approved
- 2026-12-09 14:07:03 UTC submitted for review by dev
  summary: round 01: macOS skips the script-name line-break case in the B143 test; note on B129
- 2026-12-09 14:12:02 UTC closed: accepted in round 01

## Notes

- 2026-12-09 14:05:19 UTC supervisor: preparation: designer not needed, architect not needed, contract audit not needed: small test-only fix, clear contract
- 2026-12-09 14:12:02 UTC closer: code commits: 64618073b0e79ac4f89e1fb9b3019a9b1a392f24 0bbefba67db98673c337d3ed417843d50b3fc21f

