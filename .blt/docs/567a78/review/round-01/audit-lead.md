# Audit: B62, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B62` printed `Code: matches the handoff (HEAD 337fd0dc067bf3a753a94b4738cc7456588edeb9 diff 485a3c927b0c untracked e69de29bb2d1)`. I read `/config/workspace/Billet-b62` as the diff against its base 337fd0d (`git merge-base main HEAD`), changes not committed: loop/README.md, loop/bin/loop, tests/cli.rs; no new files. `git diff main` shows more files only because `main` moved on to 67f1580.

The first lead session (`01-lead`) ended with exit code 1 (usage limit) before it wrote this file. The person started `blt-loop audit B62` again in this session; this report is from that run.

## Findings

No new finding of my own. I reproduced finding 2-1 (P3) of report 2; see "Verified claims".

## Verified claims

- No code waits for, breaks, or removes a sessions lock: `grep -rnI -e 'sessions\.jsonl' -e 'sessions\.lock' -e loop-tmp` over the worktree (without target, .git, .blt): no lock in loop/bin/loop; `sessions.lock` is only in tests/cli.rs:11009. `record_session` (loop/bin/loop:2594-2613) ends with `printf '%s\n' "$line" >>"$sessions"`; no `mkdir` lock, `sleep`, `rmdir`, filter or `mv`.
- One append, no lock: read in the diff of loop/bin/loop.
- Only reader of `sessions.jsonl` is `made_by` (loop/bin/loop:3095-3106), unchanged, `tail -n 1`: same grep; src/ has no reader. Callers of `record_session` (loop/bin/loop:2647, 2804, 2917) are not changed.
- Old files stay valid: the jq object in `record_session` is not changed by the diff; an old file has one line for each session, which is a valid case of the new format, and `made_by` reads it the same way. Report 2 also checked this with a probe.
- A session that ends twice has two lines, the last is current: tests/cli.rs:10981-10989 (count 2, `rfind` checks `exit` "0" and `question`).
- `blt-loop status` for a session that ended twice: tests/cli.rs:10990-10993 asserts `report 2: in progress [codex, gpt-x, high]`. Passes, but both lines have the same values (finding 2-1).
- Two sessions that end together, both lines found: tests/cli.rs:10997-11033, `dev` and `designer` wait for one `go` file (fake act `gate`), then 2 lines with both roles are asserted. Read and passes.
- README: loop/README.md:133-136 matches the description.
- Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0, no output; `cargo test --locked -q` exit 0 (11 + 163 passed, 0 failed).

Mutants (copy of the worktree in the ignored `tmp/` of the worktree, own target directory, deleted after):

- `made_by` reads the first line (loop/bin/loop:3101 `tail -n 1` to `head -n 1`): not caught, `cargo test --locked -q --test cli loop_` gives 88 passed, 0 failed. This confirms finding 2-1.
- Old `record_session` (loop/bin/loop from 337fd0d): caught. `loop_sessions_that_end_together_both_stay_recorded` fails at tests/cli.rs:11024 (lock removed), `loop_sessions_run_the_agents` fails at tests/cli.rs:10981 (one line, not two). This confirms the handoff claim that the new test fails on the old code.

Points without mutants: README (a document); old-file compatibility (format not changed, checked by reading and by the probe of report 2); append under concurrency (probe of report 2; the old-code mutant above covers the lock).

## Not verified

- Lines longer than one atomic write (report 2 saw broken lines at 9000 bytes with dash). Real lines are about 300 bytes. A profile with a very long model or effort value would confirm a real case.
- `blt-loop session stop` during `record_session` of the same session: both may append; the last line wins, as with the old code. Not reproduced.
