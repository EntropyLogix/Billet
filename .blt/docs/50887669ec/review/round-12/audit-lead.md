# Audit: B129, round 12 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD eede75e65b64dbcabde1b82334be1052400b1da8 diff e60f52ff2ab2 untracked d104fa0ada98)`.
`blt-loop fingerprint` in the worktree after the gates and mutants
printed the same value. Mutants and probes ran in a scratch copy outside
the repository (a local clone at `eede75e` with the changed and new
worktree files copied in); the worktree was not changed. This is a fix
round of stage 2 (`status`, `report`): a later-round audit of D1-D3 of
round 11.

## Findings

None.

## Verified claims

- D1 (Windows test): `tests/loop_golden.rs:1397` asserts
  `<case>/work/f <case>/work/g <case>\work\h`: the root is replaced and
  the rest of each word stays as printed. CI run 48569232032: `headSha`
  `ae20c67f53c1adf4f9a3f008bc37e128f143cb5e`, the same as
  `git ls-remote origin b129-ci`; its tree
  `459198546bb3afe8346350905e0caa4b31f7fc4f` equals the tree of the
  worktree written with `git add -A` into a separate index; its parent is
  `654c491` (the round 11 CI commit, so a fast-forward). Waited with
  `gh run watch --exit-status` (exit 0): `check (ubuntu-latest)`,
  `check (macos-latest)` and `check (windows-latest)` all `success`.
- D2 (epoch -2): `src/loop/report.rs:56` refuses `-1` and `-2`;
  `e` and `e_timestamp` (`src/loop/report/transcript.rs:130`) use
  `epoch`. `report/stamp-minus-two` and `report/transcript-minus-two` are
  `"source": "recorded"` with `1969-12-31T23:59:58Z`; expected stdout is
  `1 session, wall time 5m00s` with no `lead` row, and `n/a` token counts
  for `claude` and `codex`.
- D3 (CR in notes): `preparation_note` (`src/loop/status.rs:109`),
  `archive_last_note` (`:167`) and `report_verdicts`
  (`src/loop/report.rs:695`) split with `split_terminator('\n')`.
  `status/preparation-note-cr`, `status/archive-note-cr` and
  `report/contract-audit-note-cr` are recorded; their expected stdout
  keeps `\r\n` in the `Preparation:` line, gives `Next: blt-loop close
  B4, optionally after blt-loop audit B4`, and gives `contract audit 1:
  accepted with notes` with no finding count.
- Recorded goldens: in the scratch copy, with `jq-1.7`,
  `BLT_LOOP_GOLDEN=record cargo test --quiet --locked --test loop_golden
  loop_goldens -- --exact` passed, and `diff -r tests/golden` against the
  worktree showed no difference: every expected file, old and new, has
  the bytes of `v1.5.0`.
- Mutants (scratch copy; `cargo test --quiet --locked --test loop_golden
  loop_goldens -- --exact`; each failed only in `[handoff]`):
  - MA `epoch` refuses only `-1`: caught by `report/stamp-minus-two` and
    `report/transcript-minus-two`.
  - MB `preparation_note` splits with `lines()`: caught by
    `status/preparation-note-cr`.
  - MC `archive_last_note` splits with `lines()`: caught by
    `status/archive-note-cr`.
  - MD `report_verdicts` splits with `lines()`: caught by
    `report/contract-audit-note-cr`.
- Probe past the handoff (other jq 1.7 time results): `jq -n --arg t T
  '$t|fromdateiso8601'` and `epoch(T)` (a test added only in the scratch
  copy) agree for `0000-01-01T00:00:00Z`, `0001-01-01T00:00:00Z`,
  `1900-01-01T00:00:00Z`, `1969-12-31T23:59:57Z` (`-3`),
  `1969-12-31T23:59:58Z` and `1969-12-31T23:59:59Z` (both refused),
  `1970-01-01T00:00:00Z`, `2038-01-19T03:14:08Z`,
  `9999-12-31T23:59:59Z`, and `2026-02-30T00:00:00Z` (`1772409600`,
  rolled over to March 2).
- Gates in the worktree: `cargo fmt --all -- --check`, `cargo clippy
  --quiet --locked --all-targets -- -D warnings`, `cargo clippy --quiet
  --locked --target x86_64-pc-windows-msvc --bin blt-loop --test
  loop_golden -- -D warnings`, `cargo test --quiet --locked` and `cargo
  +1.89 test --quiet --locked` (each 13, 13, 430, 17 passed): all exit 0.
- Q3: HEAD is still `eede75e`; `loop/bin/loop` hands only `status` and
  `report` to Rust (the only change to its command list); no stage 3
  code.
- Written cases: no new one; the five new cases are `recorded`.
- `Contract notes:` IDs: the header of `blt-loop audit B129` gives none,
  so no finding for missing IDs.

## Not verified

- Done when 1 and 5-9 (install, packaging, final command coverage,
  Windows without Git Bash): they belong to later stages.
