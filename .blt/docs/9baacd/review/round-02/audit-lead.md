# Audit: B76, round 02 (lead)

## Verdict

accepted: no findings. D1 of round 01 is done; all "Done when" points and
the gates hold.

## Code state

`blt-loop audit B76`: `Code: matches the handoff (HEAD e48756ffa858 diff
f3fdfbf25eca untracked e69de29bb2d1)`, at the start and again after the
gates. Audited the worktree `/config/workspace/Billet-b76`, diff against
`main` (e48756f), changes not committed.

## Findings

None.

## Verified claims

- D1 (round 01, `config ""` refused): `loop/bin/loop:1051`,
  `case $#:${1-} in`, `0:` and `1:--show` only, all else
  `refuse "usage: blt-loop config [--show]"`. `role_config "$@"` at
  `loop/bin/loop:3948` keeps the arguments. Test: `tests/cli.rs:15393`
  `&["config", ""]` through `s.refused` → `loop_checked_refused`
  (`tests/cli.rs:7521` exit 2, stdout empty, stderr has the usage).
- Probe (temporary project, `XDG_CONFIG_HOME` and `HOME` in it):
  `config ""`, `config "" ""`, `config --show ""`, `config "" --show`,
  `config ":"`, `config "--show:"`: each `blt-loop: usage: blt-loop config
  [--show]`, exit 2. `config --show`: the "no loop file" block of the
  design, exit 0. `config`: exit 0.
- Mutant (copy of the worktree in a temporary directory, only
  `loop_config_show_prints_the_settings` run): `0: | 1:) ;;` in place of
  `0:) ;;` (one empty argument taken as none): caught at
  `tests/cli.rs:7521`, `loop ["config", ""] must refuse`.
- Round 01 points not changed in this round: `git diff main` of
  `loop/README.md`, `loop/SKILL.md`, `loop/roles/config.md` read again;
  usage, `description` and `argument-hint` have `config [--show]`; texts
  are Basic English. The tests of round 01 (exact output of the six
  states, exit 0, no file written, header block, refusals,
  `loop_shows_people_only_the_usage_forms`) pass in the full run below.
  Their mutants were made in round 01
  (`.blt/docs/9baacd/review/round-01/audit-lead.md`); the code they cover
  is not changed, so no new ones.
- Gates, run in the worktree: `cargo fmt --check` exit 0;
  `cargo clippy --all-targets -q -- -D warnings` exit 0, no output;
  `cargo test -q` exit 0: 11, 198 and two 0-test suites, 0 failed.
- Contract notes: the header has no `Contract notes:`; nothing to check.

## Not verified

- Windows path of the loop file (`APPDATA`) and a shell without `jq`: not
  changed by this work; not run (as in round 01).
