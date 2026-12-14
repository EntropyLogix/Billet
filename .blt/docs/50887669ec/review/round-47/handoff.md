# Handoff: B129, round 47

## Summary

Stage 13a: record prompt output from `v1.5.0` and check it against the
shell and Rust hand-off. No product code or prompt text changed. The
stage 13 commit was `b7a5f2f` before this work began.

## Changes

- Add three recorded cases and extend five. Keep the earlier goldens
  that already record prompt paths. No new `written` case.
- The native test stub saves bytes from stdin, the last argument, or the
  argument after a flag. The normal golden replay checks the full bytes.
  The new receive files use the existing named commit rules.
- Add a coverage test that lists the prompt sources on disk. Each source
  must have a recorded witness. Each `{{NAME}}` in a rendered source
  must have a value that matches the witness.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: README, config, invoke, navigator | `flow/forms` call 0 equals the whole loop section. `config/forms`, `config/json-encoding`, and `config/unix-profiles-diagnostics` cover the config output and profile problems. `invoke/files` calls 1–15 cover a missing file, no key, `off`, `here`, `session`, and bad input. `navigate/start` and `navigate/place` show the role with different notes places and states. |
| D1: contract roles, checkout and worktree | `design/lifecycle` calls 0–5 record `design`, `arch` and contract `audit`, with new and existing documents. `design/worktree` calls 0–2 run the three roles with worktree set. `audit/rollover` records the template writes with and without a previous audit. |
| D1: developer and review rounds | `dev/checkout` calls 3, 7 and 8, and `dev/worktree` calls 0, 1, 9 and 15–18 cover new work and fixes, the recorded and made worktrees, and a prior decision or no decision. `audit/review-checkout` and `audit/review-worktree` cover lead, automatic extra and explicit extra in first and later rounds. `audit/review-worktree` call 7 reads the rendered lead, extra and decision files with `status B1 01`; the template headings are not reported as findings or changes. |
| D1: closer and archive | `close/main` calls 0–1 and `close/main-gates` call 2 show the two main steps and the gate rerun. `close/branch` calls 0, 2 and 7 and `close/branch-gates` call 0 show the four branch steps. `archive/lifecycle` calls 0–5 cover archivist, archive audit with one or more IDs, and valid summary headings for `archive --finish` and `close`. `archive/refusals` call 14 and `close/archive-routing` calls 0 and 2 show the rendered title in the refusal. The `archive` output still names the summary template path; E7 waits for stage 14. |
| D1: supervisor and skill paths | `work/run` records a new run, an attached run and a restart. `work/profile` records a selected profile. `work/skill-paths` calls 0–3 record missing skills for the three agents, both Antigravity paths, the Claude override and a run after the skills are found. `config/json-encoding` call 0 names all four default paths. The release does not print the body of `SKILL.md`; the recorded witnesses are its paths. |
| D1: session prompts | `session/launch-prompts` calls 0–2 save the Codex and Antigravity combined arguments and the Claude system argument from `session start`. Calls 3–5 record `session one` with `here` and `session`, no extra, explicit extra and automatic extra. Calls 2, 4 and 5 create `audit-2.md` in rounds 02, 01 and 02. Calls 6–8 save the `_run resume` user argument for Claude, Codex and Antigravity. `session/worker` also checks the command arguments. |
| D1: receive prompts | `receive-audit/accepted-and-cache` call 0 saves the Codex and Antigravity extra prompts and the Claude lead prompt with both reports. `receive-audit/workflow` call 0 and `receive/take-accepted` call 0 save a lead-only prompt for `--audit-only` and for `receive N`. Antigravity's last argument has no final LF; the other prompts on stdin have it. `--no-audit` does not send a prompt. |
| D1: source coverage, Done when 11 | `tests/loop_golden/prompts.rs:394` checks all role and template files, `SKILL.md` and the README loop section. It checks rendered role text and template files; for `summary.md` it checks the path, printed title and headings of a summary the command accepts. This is in addition to the full byte comparison in `loop_goldens`. |
| D1: mutants | `tests/loop_golden/prompts.rs:409` drops, one at a time, the recorded role output for `designer.md`, the recorded template file for `design.md`, the skill paths, and the README loop output. Each check fails on the named source. Replacing `{{DOCUMENT}}` in `designer.md` with `{{UNRECORDED}}` fails with `no recorded value for {{UNRECORDED}}`. |
| D1: limits | Not verified: native Windows and macOS replay in this round. The new cases have no platform skip. There is no separate prompt snapshot for the no-summary `FINISH` command in a closed closer role: the step text is recorded on the review path and the existing `close/closed` cases exercise the closed finish. The Antigravity resume case checks the user argument alone; its combined system text is recorded on start. Absent installed prompt files that cause a refusal with no prompt are not new prompt cases. |
| Done when 2, 4, 10; Q3 | The Linux recorder ran for each changed recipe; the full golden suite passed, with the shell and hand-off for the new cases. The README gates and the other local checks below passed. No stage 14 work, commit, push, CI run, or install from the branch. |

## Contract notes

No contract change.

## Checks run

- `cargo fmt --all`, `cargo fmt --check`, and `git diff --check`: pass.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: pass. This is not a Windows run.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  579 passed each.
- `cargo test --locked --quiet --test cli` with no `blt` on `PATH`:
  488 passed.
- After the last two recipe-only changes: re-recorded `receive/take-accepted`
  and `session/launch-prompts`; `cargo test --locked --quiet --test loop_golden`
  passed all 33 tests and `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD b7a5f2f2414aa23754dac777f376d973cc0dcc81 diff b4b5d3442fbe untracked f1489cbc4932
