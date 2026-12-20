# Handoff: B226, round 02

## Summary

Rework fixes D1 to D14 from round 01. Install checks use only the effective
table of each issue. Add and change commands lock all add and change IDs in
one order, recheck queue membership under the lock, and never reset a live
issue. Profile changes replace the role table and run settings as one staged
write. Role-only changes refuse missing, empty, foreign or unreadable roles
files. An empty default profile name is kept as a real default. `config --show`
shows every named agent once and reports readable named-agent install problems
with other file problems. The missing tests for D8 to D14 are added. All gates
pass.

## Changes

- `src/loop/cruise.rs`: remove the early install check on the current default
  in `run`; check install only from the effective table for add and change;
  lock all add and change IDs, recheck the queue and reclassify an ID added by
  another command as a live change (D2); replace profile-change files through
  staged temp files (`replace_files`, `updated_settings`) and keep old state on
  a failed write (D3); validate a role-only change's saved table
  (`roles_denial`, `valid_role_table`) before writing (D4); store
  `default_set` and `has_default` so `""` is a real default name (D5).
- `src/loop/config.rs`: keep readable named entries for `Agents:` and add their
  install problems even when the loop file has other problems (D7); show one
  row per named agent with all agents on that row, including names `#...` and
  `profile` (D6).
- `src/loop/session.rs`: add `valid_role_table`.
- `tests/cli.rs`: fix the D6 to D14 tests and add the D1 to D5 tests.

## Evidence

| Item | Case group and tests |
| --- | --- |
| D1 effective-table install check | `tests/cli.rs:68580` `loop_cruise_unused_default_missing_agent_and_install_refusals`: start B1 on profile `two`, edit unused default `one` to missing `pi`, then a live role-only change of B1 and an add of B2 with a role-only option both succeed; B2 uses the saved default and starts with `claude`. The same test refuses `--role dev=missing` in a live run and an ended run with `agent codex is not on PATH` and unchanged roles, queue, events, offset and end file. |
| D2 add/change race | `tests/cli.rs:68693` `loop_cruise_add_race_does_not_reset_live_issue`: hold B1's issue lock, start `navigate cruise B1 B2 --role dev=b`, add B2 with another command while blocked, release the lock. The first command prints `Changed: B2:`, not `Already in the run: B2`; B2 keeps its sessions and other roles (`lead claude`), and gets `dev codex` and `# choice role dev b`. The code locks all add and change IDs sorted, then rechecks the queue under the locks. |
| D3 whole state on write failure | `tests/cli.rs:68790` `loop_cruise_failed_profile_write_keeps_state`: block `run.loop-tmp` with a directory, `--profile two` fails and the roles and run bytes stay equal to the old state; after removing the block the change works, keeps `limit=5` and `audits=5`, sets `sessions={"codex":2}`, and a kill and restart keep the same roles and run bytes. |
| D4 role-only change keeps other roles | `tests/cli.rs:68872` `loop_cruise_role_change_refuses_bad_roles_and_keeps_others`: good state keeps `lead claude` while changing `dev`; missing, empty, foreign and directory `roles` are each refused with `not valid`, leave the file as it was (or absent/directory), and do not write a new table. |
| D5 empty default profile name | `tests/cli.rs:68953` `loop_cruise_empty_default_profile_name`: default `""` profile shows `Profile:  (default)`, not `no default`; after a driver kill and restart, adding a second issue with no options succeeds and uses that default with no choice comment. |
| D6 every named agent once | `tests/cli.rs:66922` `loop_agents_config_show_names_and_problems`: full rows for `#backup`, `profile` and one `pair` row with `claude, codex`, exactly one row for `pair`. |
| D7 all named-agent problems together | `tests/cli.rs:66922` `loop_agents_config_show_names_and_problems`: with only `claude` installed, an unused named `codex` reports `- agent codex is not on PATH`; adding `"bad": "a"` reports both `- supervisor.agents.bad: not a JSON object` and the codex install problem, and `Agents:` still shows the readable `missing` row. |
| D8 control-character name rule | `tests/cli.rs:66922`: bad-name loop includes `"\u{1}"`; removing the control-character check makes it fail. |
| D9 both audit.extra name paths | `tests/cli.rs:66922`: full error at `supervisor.profiles.P.audit.extra[0]` (`q`) and at `supervisor.profiles.P.audit.extra[0][1]` (`y` from the existing list case). |
| D10 audit override replaces all extras | `tests/cli.rs:67985` `loop_cruise_audit_option_takes_one_extra_auditor`: with profile extras `a,b` at start and during a running change to `audit=b,a`, the roles file has no `audit-3`, has two `audit-2` rows (`codex` before `claude`), and the start run has exactly two `audit-extra` calls. |
| D11 run `--rounds` on added profiles | `tests/cli.rs:67487` `loop_cruise_issue_rounds_sessions_restart_and_profile_change`: start with `--rounds 8`; add an issue with profile `two` (`rounds: 9`, `sessions: {"codex":2}`); its run file has `limit=8`, `audits=8`, `sessions={"codex":2}`. |
| D12 model and peak hours in usage marks | `tests/cli.rs:67854` `loop_cruise_role_lists_usage_limit_and_agent_identity`: with `--allow-peak`, after `a` hits a limit, change to `same,model,higher,peak`; exactly three dev sessions start: `m1/low`, `m2/low`, `m1/high`; the same triple `same` and peak-only alias `peak` are skipped. |
| D13 closed issue line | `tests/cli.rs:69000` `loop_cruise_closed_issue_is_not_changed`: close an issue still in a live run, run `--role dev=b`; output contains `Closed, not changed: B1` and the roles file bytes stay unchanged. |
| D14 install refusal for named options | `tests/cli.rs:67154` `loop_work_role_options_header_and_refusals`: `work --role dev=missing` refuses with `agent codex is not on PATH`, issue stays open, no state root is made. `tests/cli.rs:68580`: live and ended cruise `--role dev=missing` refuse with the install error and no state change; ended run keeps unread events. |
| Contract items from round 01 and point 4/5/12/14/15/16/17 texts | Round-01 tests remain in `tests/cli.rs` and all pass in the full suite; the updated test lines above cover the changed display; no contract text changed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 + 75 + 833 passed, 1 ignored, 23 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; the same counts.
- `git diff --check`: exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b226
Branch: b226-choose-agents-for-each-issue-in-cruise-named-agents-and-role
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff 3fbbc5700c19 untracked e69de29bb2d1
