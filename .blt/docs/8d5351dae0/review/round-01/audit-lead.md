# Audit: B276, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B276` and `blt-loop status B276`: `Code: matches the handoff (HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff ce5bac3c7e0b untracked e69de29bb2d1)`. I read the code in `/config/workspace/Billet-b276` as `git diff` against `main` (`ea660dd`); there are no new files.

## Findings

### lead-1 (P2) The stop shows old agents after a `--role` or `--profile` change of a stopped issue

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1400` (lines made one time, when the stop is written); `src/loop/cruise.rs:705` (`Changed: ... applies after the answer to the stop`).
- Problem: the `Agents for ...:` lines are made from the role table at the time the stop is written and stay in the stop file. When the navigator runs `navigate cruise ID --role ...` (or `--profile`) again while the preparation stop waits, the run takes the change, but the stop in the cruise output and in `blt-loop status ID` still shows the old agents. The navigator answers the stop while seeing agents that will not run, which is the problem the issue must fix. Cases of this group: a new `--role`, a new `--profile`, the same command started again with other options.
- Reproduce: probe test in a copy of the worktree (`tmp/b276-lead-ewBu/repo`, now deleted): `cruise_setup` + `cruise_named_file` with entries `a`=claude, `b`=codex, `c`=agy and profile `one` with dev `a`. `navigate cruise B1 --role dev=b` prints `Agents for dev: codex`. `navigate cruise B1 --role dev=c` prints `Changed: B1: applies after the answer to the stop`; `status B1` still prints `Agents for dev: codex`. After `answer B1 prepare designer=no architect=no contract-audit=no auditors=lead --reason probe` and `navigate cruise`, the output has `Step: dev B1, agent agy, round 01, started`.
- Expected: after an accepted change of `--profile` or `--role`, the preparation stop (cruise output and `blt-loop status ID`) shows the agents that will be tried, here `Agents for dev: agy`. A test covers a change while the stop waits.

### lead-2 (P2) Two entries of one program look the same; model and effort are not shown

- Kind: normal use
- Where: `src/loop/engine/driver.rs:2576-2579` (only `setting.agent` is used).
- Problem: an entry of the role table has an agent, a model and an effort (`engine::table_settings`, `src/loop/engine.rs:1887`). The line shows only the program. With dev `[{"agent":"claude","model":"m-big","effort":"high"},{"agent":"claude","model":"m-small","effort":"low"}]` the stop says `Agents for dev: claude, claude`. The navigator can not see a wrong model or effort, so "a wrong agent is found only when the role starts" stays true. The navigator note of 2026-12-22 21:00:48 asks for the same. The `Step:` line (`src/loop/engine/driver.rs:2433`) shows only the program, so it gives no form for the model; `blt-loop config --show` prints model and effort as their own fields (`src/loop/config.rs:1020-1034`).
- Reproduce: probe test `cruise_setup` with that dev list, `navigate cruise B1`: output has `  Agents for dev: claude, claude`.
- Expected: each entry shows its program, model and effort when set, for example `Agents for dev: claude (m-big, high), claude (m-small, low)`; an entry with no model or effort shows only what is set. The tests check model and effort, and an entry without them.

### lead-3 (P3) New text in the role files is unclear or not complete

- Kind: normal use
- Where: `loop/roles/navigator.md:208-213`, `loop/roles/supervisor.md:33-34`.
- Problem: in `navigator.md` the new sentence is put in the middle of the bullet about answer commands, so one bullet has two topics. "in the order tried after `--profile` and `--role`" can be read as "tried after the options". `supervisor.md` does not say `no agent`, that `--profile` and `--role` are applied, or that the contract audit uses the `lead` entries (the README says it).
- Reproduce: read the lines named above.
- Expected: one clear sentence in its own bullet in `navigator.md`, and the same facts in `supervisor.md`, in Basic English: the `Agents for ROLE:` lines, the order the engine tries them, with `--profile` and `--role` applied, model and effort (lead-2), `no agent`, contract audit uses the `lead` entries. Snapshots updated again.

## Verified claims

- Seven lines in order, after the profile: `cargo test --locked --quiet --test cli loop_engine_preparation` passed (2 tests). Assertion `tests/cli.rs:67938-67943` checks the whole block. Confirmed.
- `--role` over `--profile`: assertion `tests/cli.rs:67984-67989`. Confirmed.
- A role with no agent: `tests/cli.rs:67940` (profile without gate) and `tests/cli.rs:67999` (`--role gate=none`). Confirmed.
- Documentation: `loop/README.md:210-215`, `loop/roles/supervisor.md:33-34`, `loop/roles/navigator.md:208-213` present; see lead-3.
- Snapshots: `cargo test --locked --quiet` passed, loop_prompts 23 passed; the snapshot diffs only add the `navigator.md` text.
- Gates (my runs): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (lib 14, 99, CLI 973 passed and 1 ignored, loop_prompts 23). `cargo +1.89 test` not run by me (see Not verified).
- `blt-loop work` uses the same stop: by reading, `src/loop/engine/driver.rs:1380-1412` has no mode check, so supervisor and cruise get the same lines.
- Contract notes: the issue has no `Contract notes:` IDs; handoff says `No contract notes.` Nothing missing.
- Mutants (copy in `tmp/b276-lead-ewBu`, only `loop_engine_preparation_stop_shows_role_agents` run), all caught:
  - contract audit reads `dev` in place of `lead`: failed at `tests/cli.rs:67938`.
  - empty role prints nothing in place of `no agent`: failed.
  - agents in reverse order: failed.
  - only the first agent of each role: failed.
  - closer line dropped: failed.
  - No mutant for documents and snapshots (text points).
- Cases:
  - files: missing, unreadable, empty role table: not used here, because `SessionState::table_bytes` (`src/loop/session_state.rs:977`) gives empty bytes on a read error, and every line then says `no agent`; the run writes the table before any stop. Not made by the tool: not used here, the table is only written by blt-loop.
  - a tool failing in the middle of a change: not used here, because the change only formats lines into a stop; it writes no new file.
  - parallel work: checked by a probe for the same issue started again with other options (lead-1); other issues are not used here, because the lines read only the issue's own table.
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because the code reads no git data.
  - the system (other OS, git version, long paths, letter case): not used here, because the code has no file or OS use; Windows clippy passed.
  - a run started again or stopped in the middle: checked by a probe; see lead-1.

## Not verified

- `cargo +1.89 test --locked --quiet` (handoff claim): not run by me. A run with exit 0 would confirm it.
- A change of the loop file itself (not of options) while the stop waits: same cause as lead-1 by reading; a probe that edits the loop file and runs `navigate cruise` again would confirm it.
