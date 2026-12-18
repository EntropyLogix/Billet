# Audit: B198, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop status B198` matched the handoff: HEAD `9ccdec9f0c70ed4102374ec325cc59e4d33539dc`, diff `d7f0d734bd12`, untracked `e69de29bb2d1`. The worktree stayed unchanged. No other auditor report was listed.

## Findings

### lead-1 (P2) The skill promises a step list for a pull request list

- Kind: normal use
- Where: `loop/SKILL.md:58-61`
- Problem: The new long-command text says the command prints a `Steps:` list and `Step` lines. It also covers `receive` with no number, which only lists pull requests. An agent is told to read lines that do not exist.
- Reproduce: Compare the two parts of the skill. Run `cargo test --offline --locked --test cli loop_receive_lists_open_fork_pull_requests -- --exact`. It passed: the command prints exactly two pull request rows in this test, with empty stderr.
- Expected: Say to read the progress lines when a command prints them. Do not promise them for the list form.

### lead-2 (P2) The same role has two names

- Kind: normal use
- Where: `loop/SKILL.md:3`, `src/loop/status.rs:825,1125`, `src/loop/engine/driver.rs:1405`
- Problem: The role list calls the role `gate`, and the refusal says that `the gate` cannot accept. The help and role prompt call it `gate auditor`. The role, the audit and the profile key are different things.
- Reproduce: Compare those lines with `src/loop/text.rs:7` and `loop/roles/gate.md:1`. Run `loop_gate_audit_and_status` and `loop_engine_gate_refuses_accepted_report`: their output checks show both names.
- Expected: Use `gate auditor` for the person or agent doing the audit. Keep `gate` where it is a command value, key or file name. Keep `gate audit` and `gate report` for the audit and its report.

### lead-3 (P2) The peak-hours text gives two results when all agents hit a limit

- Kind: normal use
- Where: `loop/roles/navigator.md:175-188`
- Problem: The second paragraph says cruise waits for a peak to end when there is no entry outside peak hours that has not hit a usage limit. That includes the case where all entries hit a usage limit. The first paragraph says that case ends at `no agent left`.
- Reproduce: Read the two paragraphs together. Run `loop_cruise_stops_when_all_agents_are_limited` and `loop_cruise_peak_hours_waits_for_the_replaced_agent_after_a_usage_limit`. Both passed: the first checks `no agent left`; the second checks a wait for an entry that can still run.
- Expected: Say when cruise waits for a peak to end and when it stops with `no agent left`. Do not change the engine.

### lead-4 (P2) The save refusal repeats its next step

- Kind: normal use
- Where: `src/loop/navigate/save.rs:2133-2143`, `loop/README.md:854-856`
- Problem: The rewrite makes the first line tell the agent to keep its state in an open thread. `Next:` already gives that instruction and its command.
- Reproduce: In a new scratch Git repository, run `blt init`, then run `blt-loop navigate save` with `OPENCODE=1` and no other agent markers. It exits 2. The two lines say `keep the state in open threads` and `Next: put the state in an open thread with ...`.
- Expected: Give the reason once and leave the next step to `Next:`. Keep the README and refusal test in step with the output.

### lead-5 (P2) The work header does not mark the two stop names

- Kind: normal use
- Where: `src/loop/work.rs:422`
- Problem: `answers preparation and auditors stops itself` reads as a group of words, not two exact stop names. The role prompt names `preparation` and `auditors` as labels. The header also does not say what the supervisor asks the person about.
- Reproduce: Compare the header in `loop_work_without_a_loop_file` with `loop/roles/supervisor.md:24-51`.
- Expected: Name the two stops clearly and say that the supervisor asks the person at other stops. Keep the choices and commands as they are.

### lead-6 (P2) The refusal prints an incomplete answer

- Kind: normal use
- Where: `src/loop/answer.rs:258`
- Problem: `takes only auditors=.` can be read as asking for a blank value, and the refusal does not name the valid values. This text was added since v1.5.2 and was left as it was.
- Reproduce: Run `loop_engine_preparation_stops_and_answers`. The test at `tests/cli.rs:58912` checks that wording and a `Next:` line with `auditors=lead|extra`.
- Expected: Make clear that `auditors` is the only key for this stop and that the choices are `lead` and `extra`. Do not change the accepted answers.

## Verified claims

- `git diff HEAD` and the handoff give a list of the rewritten role and CLI texts. `git diff v1.5.2 -- loop/templates src/instructions.rs` was empty. The two supervised texts are used in different places. `README.md` and `loop/README.md` keep shared wording in step with the role and CLI text; keep only those related doc edits.
- `git diff HEAD -- src tests` showed only text edits. The gate result producer and its reader use the same new text. The gate role name goes to the header; the key, file names and routing stay the same. Test changes are to expected text; a JSON check found only `stdout` string changes in the ten snapshots. No behavior change found.
- `cargo fmt --all -- --check`, `cargo clippy --offline --quiet --locked --all-targets -- -D warnings`, `cargo test --offline --quiet --locked`, and `cargo +1.89 test --offline --quiet --locked` passed. Each full test pass had 801 CLI tests pass, 1 ignored, and 23 prompt tests pass. `git diff --check HEAD` passed. The sync test named in the handoff also passed alone.
- Reran `loop_review_loop`, `loop_gate_`, `loop_engine_`, `loop_navigator_`, `loop_work_` and `loop_session_one_runs_one_role`. Read the assertions for the refusal and `Next:` lines, gate header and failed stop, round kind, work header, and stopped cruise run.
- Files: checked by a probe. The scratch save call refused with no transcript or prior notes; `loop_navigator_save_refuses_other_agents_and_lists_none` checks that there is no saved state. `loop_review_loop` checks the missing decision heading and its repair command. Unreadable or foreign decision files are not used here, because the rewrite does not change which files it reads or accepts.
- Tool failure part way through: checked by a probe. `loop_receive_rechecks_dirty_files_before_fast_forward` passed. The changed nested checkout line follows the failure check; the patch does not move or add any writes.
- Parallel work: checked by a probe. The engine tests passed, including agent slots shared by two issues and the close lock. Same worktree status before and after the probes.
- Repository: checked by a probe. The nested checkout tests and `loop_closer_conflict_gitlink_checkout_keeps_ignored_file` passed. Long history is not used here, because no revision lookup or history walk changes. The sync probe also exercised work from two checkouts; it did not reproduce the rename in the handoff.
- System: not used here, because no OS, Git version, path or case lookup changes. Tests ran on Linux with Git 2.43.0.
- Restart or stop: checked by a probe. `loop_engine_session_stop_removes_cruise_queue_id` checks that the stopped issue leaves the queue and gets both restart commands on its `Next:` line. The engine tests also cover resume after answers.
- Mutants: in a scratch copy, changing the `accepted` gate report result to `no findings` was caught by `loop_engine_gate_refuses_accepted_report`. Changing only the immediate stop hook did not change the tested result: the later `gate_accepted` checks at `src/loop/engine/driver.rs:1013,1685` still stop it. No other mutant: the remaining points are about text, including the kept stop commands.

## Not verified

- The handoff did not save its list of all texts it read, so I could not check what it read beyond the list of rewrites. The unchanged examples above are enough to show that the sweep is not done.
- The first Rust 1.89 full run failed in `loop_lookup_multi_close_locates_once` at `tests/cli.rs:30294` with empty stderr. The exact test and the full run passed on retry. The cause and any link to this text change were not found.
- I did not see the earlier sync failure on this tree, so I could not confirm its cause.
