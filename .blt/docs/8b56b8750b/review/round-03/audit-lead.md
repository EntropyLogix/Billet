# Audit: B186, round 03 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-loop audit B186`: matches the handoff (HEAD `59357a9e4261248d96deb0eb3673b006910871fa`, diff `db471db34402`, untracked `441e26ddc6de`). Worktree: `/config/workspace/Billet-b186`. I read the full diff from that HEAD, the new file `src/loop/peak.rs`, and the driver code around it.

The probes are temporary CLI tests with the agent shims, added to a copy of the worktree. Clock: `BLT_LOOP_TEST_NOW=2026-12-21T01:30:00Z`. "In peak" means `peak_hours` `mon-fri 01:00-04:00`.

## Findings

### lead-1 (P1) Two extra auditors in peak print the wait line again on every tick

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1459-1468` (`peak_role_entry`), called in a loop for all extra auditors at `src/loop/engine/driver.rs:1181`
- Problem: the issue has one `waiting-peak` value, and it holds the role key. With two extra auditors in peak, each one replaces the value of the other, so each tick (100 ms) prints both lines again. A 3 hour peak gives more than 100,000 lines. `navigate cruise` prints every event since the last call, so they all go to the navigator. The contract says "prints one line".
- Reproduce: profile with `audit.extra` = `claude` in peak and `codex` in peak; preparation note `auditors extra`; run `navigate cruise B1` at the clock above. Result 5 s after the first wait line: 92 lines with `waits until` in the events file, `audit-2` and `audit-3` in turn.
- Expected: one wait line for each waiting role and wait time, also when more than one auditor waits.

### lead-2 (P2) An issue with a running auditor gives its place away when another auditor waits for peak

- Kind: normal use
- Where: `src/loop/engine/driver.rs:310-312` (`issue_waiting_peak`), `src/loop/engine/driver.rs:329` (`issue_active_place`)
- Problem: `issue_waiting_peak` does not look for a running session; `issue_waiting_close` does. When `audit-2` runs and `audit-3` waits for peak, the issue takes no place, and cruise starts one more issue than `--parallel` permits. `loop/README.md` says "Cruise runs up to N issues at the same time".
- Reproduce: `audit.extra` = `claude` free and `codex` in peak, `CRUISE_SLEEP=audit-extra:8`, `navigate cruise B1 B2 --parallel 1`. While `audit-2 B1` runs, B2 starts `dev` and goes on until it is closed. Control: the same run with no `peak_hours` shows `B2  waits for a free place`.
- Expected: an issue with a running session takes a place, also when another of its roles waits for peak.

### lead-3 (P2) A usage limit of the next agent stops the issue, and the agent in peak is named as tried

- Kind: normal use
- Where: `src/loop/engine/driver.rs:746-764` (`process_completed`), with the launch entry from `src/loop/engine/driver.rs:1514-1521`
- Problem: in peak, cruise goes past entry 1 and starts entry 2. When entry 2 ends with a usage limit, the next entry is 3, so cruise stops with `no agent left`. Entry 1 never ran, but the stop says it was tried. The contract says that cruise waits until the peak ends when no agent is free.
- Reproduce: `dev` = `claude` in peak, then `codex` free; `CRUISE_LIMIT=dev:codex`; `navigate cruise B1`. Output: `Stop: B1 round 01: no agent left`, `Agents tried: claude, codex`. `cruise-calls` has only `dev codex B1`.
- Expected: cruise waits for the end of the peak of `claude` and prints its wait line; `no agent left` comes only when every entry ran to a usage limit, and `Agents tried` names only agents that ran.

### lead-4 (P3) The close-wait line names the agent in peak, not the agent that will start

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1226` and `src/loop/engine/driver.rs:1258`
- Problem: both places take the agent from the saved entry, not from the entry that the peak check found.
- Reproduce: `closer` = `claude` in peak, then `codex` free; `CRUISE_SLEEP=closer:4`; `navigate cruise B1 B2 --parallel 2`. Output: `Step: closer B2, agent claude, round 01, waits for the close of B1`, then `Step: closer B2, agent codex, round 01, started`.
- Expected: the close-wait line names `codex`.

## Verified claims

- Gates, run by me in the worktree with the default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0.
- `cargo +1.89 test --locked` (also a gate in `README.md:789`, not in the handoff) exit 0. Both test runs: 14, 0, 68, 747 (746 passed, 1 ignored), 23, 0, 0.
- Previous decision D1 (a closer peak wait prints no close-wait line): the peak check is before `busy_holder` and `acquire_run` (`src/loop/engine/driver.rs:1195-1211`); `table_row` in `src/loop/cruise.rs` shows the peak wait before the close wait. I read the assertions in `loop_cruise_peak_hours_close_wait_releases_the_close_lock` (`tests/cli.rs:13973`): they check the wait line, no close-wait line for B1 or B2, the table row and the close of B2. The test passes in the full suite.
- Contract tests: the tests at a fixed clock check start before, in and after peak, the next agent, the wait, the switch, and a role that started before the peak. I read their assertions; they pass in the full suite. No test has extra auditors with `peak_hours`, or a usage limit of the agent that replaced one in peak (lead-1 to lead-3).
- Text: `loop/README.md` (`## Navigator`), `loop/roles/navigator.md` and `loop/roles/config.md` describe the key, the next agent, the wait, the switch and "cruise only" in Basic English.
- Report 2 has the verdict `accepted` and no findings. My probes do not confirm that verdict: lead-1 to lead-4 are in code it audited.
- `Contract notes`: none in the handoff, and the contract has no such IDs.

## Not verified

- The D1 mutant: I did not run it. The permission check of my session denied the command that changed the source in the copy. The handoff and report 2 both say the test catches it. To confirm: remove the peak check at `src/loop/engine/driver.rs:1195-1211` in a copy and run the D1 test.
- Extra auditors with the first in peak and the second free: from the code, the start of the second clears `waiting-peak` (`src/loop/engine/driver.rs:1601`), so the wait line of the first is printed again later. The probe was in the same denied command. To confirm: run that profile and count the wait lines.
- A real clock that crosses the end of a peak in one driver process; the tests start the driver again at the next clock.
- Windows and macOS.
