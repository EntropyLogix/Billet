# Decision: B157, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep files the installer did not make

- Change: When the installer updates, renames, or removes an alias,
  keep any files it did not make. Remove the alias directory only
  when empty.
- Where: Alias update and removal (`loop/install.sh:128-139`, `181-197`
  in round 01). Accepts `lead-1`.
- Done when: A file placed next to the installed `SKILL.md` stays
  through reinstall, rename, `--remove-alias`, and `--uninstall`.

### D2 (P1) Keep the install state on failure or refusal

- Change: Check the source before changing the installed skill or
  alias. Keep the old files until the new files are ready. A failed
  write or a late conflict must not leave partial changes.
- Where: Skill and alias install (`loop/install.sh:81-93`, `112-124`,
  `143-197`, `368-380`). Accepts `lead-2` and `lead-3`.
- Done when: Tests cover missing, unreadable, and empty `SKILL.md`,
  failure while writing a new alias, and a foreign alias placed
  after the first check. Failed or refused installs leave the earlier
  files in place and keep any foreign file. Retry can succeed.

### D3 (P1) Refuse names before every installer writes

- Change: Validate the supplied name before writes in PowerShell,
  not only in the Git Bash step. Do not let an uninstall with an
  alias bypass validation. Keep the `Next:` line on refusal.
- Where: PowerShell release installer and uninstall option handling
  (`install.ps1:9-27`, `82-109`; `loop/install.sh:264-310`).
  Accepts `lead-4` and `lead-6`.
- Done when: Empty, uppercase, line-break, and taken names at the
  PowerShell entry point and `--uninstall --alias=loop` exit nonzero,
  print `Next:`, and leave existing files intact. A valid Windows
  alias is still passed to Git Bash; uninstall without an alias
  still works.

### D4 (P1) Catch name conflicts in each agent served

- Change: Check the built-in commands and installed skill paths for
  each agent that gets the alias. Include Devin's `/copy` and its
  global skill path.
- Where: Name validation shared by the installers
  (`loop/install.sh:14-16`, `63-93`; `install.sh:108-117`).
  Accepts `lead-5`.
- Done when: With Devin selected, `copy` and a name found by
  `devin skills show` in its global skill path are refused with
  `Next:` and no writes.

### D5 (P2) Keep the alias behavior in Rust

- Change: Put name checks, alias file creation, refresh, and removal
  in Rust. Installer scripts use that logic. Keep `blt-loop` as the
  product name; only the local alias skill uses the alias name.
- Where: Product Rust code and the three install entry points.
  Accepts `lead-7`.
- Done when: The diff shows the alias behavior in Rust and all
  installer entry points use it. Tests still cover supported agents,
  argument text, `allowed-tools`, update, removal, and refusal.

### D6 (P2) Test unchanged installs and release refusals

- Change: Add checks for no new alias without an alias option, and
  for no writes on a release install refused for a foreign skill.
- Where: Installer integration tests in `tests/cli.rs`.
  Accepts `lead-8`.
- Done when: The tests fail if an install without an alias option
  creates one or if the release installer skips its foreign-skill
  check. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All eight findings in the lead report are accepted. |

## Decided by the person

No new decision. The contract stays as written.

## Sources

- `blt show B157` (hash `167045c4f2ec07ad`).
- `handoff.md` and `audit-lead.md` in this round. No other auditor
  reports were present.
