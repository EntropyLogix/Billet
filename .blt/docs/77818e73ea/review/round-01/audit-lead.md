# Audit: B172, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B172`: `Code: matches the handoff (HEAD ff328a999ebca7c431507fa80d17c232eea8d1e9 diff 46b0f4a8ca78 untracked a773e268ceb0)`. Audited the worktree `/config/workspace/Billet-b172` as a diff against `ff328a9` (merge base with `main`), with the new file `src/loop/cruise.rs`. Probes and mutants ran in a copy under the project's `tmp/`.

## Findings

### lead-1 (P1) Run again after a stop does not go past a closed issue

- Kind: normal use
- Where: `src/loop/cruise.rs:460-468` with `src/loop/status.rs:707` (a closed issue gives `NextStep::Other`)
- Problem: for a closed issue, `status` gives `close ID --finish` or the archive step. `next_step_kind` maps that to `Other`, and cruise stops with that `Next:` and does not take the next ID. So after `cruise A B` closes A and stops on B with `changes needed`, the printed `Next:` says to run `navigate cruise A B` again, and that run stops on A at once. B never goes on. The contract says: "The same command after any stop goes on from the state that `status` gives", and after `accepted` "then take the next ID". No test runs the same command again with more than one ID.
- Reproduce: probe test in a copy (cruise shim; lead verdict `changes needed` only for the second ID). First run: `Step: closer B1 ... closed`, `Step: lead B2 ... changes needed`, `Next: read .../decision.md, then run blt-loop navigate cruise B1 B2 again`. Second run of `navigate cruise B1 B2`: the only output is `Next: blt-loop close B1 --finish (commits the files of B1)`; exit 0; B2 stays `claimed`. Same result for `cruise B1` (closes B1), then `cruise B1 B2`.
- Expected: an ID whose cruise work is done (issue closed) does not stop the run; cruise takes the next ID. Running the printed `Next:` command goes on with B2 (round 02 dev). A test covers it with two IDs.

### lead-2 (P2) Any limit-like words in the log count as a usage limit

- Kind: normal use
- Where: `src/loop/cruise.rs:165-216` (`usage_limit`), used at `src/loop/cruise.rs:277`
- Problem: the check finds about 30 phrases anywhere in the last 32 KB of the agent log ("usage limit", "rate limit", "overloaded", "try again in", "credit balance", "limit exceeded", ...). The log also has the agent's own text and the text it reads (issue descriptions, code, test output). A role that ends not done for another reason is taken as a usage limit, and cruise starts the next agent on the same work, in place of the `not done` stop with `Log:` for the navigator. The contract asks for the next agent only when the role "ends with a usage limit message from the agent". This issue's own description has the words "usage limit".
- Reproduce: probe in a copy: dev shim for `claude` prints `Read the issue: the next agent is used after a usage limit. I stop here to ask the person first.` and exits 0 with no handoff; profile `dev` is `[claude, codex]`. Output: `Step: dev B1, agent claude, round 01, usage limit`, then `Step: dev B1, agent codex, round 01, handoff written`.
- Expected: a role that ends with no handoff or decision and no usage limit message from the agent stops with `not done`, `Log:` and `Next:`; text that only quotes such words does not start the next agent. A test covers it.

### lead-3 (P2) No test: limit message in the log but the work is done

- Kind: normal use
- Where: `src/loop/cruise.rs:251-287`; tests `tests/cli.rs:12355`, `tests/cli.rs:12386`
- Problem: the contract uses the next agent only when the work is not done. Mutant M10 (check the usage limit before `role_done`, so a done role with a limit message runs the next agent) is not caught by any `loop_cruise_` test.
- Reproduce: in a copy, put the `usage_limit` check before `role_done` in `run_role`; `cargo test --test cli -- loop_cruise_` passes.
- Expected: a test where the agent writes its handoff (or decision) and its log has a usage limit message: cruise prints `handoff written` (or the verdict) for that agent and starts no next agent.

### lead-4 (P2) No test: the closer ends but the issue is not closed

- Kind: normal use
- Where: `src/loop/cruise.rs:161`, `src/loop/cruise.rs:568-579`; test `tests/cli.rs:12314`
- Problem: the contract says to run the closer "and wait until the issue is closed, then take the next ID". Mutant M11 (`Role::Closer` always done) is not caught: every test closer closes the issue, so no test shows that cruise stops when the closer session ends and the issue is still open.
- Reproduce: in a copy, make `role_done` return `Some` for `Role::Closer` always; `cargo test --test cli -- loop_cruise_` passes.
- Expected: a test where the closer ends with the issue not closed: cruise prints `not done` (or the limit fallback) for the closer, gives `Next:`, and does not start the next ID.

### lead-5 (P3) README example command has no `blt-loop` at its start

- Kind: normal use
- Where: `loop/README.md:642`
- Problem: the example is `navigate cruise B1 B2 --profile one`; every other command in that section is given in full (`blt-loop navigate cruise ID... [--profile NAME]`).
- Reproduce: read `loop/README.md:641-642`.
- Expected: `blt-loop navigate cruise B1 B2 --profile one`.

