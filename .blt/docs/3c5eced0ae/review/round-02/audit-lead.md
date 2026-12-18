# Audit: B198, round 02 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `9ccdec9f0c70ed4102374ec325cc59e4d33539dc`, diff `d9c8f8fc2d60`, untracked `e69de29bb2d1`. No other auditor report was listed.

## Findings

### lead-1 (P2) The skill still asks for lines the pull request list does not print

- Kind: normal use
- Where: `loop/SKILL.md:66-72`.
- Problem: The new list form shares the instruction to show `Verdict:` and `Next:`. A reader can take that to mean they must give those lines for the list.
- Reproduce: Compare the receive paragraph with `loop_receive_lists_open_fork_pull_requests`. The test passed; `tests/cli.rs:47504-47508` checks empty stderr and exactly two pull request rows.
- Expected: Tell the agent to show the list as printed. Include `Verdict:` and `Next:` only when printed. Keep the fix for progress lines.

### lead-2 (P2) The peak-hours text still gives different rules for one wait

- Kind: normal use
- Where: `loop/roles/config.md:60-65`, `loop/roles/navigator.md:175-189`, `loop/README.md:787-795`.
- Problem: The config prompt says cruise takes the next entry outside peak or waits. It does not rule out entries that hit a usage limit. The navigator and README do, but say cruise waits and then starts the entry, even when the peak ends with no free place. The navigator also gives the same `no agent left` rule twice in a row.
- Reproduce: Run the CLI tests `loop_cruise_peak_hours_waits_for_the_replaced_agent_after_a_usage_limit`, `loop_cruise_stops_when_all_agents_are_limited` and `loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place`. All passed. The first two check a wait for an entry that did not hit a limit and a stop when none remains. The third puts a second issue in the only place and moves the clock past the peak. The lead still waits for the place (`tests/cli.rs:15289-15300`).
- Expected: Keep one rule in all three texts. Say when cruise waits for a peak, that a start still needs a free place, and when it stops with `no agent left`. Say the stop rule once per text. Change no code that picks or starts agents.

### lead-3 (P2) The navigator tells agents without a session reader to load a saved state

- Kind: normal use
- Where: `loop/roles/navigator.md:41-45`.
- Problem: The new low-context instructions always say to run `save` and tell the person to run `load N`. For an agent without a session reader, `save` refuses and gives no number. The prompt names no other way to go on, though the refusal's `Next:` does.
- Reproduce: In a new scratch Git repository, run `blt init`, then `blt-loop navigate save 'Test next session'` with `OPENCODE=1` and no other agent markers. It exits 2 and prints `blt-loop: no session reader for opencode.` Its `Next:` says to put the state in an open thread and start a new navigator session. `blt-loop navigate load` then lists no saved states. The seven `loop_navigator_save` tests also passed.
- Expected: Use `load N` only after `save` prints a number. With no session reader, use the open thread and start the new session without `load N`. Keep the refusal and its `Next:` as they are.

## Verified claims

- D1: `loop/SKILL.md:58-61` now says to read progress lines if printed. The list test passes. The separate receive paragraph still needs lead-1.
- D2: The skill, gate prompt, help, header, and refusal and repair text now name the role `gate auditor`. `loop_gate_audit_and_status` checks the header and refusals (`tests/cli.rs:10160,10284`); `loop_engine_gate_refuses_accepted_report` checks the step and failed stop (`tests/cli.rs:60349-60357`). Both passed. The role key, audit and report names stay the same.
- D3: The two cases named in the handoff now have separate results in the navigator text. Both named tests passed, and all 20 `loop_cruise_peak_hours` tests passed. The same wait needs the text fixes in lead-2.
- D4: The OpenCode save probe printed the reason once and left the next step to `Next:`. `loop_navigator_save_refuses_other_agents_and_lists_none` passed and checks exit 2, the reason, `Next:` and the empty list at `tests/cli.rs:51978-51992`. The new issue is in the role text, not the refusal.
- D5: `loop_work_without_a_loop_file` passed. Its header check at `tests/cli.rs:13257` names `preparation` and `auditors` and says the supervisor asks the person at other stops. This agrees with step 3 in `loop/roles/supervisor.md`.
- D6: `loop_engine_preparation_stops_and_answers` and `loop_engine_auditors_after_preparation_and_first_part` passed. The refusal and `Next:` checks at `tests/cli.rs:58917,58997` name the one key and both values. The answer rules did not change.
- `git diff HEAD` matches the list of rewrites in the two handoffs. `git diff v1.5.2 -- loop/templates src/instructions.rs` was empty. Keep the README edits that match changed role or command text. No broader README work is needed.
- In the source diff, the gate step result changes in both the place that sets it and the place that tests it. Other changes are prompt or output text. The test diff changes expected text only. A JSON check found changes only to `stdout` in the ten changed snapshots. No change in behavior found.
- The README development gates passed: `cargo fmt --all -- --check`, `cargo clippy --offline --quiet --locked --all-targets -- -D warnings`, `cargo test --offline --quiet --locked` and `cargo +1.89 test --offline --quiet --locked`. Both full runs had 801 CLI tests pass, 1 ignored, and 23 prompt tests pass. `git diff --check` passed.
- No new mutants: D1-D6 change text. The cases in the findings were checked by CLI tests or a direct probe. No behavior test changed in this round.

## Not verified

- I could not confirm what the handoffs read beyond the changes they list. Round 02 says it skipped Rust strings of one to three words. The findings show that the sweep still missed changed text.
