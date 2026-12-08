# Handoff: B105, round 02

## Summary

Fixed all four round 01 decision items for `blt-loop work`: keep `work` attached when any session has an unanswered question, validate `--profile`, the loop file, and agents before stopping the old run, return false from `contract_audit_is_next` when a needed `designer` or `architect` has no role note yet, and add tests that cover all four items and catch both surviving mutants.

## Changes

- `loop/bin/loop:6649-6656` (`contract_audit_is_next`): return 1 when `preparation` marks `designer` or `architect` as `needed, not reviewed` and that role has no role note yet (D3).
- `loop/bin/loop:6736-6755` (`role_work`): attach when any session in `$STATE/sessions` is running or has `question_pending` (D1), and move `set_value "$RUN_FILE" state stopped` after `read_loop_file` and `choose_roles` so a refused `work` leaves the running run unchanged (D2).
- `tests/cli.rs:12838-12847` (`loop_work_starts_a_new_run_at_its_limit`): test refused `work --profile bogus` keeping `state=running`, followed by valid `work --profile other --rounds 4` starting a new run and naming the stopped run (D2).
- `tests/cli.rs:13014-13213` (`loop_work_starts_a_new_run_at_its_limit_guards`): test attaching at the contract audit limit with `question_pending` and resuming with `session answer` (D1), attaching at the contract audit limit when needed `architect` has no note and starting a new run once `architect` adds a note (D3), attaching at the review limit while `01-lead` still runs (D4), and attaching after a `designer`-only fix at the contract audit limit when `architect` also owns findings, then starting a new run after `architect` adds a note (D4).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract: review limit with developer next stops old run and starts new run with `--profile` and `--rounds`; `Run:   new` and stopped line | `tests/cli.rs:12827-12858` (`loop_work_starts_a_new_run_at_its_limit` — asserts `Run:   new; contract audits: 0 of 4, review rounds: 0 of 4`, `run started {old_started} stopped at its limit of 1 review rounds`, `Profile: other (`, and `session start` starts `02-dev`) |
| Contract: contract audit limit with contract audit next stops old run and starts new run with `--profile` and `--rounds` | `tests/cli.rs:12860-12947` (`loop_work_starts_a_new_run_at_its_limit` — asserts `Run:   new; contract audits: 2 of 5, review rounds: 0 of 5`, `run started {old_ca_started} stopped at its limit of 2 contract audits`, `Profile: other (`, and `session start` starts `00-contract-audit`) |
| Contract: attaches when rounds remain or another step is next | `tests/cli.rs:12720-12726`, `12786-12825`, `12854-12923`, `12949-13009` (`loop_work_keeps_its_run_and_round_limit`, `loop_work_starts_a_new_run_at_its_limit` — asserts `Run:   attached to the run started ...`) |
| D1: attach when any session has `question_pending`; `session answer` still works | `loop/bin/loop:6737-6742`, `tests/cli.rs:13040-13067` (`loop_work_starts_a_new_run_at_its_limit_guards` — `work --rounds 5` attaches at `1 of 1` contract audits while `01-contract-audit.md` is pending, `session answer` resumes `00-contract-audit`, and `wait_for` returns `00-contract-audit: ended, exit code 0`) |
| D2: validate profile, loop file, and agents before stopping the old run | `loop/bin/loop:6743-6755`, `tests/cli.rs:12838-12855` (`loop_work_starts_a_new_run_at_its_limit` — `work --profile bogus` is refused with `no profile named "bogus"`, `run_value(&s, &key, "state")` stays `running`, and `work --profile other --rounds 4` prints `Run:   new` and `run started {old_started} stopped at its limit of 1 review rounds`) |
| D3: `contract_audit_is_next` returns false when needed `designer` or `architect` has no role note | `loop/bin/loop:6649-6656`, `tests/cli.rs:13069-13127` (`loop_work_starts_a_new_run_at_its_limit_guards` — with `preparation: designer needed, architect needed, contract audit needed`, `no findings` at `1 of 1`, and only `designer` noted, `work` attaches; after `architect` notes, `work --profile other --rounds 5` prints `Run:   new` and `run started {old_prep_started} stopped at its limit of 1 contract audits`) |
| D4: catch running-session and `designer architect` partial-fix mutants | `tests/cli.rs:13129-13212` (`loop_work_starts_a_new_run_at_its_limit_guards` — attaches while `01-lead` runs at `1 of 1` review rounds; attaches after `designer` alone notes a fix when `architect` also owns findings at `1 of 1` contract audits, then starts a new run after `architect` notes a fix). Mutant probes in `tmp/mutant-probe` (removed after): dropping `session_running "$dir" ||` in `role_work` failed `loop_work_starts_a_new_run_at_its_limit_guards` (exit 101, `Run:   new` instead of attached); dropping the `designer architect` partial-fix check in `contract_audit_is_next` failed the same test (exit 101, `Run:   new` instead of attached) |
| README gates | `sh -n loop/bin/loop` (exit 0), `cargo fmt --all -- --check` (exit 0), `cargo clippy --locked --all-targets -- -D warnings` (exit 0), `cargo test --locked --quiet` (exit 0: `src/lib.rs` 13 passed, `src/main.rs` 0 tests, `tests/cli.rs` 333 passed, doc-tests 0 tests) |

## Contract notes

None.

## Checks run

- `sh -n /config/workspace/Billet-b105/loop/bin/loop` — exited 0
- `cargo fmt --all -- --check` — exited 0
- `cargo clippy --locked --all-targets -- -D warnings` — exited 0
- `cargo test --locked --quiet` — exited 0 (`src/lib.rs`: 13 passed, 0 failed; `src/main.rs`: 0 tests; `tests/cli.rs`: 333 passed, 0 failed; doc-tests: 0 tests)
- Mutant probes in `/config/workspace/Billet-b105/tmp/mutant-probe` (deleted after) running `cargo test --locked --test cli -- loop_work_starts_a_new_run_at_its_limit_guards --exact` — Mutant A (drop `session_running "$dir" ||`) exited 101 (FAILED); Mutant B (drop `designer architect` partial-fix block) exited 101 (FAILED)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b105
Branch: b105-start-a-new-run-when-work-meets-a-run-at-its-round-limit
Fingerprint: HEAD 90f21c6495ffe0cc8c1f7f747986a32c69bf892b diff 1202c8f9e429 untracked e69de29bb2d1
Change: dfb2d63d79b7ca6ae94b811b9ec2faee4793ef5e
