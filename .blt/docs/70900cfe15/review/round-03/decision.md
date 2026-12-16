# Decision: B157, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Keep release links on late alias refusal

- Change: Keep the old release files and links on late refusal. If a backup fails, stop before replacing old files.
- Where: `install.sh:52-76`, `204-208`, `249-263`. Accepts `lead-1`.
- Done when: With symlinks at the old `blt` and release copy paths, the late conflict test checks both original link targets, the old files, the command link, the skills and the foreign skill. Refusal exits nonzero and ends with `Next:`.

### D2 (P1) Keep repeat uninstall working without blt

- Change: A no-alias uninstall still succeeds when the skills are already gone and no `blt` or `blt-loop` is on `PATH`. Keep the alias checks and removal on the first run.
- Where: `loop/install.sh:124-183`, `222-232`. Accepts `lead-2`.
- Done when: The no-`blt` test runs uninstall twice. Both exit 0, and the second run changes no files.

### D3 (P1) Refuse the Devin built-in goal

- Change: Refuse `goal` as a Devin built-in command.
- Where: `src/loop/skill.rs:83-154`, `478-488`. Accepts `lead-3`.
- Done when: `loop/install.sh --codex --alias=goal` exits nonzero with `Next:` and changes no files.

### D4 (P1) Refuse names from the active Devin skill roots

- Change: Check existing skills in the current project and the active Windsurf global skill root when installing for Devin. Keep the checks for the roots already covered. Do not scan unrelated projects.
- Where: `src/loop/skill.rs:427-451`, `494-498`. Accepts `lead-4`.
- Done when: In the project and home from the audit probe, each of `team-tool` and `global-tool` is refused with `Next:` before writes. Both foreign skills stay unchanged.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All four findings in the lead report are accepted. |

## Decided by the person

No new decision. Keep the current contract. The fixes cover refusal without writes, built-in names, installed skill names and unchanged behavior without an alias.

## Sources

- `blt show B157` (hash `90b66d6a9b700bcd`).
- `handoff.md` and `audit-lead.md` in round 03, and `decision.md` in round 02.
- `blt-loop status B157` listed no other auditor reports.
