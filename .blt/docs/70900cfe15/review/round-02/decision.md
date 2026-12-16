# Decision: B157, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Keep release files on late alias refusal

- Change: When the shell release installer refuses an alias at the
  skill step, keep the old release files and return nonzero with
  `Next:`. Keep the foreign skill.
- Where: `install.sh:119-180`. Accepts `lead-1`.
- Done when: A test puts a foreign skill in place after the first
  check. Refusal keeps the prior binary, completions, release copy,
  command link, and skills.

### D2 (P1) Check the real name from PowerShell

- Change: Check the name as supplied, even with legacy native
  argument passing, before writes.
- Where: `install.ps1:81-111`, `132-134`. Accepts `lead-2`.
- Done when: A test passes a name with literal quotes. Both `Legacy`
  and `Standard` refuse it with `Next:` and leave the prior install
  state in place. A valid name still goes to Git Bash.

### D3 (P1) Keep old files when the command link fails

- Change: Include the command link in the install failure handling.
  If the link cannot be made, keep the old skill, alias, and link.
- Where: `loop/install.sh:38-44`, `47-75`, `211-212`;
  `src/loop/skill.rs:1301-1309`. Accepts `lead-3`.
- Done when: An existing install stays the same if the target bin
  path is a plain file. A retry with a valid path installs the alias.

### D4 (P1) Check the Devin global skill path in use

- Change: Check the global skill path that Devin uses, including
  a custom `XDG_CONFIG_HOME`.
- Where: `src/loop/skill.rs:400-408`, `456-460`. Accepts `lead-4`.
- Done when: A skill shown by Devin from a custom global skill path
  makes the installer refuse that name with `Next:` and no writes.

### D5 (P1) Refuse the Devin built-in `btw`

- Change: Treat `btw` as a Devin built-in command.
- Where: `src/loop/skill.rs:83-153`, `440-449`. Accepts `lead-5`.
- Done when: `loop/install.sh --codex --alias=btw` exits nonzero with
  `Next:` and leaves the install state the same.

### D6 (P1) Keep no-alias uninstall working without `blt`

- Change: Keep the old uninstall behavior from a checkout when
  `blt` is no longer on `PATH`. Keep alias checks and removal.
- Where: `loop/install.sh:92-113`, `160-168`. Accepts `lead-6`.
- Done when: A test installs from a checkout, drops `blt` from
  `PATH`, and uninstalls the skill and command link without an alias
  option. Uninstall with an invalid alias still refuses before writes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All six findings in the lead report are accepted. |

## Decided by the person

No new decision. The contract stays as written.

## Sources

- `blt show B157` (hash `bafb793ee2d914b1`).
- `handoff.md` and `audit-lead.md` in round 02, and `decision.md` in
  round 01. `blt-loop status B157` listed no other auditor reports.
