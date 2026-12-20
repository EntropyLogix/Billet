# Audit: B226, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matched the handoff: `HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff e802a4a108df untracked e69de29bb2d1`. I read the diff from `b137fc4`. Main was at `abf1555` during the audit. I did not move the branch or change its files.

## Findings

### lead-1 (P1) Cruise checks an unused default profile

- Kind: normal use
- Where: `src/loop/cruise.rs:1139-1172`; points 5, 7 and 10, D9 and D14.
- Problem: The early install check uses the live default profile even when the issue uses its own profile or the run's saved default table.
- Reproduce: `b226_probe_live_change_does_not_check_unused_default`: use a default with only missing `pi`, start B1 with `--profile two` (installed agents), then run `navigate cruise B1 --role lead=b`. `b226_probe_role_only_add_uses_start_snapshot`: start B1 with a working default, edit only its designer in the loop file to use missing `pi`, then add B2 with `--role lead=b`. Both are refused with `agent pi is not on PATH`.
- Expected: B1 keeps its other roles and changes its lead. B2 uses the saved default and changes its lead. Check the install state of the agents in the table each issue will use.

### lead-2 (P1) A second add can reset an issue already in the run

- Kind: normal use
- Where: `src/loop/cruise.rs:809-835,933-955`; points 10 to 13 and 17, architecture step 4.
- Problem: The command locks only issues that were already in the queue on its first read. It resets an added issue before it checks if another command added it. The reset also removes session state (`src/loop/engine.rs:1026-1031`).
- Reproduce: `b226_probe_two_adds_do_not_reset_a_live_issue`: hold B1's issue lock. Start `navigate cruise B1 B2 --role dev=b` and wait for it to reach that lock. Add B2 with another command, then release the lock. The first command prints `Changed: B1:` and `Already in the run: B2` but rewrites B2's `dev` row from `claude` to `codex` and saves `dev=b`.
- Expected: Read live membership before writing. Change B2 in place and print `Changed: B2:` without resetting it, or refuse a concurrent conflict with no partial change.

### lead-3 (P1) Failed profile change leaves mixed state

- Kind: forced failure
- Where: `src/loop/cruise.rs:958-973`; points 8, 10 and 17, D7.
- Problem: The roles and choice are replaced before the writes to `run`. A failed write leaves the new roles with the old profile and session limits.
- Reproduce: `b226_probe_failed_profile_write_does_not_change_roles`: start on profile `one`; make `run.loop-tmp` a directory, then select profile `two` with `sessions={"codex":1}`. The command fails, but `roles` lists `# choice profile two` and the new agents. `run` still says `profile=one` and has no new session limit.
- Expected: A failed change leaves the old state. A restart must see a full old or full new choice, with the session limits that match it and the same round limits.

### lead-4 (P1) A role-only change can drop every other role

- Kind: forced failure
- Where: `src/loop/cruise.rs:843-845,876-890`; points 10 and 17.
- Problem: A read error becomes an empty role table and the command does not check that this is the issue's role table.
- Reproduce: `b226_probe_missing_roles_does_not_drop_other_roles`: remove `roles`, empty it, or replace its contents with `not a roles table`. Run `navigate cruise B1 --role dev=b`. Each case returns success with only a usable `dev` row. With a directory in place of `roles`, the write fails instead.
- Expected: Refuse a role-only change when it cannot keep the other roles. Do not create or change the bad file. A directory should be refused before a write is tried.

### lead-5 (P1) Cruise loses a default with an empty name

- Kind: normal use
- Where: `src/loop/cruise.rs:716-724,773-779,1416-1425`; points 2, 7 and 14.
- Problem: The code uses an empty name to mean no default, but a profile can have an empty name.
- Reproduce: `b226_add_with_an_empty_default_profile_name`: set `supervisor.default` to `""` and put a full profile at `supervisor.profiles[""]`. Start with B1, then add B2 with no options. The start says `Profile: no default; an added issue needs --profile`. The add is refused.
- Expected: Keep this default, show that it exists, and use its saved table for B2. Do not add a rule for profile names.

### lead-6 (P2) The Agents table does not give one row per name

