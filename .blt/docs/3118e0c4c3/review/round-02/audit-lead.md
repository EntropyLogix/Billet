# Audit: B192, round 02 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 39cb36a4cf2a untracked e69de29bb2d1). `blt-loop fingerprint` gives the same value after the audit. Probes and mutants ran in copies in the ignored `tmp/` of the worktree (AGENTS.md: temporary files go to the project's `tmp/`); the copies are deleted.

## Findings

### lead-1 (P1) An agent that was busy is lost for the round; the issue stops with a false `no agent left`

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1452` (search starts at the stored entry), `:1566` (stores the index of the chosen entry), `:743` (usage limit: next entry is the chosen one + 1), `:761` (`Agents tried:`)
- Problem: When `claude` is at its `sessions` limit, the engine takes `codex` and stores the index of `codex` as the role's place in the list. If `codex` then ends with a usage limit, the engine looks only after `codex`. `claude` was only busy, not used up, but is not looked at again in that round. The issue stops with `no agent left` and needs an answer from a person or the navigator. `Agents tried: claude, codex` is false: `claude` was never started for that issue. This stops the unattended run that the issue is for.
- Reproduce: `dev` list `claude`, `codex`; `"sessions": {"claude": 1}`; two prepared issues; `navigate cruise B1 B2 --parallel 2`; shim with `CRUISE_SLEEP=dev:4`, `CRUISE_LIMIT=dev:codex`. Result: `Stop: B2 round 01: no agent left`, `Agents tried: claude, codex`; agent calls are only `dev claude B1`, `dev codex B2`, `lead claude B1`, `closer claude B1`. B2 stays stopped after B1 closes and `claude` is free. The same run with no `sessions` key closes both issues.
- Expected: An entry passed over only because its agent is at the limit stays available in that round. After the usage limit of `codex`, B2 waits for `claude` (one `Step:` line), then starts with it. `no agent left` comes only when each entry had a usage limit, and `Agents tried:` names only agents that were started.

### lead-2 (P2) A closer that waits for an agent holds the close lock

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1254-1256` (takes the close lock, then looks for a free agent), `src/loop/close_lock.rs:118` (the lock stays taken while the driver lives)
- Problem: The engine takes the close lock of the project before it knows that the closer's agent is free. If the agent is at the limit, the issue waits and keeps the lock, although nothing closes. Two results:
  - A close by hand of another issue is blocked for as long as the wait lasts.
  - With a closer started by hand (`blt-loop session start ID close`, which the contract counts), the two wait for each other: the hand closer has the only `claude` session and waits for the lock; the cruise closer has the lock and waits for `claude`. It ends only when the lock wait times out (540 s by default), and the close by hand is lost.
- Reproduce: `"sessions": {"claude": 1}`, closer `claude`, dev and lead `codex`.
  1. Holder issue with a `claude` session by hand; cruise issue B2 prints `Step: closer B2, agent claude, round 01, waits for agent claude`; `blt-loop close B3` with `BLT_LOOP_CLOSE_WAIT=3`: `waits for the close of B2`, then exit 2, `B2 holds the close lock; the wait timed out.`
  2. B1 accepted, `session start B1 close` (shim sleeps 8 s before it closes, `BLT_LOOP_CLOSE_WAIT=6`); cruise on B2 comes to its closer and waits for `claude`. The log of the B1 session: `B2 holds the close lock; the wait timed out.` B1 stays in `review`; B2 closes after that.
- Expected: An issue that waits for an agent does not hold the close lock. In case 1 the close by hand goes on at once; in case 2 B1 closes, then B2.

## Verified claims

- Previous decision D1: done. `tests/cli.rs:57054` read and run. Mutant `count < max.min(1)`: caught at `tests/cli.rs:57088`.
- Previous decision D2: done. `tests/cli.rs:57149` read and run. Mutant "missing `pid` is not active": caught at `:57187`. Mutant "session with unknown agent is not counted": caught at `:57200`.
- More mutants, each caught (a control run of the same 10 tests on the unchanged code passed at the same time):
  - an issue that waits for an agent keeps its place: `:57474`;
  - only the first entry is tried, not the next free agent: `:57238`;
  - sessions started by hand are not counted: `:57315`, `:57468`;
  - the wait line is printed again at each check: `:57031`, `:57121`, `:57423`.
- Points checked by a probe: two extra auditors with the same agent and limit 1 run one after the other, with one wait line, and the issue closes; a run with no `sessions` key has no limit.
- Read in code: a waiting issue starts only when one of the N places is free (`tick_cruise`); the status table shows a running session before a wait; the count and the start of a limited session are under one project lock.
- Points with no mutant (text or configuration): `config --show` and bad values (test `loop_engine_session_limit_config_show_and_problems` passes), `loop/README.md` `## Supervisor` and `## Navigator` (read; describe the key in Basic English).
- Gates in the worktree, default `TMPDIR`, first run: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0, `tests/cli.rs` 748 passed, 1 ignored.
- Contract notes: the header gives no `Contract notes:` IDs; none missing.

## Not verified

- The two tests that report 2 saw fail once each on a loaded machine (`loop_engine_answer_reads_issue_again_under_lock`, `loop_modes_same_steps_and_stops`) passed in my one full run. Repeated runs under load on the base commit would show if the cause is older than B192.
- Windows was not run.
