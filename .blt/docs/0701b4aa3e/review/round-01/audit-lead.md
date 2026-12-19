# Lead audit: B217, round 01

Code matches the handoff. No contract notes in the handoff; none missing.

## Findings

None.

## Verified claims

- Helpers: `tests/cli.rs:7006` `write_script` and `:7026` `copy_executable` write from `sh` children (read). Used 76 and 15 times (`rg -c`).
- Remaining `fs::copy` sites (cli.rs 17724, 31080, 31114, 31138, 31194, 31551, 32020, 4459) copy non-executable files (read). `copy_tree` routes executable files to `copy_executable` (read, :4441).
- `tests/loop_prompts.rs:1267,1285`: empty files get mode set, only tested with `test -x`, never run. `:2058,:2096`: hard link first, copy only as fallback; out of the issue's scope (issue names tests/cli.rs). Not a finding.
- Gates: fmt and clippy -D warnings pass (ran). Full `cargo test --locked`: 14+83+804+23 passed, 1 ignored, 0 failed (ran).
- Mutant (copy in tmp dir): `write_script` without `chmod 755`: `cargo test --test cli archive` fails (loop_archive_* tests). Caught. Point "fixtures written outside the process" is a structure point: checked by reading and `rg`, no mutant.
- Files missing/unreadable, failing mid-change, parallel work, repository, system, rerun: not used here, because the change touches only test helpers; helpers assert child success, so a failure stops the test. Load run: not re-run by me; the handoff claims it, and the full suite passed here.

## Not verified

- Load run with 16 `yes` processes (handoff claim). A run under load would confirm it.

## Verdict

accepted