- Kind: normal use
- Where: `src/loop/config.rs:806-817,1111-1119`; points 1, 2 and 5, D1.
- Problem: The named-agent table shares the formatter for internal role rows. It hides names that start with `#` and treats `profile` as an internal row. An `agent` list prints more than one row for the same name.
- Reproduce: `b226_probe_config_agent_rows`: add the valid names `#backup`, `profile` and `pair`; set `pair.agent` to `["claude","codex"]`. `config --show` omits `#backup`, shows only `claude` for `profile`, and prints two `pair` lines.
- Expected: Show every valid name once, with all its agents, its model and effort, and any peak hours.

### lead-7 (P2) One config problem hides other named-agent problems

- Kind: normal use
- Where: `src/loop/config.rs:634-640,1194-1206,1230-1236`; point 5 and D14.
- Problem: A bad entry hides the `Agents:` table and prevents checks of other named entries.
- Reproduce: `b226_probe_config_bad_entry_and_missing_agent`: with `claude` installed, add an unused named `codex` that is not on `PATH`. `config --show` reports it. Add `"bad": "a"` to `agents` and run it again. It reports only `supervisor.agents.bad: not a JSON object`.
- Expected: Report the bad entry and the missing `codex` in the same `Problems:` part. Show the named agents that can be read.

### lead-8 (P2) The name-rule test misses control characters

- Kind: normal use
- Where: `tests/cli.rs:67012`, `src/loop/config.rs:261-269`; point 2 and `Done when`.
- Problem: The tests named in the handoff cover space but not a control that is not white space.
- Reproduce: In a copy, remove the control-character check from `valid_agent_name`. `loop_agents_config_show_names_and_problems` still passes.
- Expected: A named entry with a control character, such as `\u0001`, gets the bad-name problem. The test fails when this check is removed.

### lead-9 (P2) The path test misses a direct name in audit.extra

- Kind: normal use
- Where: `tests/cli.rs:66962-66985`; point 4 and `Done when`.
- Problem: The test has a missing name in a list within an extra auditor, but not a missing name given as the extra auditor itself.
- Reproduce: Read the JSON and assertions in `loop_agents_config_show_names_and_problems`. It checks `supervisor.profiles.P.audit.extra[0][1]`, not `supervisor.profiles.P.audit.extra[0]`.
- Expected: Test both paths with the full name error.

### lead-10 (P2) The extra-audit test does not prove replacement

- Kind: normal use
- Where: `tests/cli.rs:67778-67890`, `src/loop/session.rs:526-528`; point 6 and `Done when`.
- Problem: The first case lets both existing extras finish. The order test starts with no profile extras. Neither fails if `audit-3` stays in the table after `--role audit=b,a`.
- Reproduce: In a copy, make the extra removal retain all rows. `loop_cruise_audit_option_takes_one_extra_auditor` still passes.
- Expected: With two profile extras, show that the override has only one role with two entries, both at start and during a run, without stopping old sessions.

### lead-11 (P2) The round-limit test does not use the run option

- Kind: normal use
- Where: `tests/cli.rs:67358-67433`, `src/loop/cruise.rs:705-711`; point 8.
- Problem: The test the handoff names does not pass `--rounds`. It cannot tell if a later issue takes the wrong limit from its own profile.
- Reproduce: In a copy, skip the `run_rounds` override for an added issue with `--profile` on a new-format run. `loop_cruise_issue_rounds_sessions_restart_and_profile_change` still passes. On the unmodified code, `b226_add_profile_preserves_run_round_override` checks `limit=8` and `audits=8` when the issue profile says `5`.
- Expected: The committed test checks both limits when the option and added profile differ.

### lead-12 (P2) The usage-limit test does not vary the model

- Kind: normal use
- Where: `tests/cli.rs:67700-67775`, `src/loop/engine/driver.rs:1847-1850`; point 11 and D11.
- Problem: The test checks aliases and another effort, but all entries in that change use the same model. It also does not vary peak hours on the alias.
- Reproduce: In a copy, omit the model from the identity. `loop_cruise_role_lists_usage_limit_and_agent_identity` still passes.
- Expected: After a limit, another model with the same agent and effort is still tried. An alias with the same agent, model and effort remains skipped if only peak hours differ.

