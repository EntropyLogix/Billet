# Audit: B143, round 06 (lead)

## Verdict

no findings

## Code state

`Code:` line: matches the handoff (HEAD 32f1b01ffd64, diff c7487dadb281,
untracked e69de29bb2d1). The merge base with `main` is HEAD 32f1b01; all
changes are not committed. Git status in the worktree: the same ten B143
paths before and after the audit.

## Findings

None.

`Contract notes:` the round 05 decision names no contract note IDs, and the
handoff says `None`. No finding for this.

## Verified claims

Gates (run in `/config/workspace/Billet-b143`):

- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`:
  pass.
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`:
  exit 0.
- `cargo test --locked --offline --quiet`: 13 + 371 pass, exit 0.
- `cargo +1.89 test --locked --offline --quiet`: 13 + 371 pass, exit 0.

Previous decision, D1 (marks in values): done. `render`
(`loop/bin/loop:361-418`) gives the values to awk through `ENVIRON` and
replaces each known `{{NAME}}` once; replaced text is not scanned again.
`tests/cli.rs:11992` makes a registry at `team's\n{{MAIN_BRANCH}}\n` and a
second at `team's\nnone\n` with the same issue ID; it asserts both `.blt`
trees are unchanged after the old call, the replay claims only the first
issue as `designer`, and the second stays `open` with its tree unchanged.
It passes. The system `awk` here is `mawk` (`/usr/bin/awk ->
/etc/alternatives/awk -> /usr/bin/mawk`), so the suite runs `render` under
mawk; this covers part of auditor 2's "Not verified" awk point.

Contract points, by probe in a new temporary repository with the worktree
script (deleted after):

- `designer B1`, `architect B1`, `navigator`, `nav decide a.b 'x y'`,
  bare `designer`: each exits 2 with `blt-loop: the old name "..." is no
  longer used.` and one `Next:` line with the new name and the same
  arguments (`design B1`, `arch B1`, `navigate`, `navigate decide a.b
  'x y'`, `design`). B1 stays `open` with no assignee; no docs directory
  is made.
- `session start B2 architect`, `session one B2 designer --extra`: refuse
  with `session start B2 arch` and `session one B2 design --extra` in
  `Next:`. `session start B2 arch` goes on to the normal check (`B2 has no
  running supervisor run`).
- `design B1`: prints `Role:  designer`, claims B1 as `designer`, creates
  `design.md`; `status B1` then gives `Next: blt-loop design B1 (the
  designer continues)`.
- Old role note: with `architect first: probe` by `navigator` on B2,
  `status B2` gives `Next: blt-loop arch B2 (the architect goes first)`;
  `arch B2` starts the architect and claims B2 as `architect`.
- `flow`, `invoke`, `help`, `navigate`, `navigate bogus`, `design`,
  `arch B1 B2`: only the new command names in commands, usage and `Next:`.

Text: `git grep` for `blt-loop|{{LOOP}}|$LOOP` followed by `designer`,
`architect`, `navigator` or `nav` outside `tests` and `.blt` finds only
`NAV_MARK` (`loop/bin/loop:9302`) and the notes file line `Made by blt-loop
navigator. Do not edit.` (`loop/bin/loop:9444`, `9714`). These are stored
markers that `nav_*` checks in existing notes, not commands. `loop/SKILL.md`
description and `argument-hint`, `loop/roles/supervisor.md`, `invoke.md`,
`navigator.md`, `README.md` and `site/index.html` give the new names.
Stored role names stay: `role_checks` maps `design`/`arch` to the keys
`designer`/`architect` (`loop/bin/loop:6907-6911`), and the stored session
`call` is only used at session start (`loop/bin/loop:6772`, `7117`); a
resumed session gets the answer prompt, not the stored call.

Mutants (in a copy of the worktree in a temporary directory, deleted
after; a control mutant `exit 3` failed all 8 `loop_renamed` tests, so the
copy used its own script):

| Mutant | Contract point | Tests run | Result |
| --- | --- | --- | --- |
| Ma: drop `start:architect` from the old ROLE word case | old ROLE word refuses | `loop_renamed` | caught (1 fails) |
| Mb: `designer` runs the designer role as `design` does | old name starts nothing | `loop_renamed` | caught (7 fail) |
| Mc: `render` replaces only the first mark of a line | D1, full template on replay | `loop_renamed` | caught (4 fail) |

Auditor 2 made other mutants (M1-M14) for the `Next:` mapping, `nav`,
quoting, D1 and `role_checks`; I did not repeat them.

No mutant for: help, usage, role texts, README and site (text, checked by
grep and probe).

## Not verified

- `env -u BLT_DIR` in the old-name `Next:` line on systems whose `env` has
  no `-u` (macOS, BusyBox). Linux was the only system here; earlier rounds
  accepted this form. A run of `loop_renamed` on those systems would
  confirm it.
- `render` under gawk, BusyBox awk and BSD awk. Only mawk was tested; a run
  of `loop_renamed` with each awk first in `PATH` would confirm it.
