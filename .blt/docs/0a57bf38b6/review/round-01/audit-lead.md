# Audit: B170, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff (HEAD 4f99d41, diff 45045b02f7e6). No other auditor reports.

## Findings

None.

## Verified claims

- Contract notes: handoff says "None"; no `Contract notes:` IDs exist. Nothing missing.
- Gates run in the worktree: `cargo fmt --check` ok, `cargo clippy --locked --all-targets -D warnings` ok, `cargo test --locked` ok (14, 48, 577 with 1 ignored, 23).
- Loop file names the model next to the notes setting: read `src/loop/config.rs:404-415` (key `model` handled, other keys stay project entries); unit test `navigator_model_is_a_loop_file_text` passes.
- Start prints `Model:` only when set: read `src/loop/navigate.rs:1237`; test `loop_navigator_prints_the_model_from_the_loop_file` passes. `LoopFile.value` is None when the file has problems (`config.rs:478-481`), so an invalid file never prints a model.
- Invalid value refused with other problems: tests at `tests/cli.rs` (start notice, place, config --show) pass.
- Config and README name the setting: read `config.rs:766`, `loop/roles/config.md`, `loop/README.md` Navigator section. Basic English, one meaning.
- Role text: `loop/roles/navigator.md` step 1 has compare, say in first line, wait for yes in words, record yes in notes. Steps renumbered correctly.
- `place` keeps `model` (`navigate.rs:1068` uses `entry` on the existing object; tested at `tests/cli.rs:41029`).

### Mutants (copy in tmp, targeted tests)

- M1 start never prints the model: caught (cli test fails).
- M2 empty model allowed: caught (cli and unit tests fail).
- M3 `blt-loop config` omits the model line: caught (cli test fails).
- Role text, README, config.md: text points, no mutants needed.

### First-round cases

- files missing/unreadable/empty/not made by the tool: not used here, because the model is read from the existing loop file path already covered by the loop file tests; invalid and non-text values are tested.
- tool failing in the middle: not used here, because `place` uses the existing batch write; this change adds no new write.
- parallel work: not used here, because no new shared state.
- repository (submodules, renames, long history): not used here, because no git access added.
- system (OS, case, long paths): not used here, because the change only reads one JSON text key.
- run started again or stopped: not used here, because start is read-only for this setting.

## Not verified

- A live `navigate` run against an invalid loop file: my probe was blocked by the installed `blt` 1.5.1 on PATH being older than the skill. Covered by code reading (`config.rs:478-481`) and the existing cli test.
- Designer was skipped (handoff "Disputed"). The key placement matches the contract example, so I raise no finding.
