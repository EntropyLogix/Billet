# Audit: B129, round 11 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD eede75e65b64dbcabde1b82334be1052400b1da8 diff 23ab876d5c79 untracked 99dbb88b63df)`.
`blt-loop fingerprint` in the worktree at the end of the audit printed
the same value. Probes and mutants ran in a scratch copy outside the
repository (a local clone reset to `eede75e`, with the worktree files
copied in); the worktree was not changed. This is a fix round of
stage 2 (`status`, `report`): a later-round audit of D1-D3 of round 10.

## Findings

### lead-1 (P1) Windows CI is red: a normalizer test expects a wrong value

- Kind: normal use
- Where: `tests/loop_golden.rs:1397`
  (`normalizer_matches_canonical_nonverbatim_spelling`, `#[cfg(windows)]`);
  CI run 48560922586, job `check (windows-latest)`, step
  `Run cargo test --locked`
- Problem: the run of the handoff tree is red on Windows (ubuntu and
  macOS are green). The test gives the text
  `{plain}/work/f {slash}/work/g {plain}\work\h` and asserts
  `<case>/work/f <case>/work/g <case>/work\h`. The normalizer gives
  `<case>\work\h` for the last word: it changes only the root and keeps
  `\work\h` as printed, as for the two other words. The log shows
  `left` ends in bytes `62, 92, 119` (`>\w`), `right` in `62, 47, 119`
  (`>/w`). The golden test `loop_goldens` passes on Windows in the same
  run, so the round 09 path fix (`renamed/actions`, run 48519116923)
  now works; only this new unit test fails. The test is
  `cfg(windows)`, so local gates and the Windows Clippy check of the
  handoff do not run it.
- Reproduce: `gh run view --job 149202733196 --log-failed`: `test
  normalizer_matches_canonical_nonverbatim_spelling ... FAILED`,
  `panicked at tests\loop_golden.rs:1397:5`, `test result: FAILED. 6
  passed; 1 failed`.
- Expected: the test asserts what the normalizer must give (root
  replaced, the rest of the word as printed: `<case>\work\h`), and a CI
  run of the handoff tree is green on Linux, macOS and Windows (round 10
  D3).

### lead-2 (P3) Epoch -2 is a good time in Rust, but not in 1.5.0

- Kind: normal use
- Where: `src/loop/report.rs:56` (`epoch`, `.filter(|&seconds| seconds != -1)`),
  callers `e` (`src/loop/report.rs:59`) and `e_timestamp`
  (`src/loop/report/transcript.rs:130`)
