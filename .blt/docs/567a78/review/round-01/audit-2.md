# Audit: B62, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B62 --extra 2` printed `Code: matches the handoff (HEAD 337fd0dc067bf3a753a94b4738cc7456588edeb9 diff 485a3c927b0c untracked e69de29bb2d1)`. I audited `/config/workspace/Billet-b62` as `git diff main` (loop/README.md, loop/bin/loop, tests/cli.rs; no new files).

## Findings

### 2-1 (P3) No test protects "made_by takes the last matching line"

- Where: loop/bin/loop:3101 (`"$sessions" | tail -n 1)`); tests/cli.rs:10991 (the status assertion given as evidence).
- Problem: The description says "`made_by` already takes the last matching line; keep it so", and the handoff gives tests/cli.rs:10991 as evidence that status shows the right agent, model and effort for a session that ended twice. Both lines of that session carry the same agent, model and effort, so the assertion cannot tell the first line from the last. No test has two lines for the same role and round with different values. A mutant that reads the first line passes all loop tests.
- Reproduce: In a copy of the worktree, change loop/bin/loop:3101 from `tail -n 1` to `head -n 1`, then run `cargo test --locked -q --test cli loop_`. Result: `test result: ok. 88 passed; 0 failed`.
- Expected: A test with two lines for the same role and round whose agent, model or effort differ, where `blt-loop status` shows the values of the last line. The `head -n 1` mutant then fails.

## Verified claims

- No code waits for, breaks, or removes a sessions lock: `grep -rnI -e 'sessions\.lock' -e 'record_session'` over the worktree (without target, .git, .blt) finds no lock in loop/bin/loop; the only `sessions.lock` is in tests/cli.rs:11009. `record_session` (loop/bin/loop:2594-2613) now ends with `printf '%s\n' "$line" >>"$sessions"` and has no `mkdir`/`rmdir`/`sleep`. tests/cli.rs:11024 (`assert!(lock.is_dir(), ...)`) checks that a pre-made lock stays.
- One append, no rewrite: read in the diff; the `.loop-tmp` copy, the filter and the `mv` are gone.
- Only reader of `sessions.jsonl` is `made_by` (loop/bin/loop:3095-3106), unchanged, `tail -n 1`: `grep` over the worktree finds no other reader in loop/, src/ or the role files.
- A session that ends twice has two lines; the last is current: tests/cli.rs:10981-10989 asserts 2 lines for `audit-2` and checks the last line (`rfind`) for `exit` "0" and `question`.
- Status for a session that ended twice: tests/cli.rs:10990-10993 asserts `report 2: in progress [codex, gpt-x, high]`. Passes; see 2-1 for what it cannot tell apart.
- Two sessions that end together, both lines kept: tests/cli.rs:10997-11033 starts `dev` and `designer` with the fake act `gate` (both wait for one `go` file) and asserts 2 lines with both roles. Passes.
- Files written by the old code stay valid (not claimed by a test in the handoff): the jq object built in `record_session` is unchanged by the diff (`git diff main` touches only the lock and the write). Probe: a file with one old-style line for `dev` and two lines for `audit-2`, read with the exact `made_by` filter and `tail -n 1`, gives `claude sonnet high` and `codex gpt-x high`.
- Append is not lost or mixed under concurrency: probe, 3 runs of 200 parallel `/bin/sh` (dash) writers, each building a ~330-byte line with `jq -nc` and writing it with `printf '%s\n' "$line" >>file` as `record_session` does: 200 lines, 200 valid JSON, 200 distinct roles each time.
- README: loop/README.md:133-136 now says a line is added each time a session ends and that the last line is the current state. Matches the description.
- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0, no output; `cargo test --locked -q` exit 0, 11 + 163 passed, 0 failed.

Mutants (in a copy of the worktree in the project's ignored tmp/, own target directory; baseline `loop_sessions` 2 passed):

- Append becomes overwrite (loop/bin/loop:2612 `>>` to `>`): caught. `loop_sessions_run_the_agents` (cli.rs:10981) and `loop_sessions_that_end_together_both_stay_recorded` (cli.rs:11030) fail.
- Second end of a session is dropped (return before the append when the session id is already in the file): caught. `loop_sessions_run_the_agents` fails at cli.rs:10981.
- `made_by` reads the first matching line (`tail -n 1` to `head -n 1`): not caught, 88 loop tests pass. Finding 2-1.

Points without mutants: README text (a document); old-file compatibility and append atomicity (checked by probes above); lock removal (checked by grep and by the assertion at cli.rs:11024, which the handoff says fails on the old code; a lock mutant would restore the old bug).

## Not verified

- Atomicity of very long lines: in the probe, dash wrote lines of 9000 bytes in more than one `write`, and 4-10 of 100 parallel lines were broken; lines up to 8000 bytes were all valid. Real lines hold short fields (role, model, session id, times, question path) and were about 300 bytes in this repository's `sessions.jsonl`, so I found no real case. A profile with a very long model or effort value would confirm it.
- The handoff says the new test fails on the old code. I did not run the old code; restoring the old `record_session` in a copy and running `loop_sessions_that_end_together_both_stay_recorded` would confirm it.
- Ordering when `blt-loop session stop` kills a session while its `record_session` runs: both could append, and the last line would be `stopped`. The old code had the same last-writer result, so I do not count it as a regression; I did not reproduce it.
