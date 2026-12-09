# Audit: B143, round 06 (2)

## Verdict

no findings

## Code state

`Code:` line: matches the handoff (HEAD 32f1b01ffd64, diff c7487dadb281,
untracked e69de29bb2d1). At the end of the audit, `blt-loop fingerprint` in
the worktree gives the same value. Git status: the same ten B143 paths.
I read the work as `git diff` against HEAD 32f1b01 (all changes are not
committed).

## Findings

None.

## Verified claims

Gates (commands run in `/config/workspace/Billet-b143`):

- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`:
  pass.
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`:
  exit 0.
- `cargo test --locked --offline --quiet`: 13 + 371 pass.
- `cargo +1.89 test --locked --offline --quiet`: 13 + 371 pass.
- `cargo test --test cli loop_renamed` (in a copy): 8 pass.

Previous decision, D1 (marks in values): `render`
(`loop/bin/loop:361-418`) passes values through `ENVIRON` and replaces
each `{{NAME}}` once with awk; it does not scan replaced text again. The
test `tests/cli.rs:11992` makes the two registries from D1 (path with a
line break and `{{MAIN_BRANCH}}`, and the same path with `none`), checks
that the old call changes neither, that the replay claims only the first
issue as `designer`, writes the full template, and that the printed
`status` command reports `claimed, designer`; the second issue stays
`open`. It passes. Mutant M14 below breaks it.

Regression probe for `render`: I took the old (`git show HEAD`) and the
new `render` with `quote`/`quote_literal`, gave both the same values
(with `&`, `|`, `\`, `'`, space, `~`, `{`) and ran them on every file in
`loop/roles/` and `loop/templates/`. The two outputs (950 lines) are the
same byte for byte; no `{{` is left. All marks in these files are known
names, so the unknown-mark branch does not change any text now.

Contract points, by probe in a new temporary repository (worktree
script):

- `designer B1`, `architect B1`, `designer`, `nav show x.y`,
  `navigator place ~/n`, `designer --help`: each refuses with
  `blt-loop: the old name "..." is no longer used.` and one `Next:` line
  with the new name and the same arguments (`design B1`, `arch B1`,
  `navigate show x.y`, `navigate place '~/n'`, ...). The issue stays
  `open`, no docs directory is made.
- `session start B1 designer` and `session one B1 architect --extra`
  refuse with `session start B1 design` and `session one B1 arch --extra`
  in `Next:`. `session start B1 design` goes on to the normal check
  (`B1 has no running supervisor run`).
- `design B1` prints `Role:  designer`, claims B1 as `designer`, makes
  `design.md`; `status` then gives `Next: blt-loop design B1 (the designer
  continues)`. With an old `architect first:` note, `status` gives
  `blt-loop arch B1 (the architect goes first)`; `arch B1` starts the
  architect; the claim and notes keep the stored names.
- `navigate` prints `Role:  navigator` and `navigate make` / `navigate
  place DIR`. `flow`, `invoke` and the usage text give only `design`,
  `arch`, `navigate`; usage now names the ROLE words.

Text: `git grep -nE "blt-loop (designer|architect|navigator|nav)\b"`
outside `tests` and `.blt` finds only `NAV_MARK` (`loop/bin/loop:9302`) and
the notes file line `Made by blt-loop navigator. Do not edit.`
(`loop/bin/loop:9444`, `9714`). These are stored markers, not commands;
`nav_*` checks them to know notes made by blt-loop, so changing them would
break existing notes. `CONTRIBUTING.md`, `site/index.html` and `src/` have
no old command. `loop/roles/supervisor.md` now names `session start ID
design` and `arch`. Added code and tests have no comments; added texts
are short Basic English.

Mutants (in a copy of the worktree in a temporary directory; a control
mutant `exit 3` failed all 8 `loop_renamed` tests, so the copy used its own
script):

| Mutant | Contract point | Tests run | Result |
| --- | --- | --- | --- |
| M1 `role_command` maps `architect` to `architect` | old name `Next:` | `loop_renamed` | caught (1 fails) |
| M2 drop `one:architect` from the `session` case | old ROLE word refuses | `loop_renamed` | caught (1 fails) |
| M6 drop `nav` from the old-name dispatch | old `nav` refuses | `loop_renamed` | caught (1 fails) |
| M7 treat `~` as safe in `quote_literal` | same arguments in `Next:` | `loop_renamed` | caught (2 fail) |
| M12 `render` uses `$LOOP`, not the one-line call | replay with line break | `loop_renamed` | caught (3 fail) |
| M14 `render` scans replaced values again (D1) | D1 | `loop_renamed` | caught (1 fails) |
| M3 `arch` uses key `designer` in `role_checks` | `arch` as ROLE word | all `cli` | caught (5 fail) |
| M4 holder `Next:` without `role_command` | `Next:` lines | all `cli` | caught (2 fail) |
| M8 `first` `Next:` without `role_command` | old role notes work | all `cli` | caught (1 fails) |
| M13 dispatch `navigate` renamed | `navigate` starts navigator | all `cli` | caught (21 fail) |

Outside the contract: M5 (`{{ROOT}}` not quoted) and M11 (`{{WORKTREE}}`
not quoted) pass all 371 tests. M5 changes nothing: no file uses
`{{ROOT}}`. M11 changes quoting that B143 did not change; the regression
probe above shows the new `render` quotes `WORKTREE` the same as the old
one. Not a finding for B143.

No mutant for: text and help changes (checked by grep and probe), the
site and README lines (text).

## Not verified

- `env -u BLT_DIR` in the `Next:` line on systems whose `env` has no
  `-u`. Linux was the only system here; a run on macOS and BusyBox would
  confirm it. Earlier rounds accepted this form.
- The `render` awk under other awk programs (mawk, BusyBox awk, BSD awk)
  and with non-UTF-8 bytes in values. A run of the `loop_renamed` tests
  with each awk first in `PATH` would confirm it.