- Problem: jq 1.7 (the recorder's jq) refuses a `timegm` result of
  `-2` too: `"1969-12-31T23:59:58Z" | fromdateiso8601` gives `jq:
  error ... mktime not supported on this platform`; `-3`
  (`23:59:57Z`) gives `-3`. Rust refuses only `-1`. This is the class
  of round 10 D2; the person's decision there was "give the 1.5.0
  result".
- Reproduce: in the scratch copy, copies of
  `report/stamp-minus-one` and `report/transcript-minus-one` with
  `1969-12-31T23:59:58Z` in place of `1969-12-31T23:59:59Z`, recorded
  with `BLT_LOOP_GOLDEN=record cargo test --locked --test loop_golden
  loop_goldens -- --exact` (shell: `1 session, wall time 5m00s`; `n/a`
  token counts), then replayed: both fail in `[handoff]`. Rust prints
  `2 sessions, wall time 490906h05m` with a `lead` row of `7s`, and
  token counts `12 6` (claude) and `24 12` (codex).
- Expected: a time whose `timegm` result is `-1` or `-2` gives the
  1.5.0 result in sessions and in transcripts, with recorded goldens
  for both.

### lead-3 (P3) No golden keeps a CR in three printed notes

- Kind: rare system
- Where: `preparation_note` (`src/loop/status.rs:108`),
  `archive_last_note` (`src/loop/status.rs:164`), `report_verdicts`
  (`src/loop/report.rs:692`)
- Problem: round 10 D1 named these places. The Rust code is right (see
  the probes below), but the goldens do not catch these mutants, each
  of which changes output: M3a `preparation_note` splits with
  `str::lines`, M3b `archive_last_note` splits with `str::lines`, M5
  `report_verdicts` splits with `str::lines`. Each passes all goldens
  in the worktree's test set.
- Reproduce: in the scratch copy, copies of `status/open-next`,
  `status/closed-next` and `report/run` with each `\n` in the stub
  `notes` changed to `\r\n`, recorded from `v1.5.0`. The current Rust
  passes all three. M3a fails `status/open-next-crprobe`, M3b fails
  `status/closed-next-crprobe`, M5 fails `report/run-crprobe`. Without
  these cases, M3a, M3b and M5 pass all goldens.
- Expected: recorded goldens in which a CR ends a supervisor
  `preparation:` note, an archivist or archive-auditor note, and a
  contract-auditor `contract audit:` note in `report`; each of M3a, M3b
  and M5 fails a golden.

## Verified claims

- D1 (CR in notes): `src/loop/session_state.rs:227`, `:254`, `:300`,
  `src/loop/status.rs:62`, `:81`, `:109`, `:167`,
  `src/loop/issue.rs:274`, `src/loop/report.rs:695` split on `\n` with
  `split_terminator`. `status/note-cr` is `"source": "recorded"`; its
  expected stdout has `  audits: 1 of 3`. Other `lines()` calls read
  history (only prefixes are compared, a CR cannot change them), git
  output, and the built-in README: not notes.
- D2 (epoch -1): `epoch` refuses `-1` (`src/loop/report.rs:56`).
  `report/stamp-minus-one` and `report/transcript-minus-one` are
  recorded; expected stdout is `1 session, wall time 5m00s` with no
  `lead` row, and `n/a` token counts for both agents with empty stderr.
  `jq --version` is `jq-1.7`; `"1969-12-31T23:59:59Z" | fromdateiso8601`
  gives `invalid gmtime representation`. See lead-2 for `-2`.
- D3 (CI run): `git ls-remote origin b129-ci` gives
  `654c49106be193aea1ea270e9a48e2f7417b6e6c`, tree
  `9dea47be1b0fba79d1ff846efe48ee5e98460c47`, parent `eede75e`. The tree
  is the handoff tree: `git diff 654c491` shows no change to tracked
  files and lists as deleted exactly the 47 untracked files, and
  `git hash-object` of each of them equals its blob in `654c491`. The
  run's `headSha` is that commit. Result: ubuntu success, macOS
  success, Windows failure (lead-1).
- Mutants (scratch copy; `cargo test --locked --test loop_golden
  loop_goldens -- --exact`):
  - M1 every notes split with `str::lines`: caught (`status/note-cr`).
  - M2 the `session_state.rs` splits with `str::lines`: caught
    (`status/note-cr`).
  - M3 the `status.rs` splits, M3a, M3b, M5: not caught (lead-3).
  - M4 `role_note` with `str::lines`: not caught; equivalent mutant,
    its only use is `.is_some()` (`src/loop/status.rs:127-128`), and a
    CR does not change whether a note of the role is found. Likewise
    `pending_first` and `last_step` compare only who and the start of
    the text.
  - M6 drop the `-1` filter: caught (`report/stamp-minus-one`,
    `report/transcript-minus-one`).
  - M7 accept `-1` only in transcripts: caught
    (`report/transcript-minus-one`).
  - M8 accept `-1` only in sessions: caught (`report/stamp-minus-one`).
- Old goldens: recording all cases in the scratch copy left every
  committed and earlier `expected.json` with the same bytes
  (`git status` showed only the new probe folders).
- Gates in the worktree: `cargo fmt --all -- --check`, `cargo clippy
  --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet
  --locked` (13, 13, 430, 17 passed), `cargo +1.89 test --quiet
  --locked` (same counts), `cargo clippy --quiet --locked --target
  x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D
  warnings`: all exit 0.
- Q3: `git log` of the worktree is still `eede75e` at HEAD; no stage 3
  code in the diff (`loop/bin/loop` hands only `status` and `report`
  to Rust in this round's diff).
- Written cases: no new one; `source` of the three new cases is
  `recorded`.
- `Contract notes:` IDs: the header of `blt-loop audit B129` gives
  none, so no finding for missing IDs.

## Not verified

- Whether other jq 1.7 time refusals (for example a year past what
  `timegm` can give) differ in Rust: a recorded case with such a time
  would confirm it.
- Native Windows run of the fixed test: only CI can show it.