## Verified claims

Gates (run by me in the worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14 + 49 + 582 + 23 passed, 1 ignored).

Contract points:

- New command `navigate cruise ID... [--profile NAME]`: confirmed by reading `src/loop/navigate.rs:1503`, `src/loop/cruise.rs:383-446`; usage refusal and unknown profile refusal asserted at `tests/cli.rs:12500-12517`, passed.
- Stop before designer, architect or contract audit with `Next:`: `tests/cli.rs:12470` passed; mutants M1 (`design` gives `Dev`) and `arch` gives `Dev`: killed. Mutant `arch` gives `Other`: survives, but it gives the same stop (equal behavior), so no finding.
- Run the developer: mutant M2 (dev never done): killed.
- Fingerprint check, stop if not equal: `tests/cli.rs:12420` passed; mutant M3 (`recorded == current` always true): killed. Probe: handoff missing gives `handoff: missing`; empty handoff gives `handoff: no fingerprint`; both stop with `Next:` and start no agent.
- Stop after `changes needed` with verdict, counts by priority, decision path, `Next:`: `tests/cli.rs:12237` asserts `Verdict: changes needed, 2 changes (P1: 1, P2: 1)`, `Decision:` and `Next:`; mutant M4: killed.
- `accepted`, closer, then the next ID: `tests/cli.rs:12314` passed; mutant M5 (stop after the closer): killed. Wait until closed: see lead-4 (mutant M11 survived).
- Agent list fallback after a usage limit: `tests/cli.rs:12355` passed; mutant M6 (stop at once on a limit): killed. Only when work is not done: see lead-3 (mutant M10 survived). False limits: see lead-2.
- All agents limited: `tests/cli.rs:12386` asserts `Stop: dev round 01: no agent left; agents tried: claude, codex` and `Next:`; mutant M7 (only the first agent named): killed.
- Profile role lists and agent lists: `src/loop/config.rs:997`, `src/loop/config.rs:1021` passed; mutants M8 (only the first role entry), M9 (only the first agent name), M12 (empty role list allowed): killed. `work` and `session one` take the first row: read `table_setting` in `src/loop/session.rs:338-351` (first match).
- One line per step; logs in the loop state folder: `tests/cli.rs:12237` asserts `Step:` lines and `sessions/01/log`, `sessions/02/log` under the state folder, and no log in `.blt/docs`. No mutant: the log path comes from the existing `launch_session`, not from new code.
- Same command after any stop goes on: true for one ID (`tests/cli.rs:12237`, probe below); false with a closed ID before it: lead-1.
- No change to decision, handoff or contract; no commit; no push: read `src/loop/cruise.rs` (no file writes, no git calls); `wait_session_end` (`src/loop/session.rs`) writes only `exit` and `info` in the state folder and the session record, as `work` does. No mutant: a point about absence, checked by reading.
- `blt-loop work` works as before: full test suite passed, with the existing `work` tests. No mutant: no new behavior.
- `loop/README.md` (`## Navigator`) and `loop/roles/navigator.md`: read the diff; Basic English, neutral names (`B1`, `B2`, `one`, `m1`); one small slip in lead-5.
- Note from the navigator (`Documents: PATH (none)`): every cruise test starts on a new issue with no documents and passes the fingerprint check; cruise reads `run.issue.docs` after `reload` (`src/loop/cruise.rs:145-148`, `src/loop/cruise.rs:320-326`).

First round cases:

- Files missing, unreadable, not made by the tool, empty: checked by a probe (handoff missing; handoff empty). Unreadable: not used here, because the check uses `is_file` and the same `recorded_fingerprint` as `status`, which gives `no fingerprint`.
- A command failing in the middle: checked by a probe (dev agent ends with no handoff: `not done` stop, or `usage limit`, see lead-2). Cruise writes no repository file, so there is no partial change of its own.
- Parallel work: checked by a probe: a second cruise while a session of the same issue runs is refused with `has a running run or session` and `Next: wait ... or stop ...`. Other issues changing `main`: not used here, because cruise does not merge; the closer does, with its existing rules.
- The repository (submodules, nested checkouts, renames, long histories): not used here, because cruise adds no git work; the fingerprint is the existing `fingerprint::at`.
- The system (another OS, git version, long paths, letter case): not used here, because the new code uses only existing path and process helpers; tests are `cfg(unix)`, as the other session tests.
- Run started again or stopped in the middle: checked by a probe: cruise killed during a dev session (agent sleeps 3 s); run again at once: refused (exit 2) while the session runs; run again after it ends: lead and closer run, issue `closed`. Run again with more than one ID: lead-1.

## Not verified

- Real agent logs (claude, codex, agy) on a real usage limit: what exact text they write, and if the last 32 KB holds it. Would be confirmed by a log from a real limited session.
