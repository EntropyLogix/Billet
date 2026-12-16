# Decision: B157, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Refuse reserved Claude Code names

- Change: Refuse Claude Code's built-in `rename` and bundled skill `batch`. Check the list against the Claude Code commands reference, and keep the names already refused.
- Where: `src/loop/skill.rs:12-56`, `510-512`. Accepts `lead-1`.
- Done when: Each of `--claude --alias=rename` and `--claude --alias=batch` exits 1 with `Next:` and leaves the home tree unchanged.

### D2 (P1) Check active skill roots for each selected agent

- Change: Check Claude Code's `.claude/skills` and Antigravity's `.agents/skills` in the current project when those agents are selected. Include the active Devin import roots, including project `.github/skills` and global `~/.cursor/skills`. Keep the current checks and do not scan other projects.
- Where: `src/loop/skill.rs:428-487`, `529-534`. Accepts `lead-2`.
- Done when: The four names in the audit probe are refused with `Next:` and both the project and home trees stay unchanged. The test for a name from a different project still passes.

### D3 (P1) Keep completion link targets unchanged on refusal

- Change: Do not place a completion file inside a directory by following its destination link. Preserve old links and their targets on rollback and leave no staged completion file behind. Keep the release backup checks.
- Where: `install.sh:70-95`, `240-248`, `274-288`. Accepts `lead-3`.
- Done when: In a local release test, use a completion symlink to a directory and force a late name conflict. Refusal exits 1 with `Next:` and leaves the link and its target tree unchanged, with no staged file left.

### D4 (P1) Remove a stale skill link without blt

- Change: Keep the base uninstall behavior for a dangling skill symlink when there is no alias option and no usable binary. Remove the selected skill link and clean up the command link without touching the target. Keep repeat uninstall working.
- Where: `loop/install.sh:124-181`, `219-235`. Accepts `lead-4`.
- Done when: With just a dangling skill symlink and command link, and neither binary on `PATH`, `--claude --uninstall` exits 0 and removes both links. The target remains missing. A second run exits 0 without writes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All four findings in the lead report are accepted. |

## Decided by the person

No new decision. Keep the current contract: refuse built-in and installed names without writes, and keep behavior without an alias. The alias text, tools, update and removal need no contract change.

## Sources

- `blt show B157` (hash `56bdaa66c4b91cbf`).
- `handoff.md` and `audit-lead.md` in round 04, and `decision.md` in round 03.
- `blt-loop status B157` listed no other auditor reports.
