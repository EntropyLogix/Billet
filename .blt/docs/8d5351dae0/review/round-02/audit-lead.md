# Audit: B276, round 02 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B276` and of `blt-loop status B276`: matches the handoff (HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 7cfe74f8865d untracked e69de29bb2d1). All work is not committed on top of the base `ea660dd` (`git merge-base main HEAD` = HEAD). I read it as `git diff HEAD` in `/config/workspace/Billet-b276`.

## Findings

### lead-1 (P3) No test that a role change leaves a stop other than `preparation` as it is

- Kind: normal use
- Where: `src/loop/engine.rs:1956-1958` (the `stop.kind != "preparation"` guard in `refreshed_preparation_stop_bytes`); tests `tests/cli.rs:67914-68163`.
- Problem: the D1 fix rewrites the stored stop on every `navigate cruise ID --role ...` or `--profile ...`. Only the guard keeps it from other stops (`auditors`, `failed`, `no agent left`, `changes needed`, ...). No test checks this. Mutant M2 (guard removed) passes all 847 `loop_` tests in `cli` (fresh build in a copy). With M2, every other stop would get seven `Agents for ROLE:` lines and a new occurrence, so the navigator gets it again as a new stop.
- Reproduce: in a copy of the worktree, delete lines `src/loop/engine.rs:1956-1958`, run `cargo clean -p blt` (the copied `target/` has dep-info with worktree paths and does not rebuild), then `cargo test --locked --quiet --test cli loop_` → `847 passed; 0 failed`.
- Expected: a test changes `--role` (or `--profile`) of an issue in a cruise run while a stop that is not `preparation` waits, and checks that the cruise output and `blt-loop status ID` show that stop without `Agents for ` lines. With the guard removed, the test fails.

## Verified claims

- Gates (run by me in `/config/workspace/Billet-b276`): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet`: first run `cli` 973 passed, 1 failed (`loop_navigator_refuses_a_busy_interrupted_place`, `tests/cli.rs:54616`); that test passed 5 of 5 times alone, and a second full run passed (`cli` 974 passed, 1 ignored; `blt` 14, `blt-loop` 100, `loop_prompts` 23). The failing test is about navigator places and is outside this diff (see "Not verified"). `cargo +1.89 test` not run by me.
- Round-01 D1 (agents after a later `--role` or `--profile` change): confirmed. Read `src/loop/cruise.rs:1209,1256-1263` and `src/loop/engine.rs:1946-1974`: the stop is read and written while cruise holds the `IssueLock` of the issue (`cruise.rs:910`) and the queue lock (`cruise.rs:1268`); `answer` (`src/loop/answer.rs:295-296`) and the driver (`src/loop/engine/driver.rs:719`) take the same `IssueLock`, so an answer cannot come between the read and the write. Test `loop_engine_preparation_stop_updates_agents_on_change` (`tests/cli.rs:68028`) passed; its assertions check cruise output, `status ID` and `cruise-calls` (`dev agy ID`, not `dev codex ID` / `dev claude ID`). Other writers of the role table (`src/loop/session.rs:835`, `src/loop/cruise.rs:1298,1843`) are new runs that move the old stop aside, so `cruise.rs` change path is the only case of the case group.
- Round-01 D2 (model and effort): confirmed. `format_agent` (`src/loop/engine.rs:1912-1919`) covers the four cases; unit test `preparation_role_lines_show_model_and_effort_when_set` (`src/loop/engine.rs:2833`) and `loop_engine_preparation_stop_shows_role_agents` (`tests/cli.rs:67914`) passed; they check two `claude` entries with different models and efforts, `agy (m-arc)`, `codex (high)`, plain `claude`, `no agent` (unset and `gate=none`), `--profile` with `--role`.
- Round-01 D3 (role text): confirmed. `loop/roles/navigator.md:212-218` is its own bullet; `loop/roles/supervisor.md:33-39` and `loop/README.md:210-216` give the same facts in Basic English, one meaning. The five snapshots changed only by these lines; `loop_prompts` 23 passed.
- Contract "contract audit" agents: the engine uses `lead` entries for `contract-audit` (`src/loop/session.rs:1648-1650`, `src/loop/engine/driver.rs:1040-1044,2095-2099`); `preparation_role_lines` does the same.
- Mutants (copy of the worktree in a temporary directory, `cargo clean -p blt` before the runs):
  - M1: no new occurrence in `refreshed_preparation_stop_bytes` → `loop_engine_preparation_stop_updates_agents_on_change` passes. Not a contract break: `wait_cruise` prints a stored stop block that is not in the events (`src/loop/cruise.rs:446-457`), so output and `status` still show the new agents. The new occurrence only makes the stop signal again (`cruise.rs:474-478`). Not a finding; the handoff claim "so the driver re-announces the updated block" is true by reading but has no test.
  - M2: guard `stop.kind != "preparation"` removed → not caught (lead-1).
  - M4: model-only entry prints only the program → caught (`engine.rs:2841`, `tests/cli.rs:67938`).
  - M5: `contract audit` reads key `contract-audit` and not `lead` → caught (same lines).
  - No mutant for the `answer_path` check (`engine.rs:1950`): `answer.rs:295-296` removes the stop in the same lock that writes the answer, so with an answer file there is no stop; a mutant is the same program.
  - No mutant for text and snapshot points (D3).

## Not verified

- `loop_engine_preparation_stop_updates_agents_on_change` failing before the fix (handoff "D1 fault test fails without fix"): I did not undo the fix. M1 and M2 show what the test does and does not check.
- `loop_navigator_refuses_a_busy_interrupted_place` (`tests/cli.rs:54616`) failed once in a full run under load and passed 6 times after. It is outside this diff; many runs of the full suite under load would show if it is flaky on `main` too.
- `cargo +1.89 test --locked --quiet`: not run by me.
