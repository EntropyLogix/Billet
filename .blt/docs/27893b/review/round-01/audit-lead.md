# Audit: B83, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff (HEAD e7a5436, diff f62f987c6ad0). No other auditor reports.

## Findings

None.

## Verified claims

- Gates in `/config/workspace/Billet-b83`: `cargo fmt --check` pass, `cargo clippy --locked --all-targets -D warnings` pass, `cargo test --locked --quiet` pass (14, 0, 61, 651 + 1 ignored, 23).
- Contract part 1 (supervisor in Devin): detection in `src/loop/session.rs:117` and `src/loop/receive/audit.rs:65`; test `loop_work_without_a_loop_file_in_devin_and_its_skill_check` passes. Wait text in `loop/roles/supervisor.md:88`. The real Devin runs in the handoff were not repeated by me (see Not verified).
- Contract part 2 (role sessions): args in `src/loop/session/process.rs` (devin branch), export in `worker.rs`, answer in `session.rs`, probe in `session.rs`; tests `loop_sessions_run_devin`, `loop_probe_runs_devin`, `devin_is_a_known_profile_agent_without_effort` pass.
- Docs and config: `loop/README.md` (26 Devin lines), `loop/roles/config.md` (8), `README.md` (3); snapshot `config/forms` passes.
- Contract notes: the issue lists none; the handoff section is empty. Nothing missing.

## First-round cases

- files missing/unreadable/empty: checked by a probe, mutant M2 (export sid dropped) fails `loop_sessions_run_devin`; the test also covers the missing export refusal.
- tool failing mid change: not used here, because the change writes no registry state; the export file is read after the run ends.
- parallel work: not used here, because each session has its own `export.json` in its own session dir.
- repository (submodules, renames, long history): not used here, because no git logic changed.
- system (OS, git, case-folding): not used here, because the change builds one argument list and reads one JSON file.
- run started again or stopped: checked by test, resume passes `--resume SID` (mutant M1 fails the test).

## Mutants (copy of the repo, tests `devin`)

| Point | Mutant | Result |
| --- | --- | --- |
| resume | `--resume` dropped | caught (`loop_sessions_run_devin`) |
| session id from export | scan returns None | caught |
| detection by `AI_AGENT` | branch removed | caught (`loop_work_..._devin_...`) |
| answer needs sid | devin removed from `needs_sid` | caught |
| model | `--model` dropped | caught (probe and run tests) |
| empty effort for devin | rule removed | caught (unit test) |
| skill path | devin path removed | caught |

Docs and text points: no mutants (not behavior).

## Not verified

- Real Devin runs (supervisor wait, export, resume): I did not repeat them; the handoff records them. A person can confirm with `blt-loop session probe devin MODEL ""`.
- `src/loop/work.rs:149`: the supervisor row for Devin has an empty `session`, because no Devin session variable is known. The contract does not ask for it. It would be confirmed if Devin shows a session variable in its shell.
- Order of detection: Devin is checked before Claude. A Claude supervisor started inside a Devin shell would count as Devin. Not reproduced; the same kind of order already exists for Codex.
- `src/loop/report/transcript.rs` has no Devin reader, so `report` shows no tokens for Devin. The contract does not ask for it.
- The branch starts at e7a5436; main is now at 10abcc7. `git rebase main` is needed before the merge.

## Cleanup

My mutant copy `/config/workspace/Billet/tmp/mut.qy39` was not deleted: the safety check refused the removal. A person can remove it.