### lead-13 (P2) The change-output tests omit a closed issue in the queue

- Kind: normal use
- Where: `tests/cli.rs:67436-67515`, `src/loop/cruise.rs:650-655`; point 12 and `Done when`.
- Problem: The tests do not check `Closed, not changed:` or that the roles stay the same in this case.
- Reproduce: In a copy, miss the `closed` branch on the first load. The target test still passes. `rg -F 'Closed, not changed' tests` finds no assertion.
- Expected: Put a closed issue in the run and test the exact line and no change to its role state.

### lead-14 (P2) The option refusal tests miss an uninstalled named agent

- Kind: normal use
- Where: `tests/cli.rs:67055-67176,68039-68190`; point 17 and `Done when`.
- Problem: These tests check bad names and bad IDs but do not select a valid name with an uninstalled agent. The old work test checks a full entry without `--role`.
- Reproduce: In a copy, skip the install check in the new-work choice path. `loop_work_role_options_header_and_refusals` still passes. The existing `loop_work_checks_the_loop_file_and_chooses_a_profile` covers the old full-entry path.
- Expected: Assert the install refusal for a valid named override and no writes. Cover this in `work` and cruise, including a bad option after an ended run.

## Verified claims

- `cargo fmt --all -- --check`, both native and Windows `cargo clippy --locked --all-targets ... -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --offline --quiet` and `git diff --check` passed. Each full suite had 939 passing tests and 1 ignored test.
- I read the named assertions in `tests/cli.rs:66922-68364` and the changed usage and docs. The tests and source confirm name lookup in `work`, cruise, `session one` and `receive`; the work header and keep line; per-issue choices and the saved default; persisted limits; live, stopped, question and prepare-window changes; retry order; gate on and off; restart and re-add; and the checked refusal paths. `src/loop/engine/driver.rs:1707-1713` uses the lead entry for the contract auditor. Missing proof is listed in the findings.
- Files: checked by a probe for missing, empty and foreign `roles`, and for a read error with a directory at `roles` (lead-4). The config probe also checked mixed named-agent errors (lead-7).
- Failure in the middle of a change: checked by a probe that blocked the `run` write after the `roles` write (lead-3). The ended-run test checked unchanged events on an invalid choice.
- Parallel work: checked by a probe with two cruise commands in one project (lead-2). An independent change of main is not used to pick a role: the new choice path reads the issue, the saved table and the loop file, not the tip of main. I checked the diff against its merge base while main was ahead.
- Repository: submodules, nested checkouts, renames and long histories are not used here, because the changes use the existing project and state paths and do not traverse Git history or discover new checkout types.
- System: another OS, another Git, long paths and a case-insensitive file system are not used in the probes. Native tests used Linux and Git 2.43.0. Windows Clippy compiled the code, but did not run it. Named agents are keys in the loop file, not paths.
- Restart or stop in the middle: checked by `b226_add_to_old_settings` (old settings and table), the kill and restart cases at `tests/cli.rs:67358,67987`, and the stop tests in the full suite. The blocked write probe checked state left by a partial write, not a process kill between the two writes.
- Mutants caught: 1 named-entry check; 3 receive lookup; 7 saved table and no default; 8 new session limits; 9 keeping an old work run; 10 keeping earlier roles; 11 the prepare check and effort in identity; 13 stored choice; 17 unread ended events; 18 running options; 19 old table fallback. The prepare and effort cases failed because the expected session never started.
- Mutants not caught: 2 control characters (lead-8); 5 checking unused names in `config --show` (lead-7); 6 replacing extras (lead-10); 8 run override for an added profile (lead-11); 11 model in identity (lead-12); 12 closed issue handling (lead-13); 17 an installed-agent check (lead-14). These were single changes run with the tests for the named point. Point 12's output wording, points 4 and 14 to 16, and point 20 are text; no separate text mutants.
- No odd settings were left in the worktree. This round has no extra or gate audit report. There are no contract-note IDs in the issue or handoff.

## Not verified

- I did not test killing the process between profile writes, or a failed write on the second ID of a multi-ID change. The one-ID failure already proves a partial change.
- I did not run on Windows, on a case-insensitive file system, with long paths or with a second Git version.
