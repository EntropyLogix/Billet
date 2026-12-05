# Audit: B87, round 03 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B87` printed `Code:  matches the handoff (HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff aea65a8142e7 untracked e69de29bb2d1)`. Audited the worktree `/config/workspace/Billet-b87` as it is: `git diff a5e04be` (merge base with `main`), 5 changed files, no new files. `git status --short` after the audit: the same 5 files.

## Findings

No new findings. Handoff `Contract notes`: "None (no `Contract notes:` in the header)"; the header of this round has no `Contract notes:` line, so no finding.

## Verified claims

Previous decision (`round-02/decision.md`), tests read in `tests/cli.rs`:

- D1, `"rounds"` of a profile chosen with `--profile NAME`: `tests/cli.rs:13232-13238` (`work ID --profile other` → `Run:   new; contract audits: 0 of 10, review rounds: 0 of 10` and `Profile: other (`). Mutant M1 (`.supervisor.profiles[$name].rounds` → `.supervisor.profiles[.supervisor.default].rounds`): killed at `tests/cli.rs:13235`.
- D2, a `session one` run keeps the limit of the last `work` run: `tests/cli.rs:13328-13358` (`work --rounds 5`, `session stop`, `session one ID audit`, `status` → `  audits: 1 of 5`). Mutant M2 (`audits=$(run_limit)` → `audits=3` in `new_run`): killed at `tests/cli.rs:13358`.
- D3, run file without `audits=`: `loop_run_file_without_audits_key` (`tests/cli.rs:13363-13419`; `kind=one`, `limit=1` → `1 of 3`; `kind=work`, `limit=4` → `1 of 4`). Mutant M3 (drop ` && [ "$(value "${RUN_FILE:-}" kind)" != one ]` in `run_limit`): killed at `tests/cli.rs:13415`.

Contract points (diff of `loop/bin/loop` read):

- 1, profile `"rounds"` is a whole number: extra mutant M4 (`floor` → `.` in `PROFILE_ROUNDS` in `choose_roles`): killed at `tests/cli.rs:13158`. The other points of 1–3 have mutants from report 2 (M4–M9 there) and earlier rounds; the code for them did not change in this round (handoff: only tests changed; `git diff a5e04be -- loop/bin/loop` read).
- 4, 5, texts: no change in this round; checked in rounds 01–02. Text points; no mutant.

Report 2, finding 2-1 (site text): reproduced. `git ls-files | grep -v '^.blt/' | xargs grep -n -i "3 contract"` → `site/index.html:63` and `site/index.html:114` say "up to 3 contract audits" as a fixed limit. The site came to `main` in `27a3e83` (2026-12-04 21:46 UTC), after B87 was made (20:59 UTC), so contract 4 could not name it.

Gates, run by this audit in `/config/workspace/Billet-b87`:

- `cargo fmt --all -- --check` → exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0, no output.
- `cargo test --locked -q` → 11 passed, 213 passed, 0 failed; exit 0.

Mutants were made in a copy of the worktree in a temporary directory, each by one exact string replacement (pattern found once), the file restored and compared after each, each run with `cargo test --locked -q --test cli NAME -- --exact`. 4 of 4 killed.

## Not verified

- Report 2, second point: after `work ID --rounds 5` and 4 audits, a new `work ID` without `--rounds` shows `contract audits: 4 of 3`. Seen in the code (`contract_audit_limit` reads the current run file); this follows contract 1 (limit of the run) and 2. Not probed; a live run would confirm it.
