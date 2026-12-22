# Handoff: B263, round 02

## Summary

Fixed decision item D1 (`lead-1`) with no change in `src/`. Added `CRUISE_FAIL_IN_PROGRESS` to `CRUISE_AGENT` and two integration tests in `tests/cli.rs` that check a retry of this run's own role over its own `in progress` report (and decision for `lead`). Fixed the retry row in Evidence so it says what `loop_cruise_normal_lead_and_retry_are_not_refused` really checks.

## Changes

- `tests/cli.rs:13930-13954`: inside `CRUISE_FAIL_ONCE`, when `CRUISE_FAIL_IN_PROGRESS` is set, write templates with an empty `## Verdict` section (`in progress`) before `exit 1` for `lead` (`audit-lead.md` and `decision.md`), `gate` (`audit-gate.md`), `audit-extra` (`audit-$extra.md`), and `contract-audit` (`contract-audit.md`).
- `tests/cli.rs:81694-81724`: added `loop_cruise_retries_lead_over_own_in_progress_report`.
- `tests/cli.rs:81726-81771`: added `loop_cruise_retries_other_roles_over_own_in_progress_reports` for `contract-audit`, `gate`, and `audit-extra` (`audit-2`).
- No change in `src/`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Retry of this run's own `lead` over its own `in progress` `audit-lead.md` and `decision.md` | `tests/cli.rs:81694` `loop_cruise_retries_lead_over_own_in_progress_report` (passed; plain `Added:   B1`, no `in progress: lead`, `Run ended: 1 issue: 1 closed, 0 stopped`, 2 `lead claude` calls). |
| Case group (`contract-audit`, `gate`, `audit-{n}`): retry of this run's own role over its own `in progress` report | `tests/cli.rs:81726` `loop_cruise_retries_other_roles_over_own_in_progress_reports` (passed; plain `Added:   B1`, no `in progress:`, `Run ended: 1 issue: 1 closed, 0 stopped`, 2 calls each for `contract-audit`, `gate`, and `audit-extra`). |
| Retry row fix: normal cruise lead and retry with no report written | `tests/cli.rs:81665` `loop_cruise_normal_lead_and_retry_are_not_refused` (passed). `CRUISE_FAIL_ONCE` without `CRUISE_FAIL_IN_PROGRESS` exits before writing any file, so this test checks only a normal lead and a retry with no `in progress` report, not ownership over an `in progress` report. |
| Mutant proof for D1 | Changed `if !(own_run && this_run_owns_role(state, role_key, round)) {` to `if true {` in `src/loop/engine.rs` `external_role_in_progress`, then ran `cargo test --locked --quiet --test cli -- loop_cruise_retries_lead_over_own_in_progress_report loop_cruise_retries_other_roles_over_own_in_progress_reports`. Failed (exit 101, 0 passed, 2 failed): `loop_cruise_retries_lead_over_own_in_progress_report` panicked at `tests/cli.rs:81711:5` with `Stop: B1 round 01: in progress: lead` and `Source:` lines for `audit-lead.md` and `decision.md`; `loop_cruise_retries_other_roles_over_own_in_progress_reports` panicked at `tests/cli.rs:81756:5` with `Stop: B1 round 00: in progress: contract-auditor` and `Source: contract audit: .blt/docs/0ef6628ee1/contract-audit.md [claude, m-lead, high]`. Restored `src/loop/engine.rs` and checked matching `sha256sum` (`3296d522a281c7650c4bc3bd57699ecbf333faab8afb411f576aa2a644ee3b71`). `gate` and `audit-extra` were not run alone under the mutant because `contract-audit` stopped first. |
| Round-01 hand-lead, `wait`, `again`, running-run add, `work`, and foreign live session checks | Unchanged code in `src/`; tests at `tests/cli.rs:81544`, `81624`, `81773`, `81814`, `81870` all passed in `cargo test --locked --quiet`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0)
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed (exit 0)
- `cargo test --locked --quiet`: passed (exit 0; 14 + 0 + 91 + 953 + 23 + 0 + 0 passed, 0 failed, 1 ignored)
- `git status -s`: only `src/loop/cruise.rs`, `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/session.rs`, and `tests/cli.rs` modified; no untracked files.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: not run (Linux environment, not requested).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b263
Branch: b263-do-not-start-a-role-that-already-runs-by-hand
Fingerprint: HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 3892ce326609 untracked e69de29bb2d1
Change: a4c810eb129bdf6e08615fdec84f98300301c01f
Change base: 80a28fa35867602a3d688df8bf74bf607e9c5c64
Change tree: 3e998ec336f5b138ddaca63d14f30879b162dabd
