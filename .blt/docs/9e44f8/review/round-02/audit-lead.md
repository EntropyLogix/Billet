# Audit: B87, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B87` printed `Code:  matches the handoff (HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff 198d1c01ebb5 untracked e69de29bb2d1)`; `blt-loop status B87` printed the same after the mutants. Worktree `/config/workspace/Billet-b87`; changes not committed in `loop/README.md`, `loop/bin/loop`, `loop/roles/config.md`, `loop/roles/supervisor.md`, `tests/cli.rs` (`git status --short`). Mutants ran in a copy in a temporary directory with its own build (the tests read `loop/bin/loop` from `CARGO_MANIFEST_DIR`, `tests/cli.rs:7423`); the copy is deleted.

## Findings

No new findings. The 3 findings of report 2 are reproduced (see below). The handoff header has no `Contract notes:`, and the handoff says `None`: no finding for contract notes.

## Verified claims

Gates (in the worktree, commands run): `cargo fmt --all -- --check` → exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0, no output; `cargo test --locked -q` → 11 passed, 212 passed, 0 failed.

Previous decision (diff read, `git diff loop/bin/loop`):

- D1: `PROFILE_ROUNDS` uses `floor` (`loop/bin/loop:2949`); `PROFILES_FILTER` prints `\($p.rounds // 3 | floor)`; the check refuses values that are not whole. `config --show` with an invalid file does not run `PROFILES_FILTER` (`loop/bin/loop:1036-1044`), so `"3" | floor` cannot fail there. Done.
- D2: the `go to dev` check uses `"$(run_limit)"` (`loop/bin/loop:3473`). Done (mutant of report 2 and handoff).
- D3: `role_status` calls `state_dir` before `contract_audit_limit`; `new_run` keeps `run_limit` for a `one` run. Done for the "else 3" case; the "last `work` run" case has no test (2-2).
- D4: `loop/roles/supervisor.md:48-50` names one N. Done.

Mutants (mine, in the copy):

- 2-1 mutant `.supervisor.profiles[$name].rounds` → `.supervisor.profiles[.supervisor.default].rounds`: `cargo test --locked -q --test cli loop_rounds_limits_each_loop` → `1 passed`. Not caught: 2-1 reproduced.
- 2-2 mutant `audits=$(run_limit)` → `audits=3` in `new_run`: `--test cli loop_status_audit_limit` → `1 passed`. Not caught: 2-2 reproduced.
- 2-3 mutant: drop ` && [ "$(value "${RUN_FILE:-}" kind)" != one ]` in `run_limit`: `--test cli loop_` → `122 passed`. Not caught: 2-3 reproduced.
- Item 3: `work` header limit `$(contract_audit_limit)` → `$(run_limit)` (drops the extra audits): `--test cli loop_` → 2 failed. Caught.
- Item 1: profile `"rounds"` before `--rounds` (order swapped): `loop_rounds_limits_each_loop` → failed. Caught.

Points without mutants: items 4 and 5 and D4 are text (diff read: README, supervisor, configurator, `work` help say that `--rounds` limits each loop on its own; Basic English, one meaning).

## Not verified

- `cargo +1.89 test --locked` was not run.
- `work --rounds 10000` is taken (`loop/bin/loop:3800-3802`, the check is from `main`), while a profile `"rounds"` must be at most 9999. The contract gives no upper bound; see the rejected point in the decision.
