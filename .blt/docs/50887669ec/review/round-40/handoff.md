# Handoff: B129, round 40

## Summary

Ported Stage 12 (`blt-loop receive N` and `blt-loop receive N --no-audit`, plus `Mode::Take` author-comment and CI-wait deadlines in Rust) to `blt-loop` in Rust, recorded Stage 12 `receive/` goldens from `v1.5.0`, enabled unconditional `receive` hand-off in `loop/bin/loop`, updated `tests/cli.rs` under G7 without `rbin/date`, and added CLI tests for mid-take timeouts and signal cleanup. Also fixed two Stage 11 bugs exposed under `Mode::Take` and reflog cleanup (`candidate::no_edit` missing `author_comment` in non-audit-only mode, and `audit::prune_reflog_clear` inverting `!non_worktree_ref`).

## Changes

- `src/loop/receive/take.rs`: new module porting `build_changes_comment`, `changes_needed_take`, `post_pr_comment`, `list_runs`, `parse_workflow_runs`, `run_identity`, `proven`, `ci_check`, `ci_inspect`, `wait_ci`, `ci_verify`, `pr_checks`, `evaluate_pr_checks`, `lease_push`, `wait_own_pushed_head`, `fetch_base`, `merge_and_confirm`, `ff_line`, `ff_stop`, `check_main_ff`, `fast_forward_main`, plus unit tests (`build_changes_comment_handles_key_and_non_key_cases`, `evaluate_pr_checks_deduplicates_statuses_case_insensitively`, `parse_workflow_runs_checks_shape_and_total_count`).
- `src/loop/receive.rs`: added `mod take;`, new `Receive` state fields (`now_created_at`, `now_merge_commit_sha`, `deadline`, `ci_unclear`, `approved_runs`, `merged`, `merge_sha`, `audit_line`), `extract_ci_wait_seconds` + unit test, `timed_out` deadline message, `cleanup` deadline clear, full `execute()` take/no-audit flow, and removed `Mode::AuditOnly` restriction in `run()`.
- `src/loop/receive/exec.rs`: added `run_timed_cmd_until`, `origin_unchanged`, `gh_api_paginate`, `gh_api_pages`, `parse_json_pages` + unit test; applied `self.deadline` cap in `git_run`, `git_in_dir`, `gh_run`, and `blt_in`.
- `src/loop/receive/preflight.rs`: exported `check_whole_id` and `check_live_pr`, recorded `now_created_at` and `now_merge_commit_sha` in `check_pr`, added `self.merged` `ff_stop` handling in `check_main_operation` and `check_main_changes_with`, and extracted `find_running_session_key` from `check_main_sessions`.
- `src/loop/receive/candidate.rs`: added `author_comment` for non-audit-only `no_edit` stops (reusing `read_trimmed_stdin_line` and `post_pr_comment`).
- `src/loop/receive/audit.rs`: removed `#[allow(dead_code)]` on `extract_findings` and fixed `!non_worktree_ref` in `prune_reflog_clear`.
- `src/loop/json.rs`: added `J::arr(&self) -> Option<&[J]>`.
- `loop/bin/loop`: enabled unconditional `receive` hand-off to `BLT_LOOP_RUST` when set.
- `tests/loop_golden.rs`, `tests/loop_golden/{recipe,stub,stubs}.rs`: added `StubReply.git_push`, runtime `${REF:<repo>|<ref>}` expansion (`|`), `<commit:...>` tokens in `file:` normalizers, and `${PIN:...}` expansion in setup `git`/`blt` steps.
- `tests/golden/loop/receive/{usage,merge-settings,take-accepted,rebase-push-and-wait,changes-needed,ci-gates,merge-and-ff}/{recipe,expected}.json`: 7 recorded goldens from `v1.5.0` with `ported: true`.
- `tests/golden/loop/receive/no-jq/{recipe,expected}.json`: E1 written golden with `PATH` containing only `loop/bin` and `work/tools` (`git`, `blt`, `gh`, `claude`, `codex`, `agy`).
- `tests/cli.rs`: G7 update to `loop_receive_ci_wait_uses_loop_file` (removed `rbin/date`, `date-late`, `date-deadlines`; tests real 1s `ci_wait_seconds` timeouts for `1`/`1.0`/`1e0` and default 1800s non-expiry on poll #2), plus `loop_receive_take_timeouts` (with `rbin/awk` shell-fallback poison on push, plus timeouts for push, CI wait, CI approve, merge, and fast-forward fetch) and `loop_receive_signal_during_take_cleans_up`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Usage, argument parsing, `--no-audit`/`--audit-only` | `tests/golden/loop/receive/usage/recipe.json` (shell + handoff); `tests/cli.rs:36695` (`loop_receive_invoke_and_install`) |
| Merge settings & `workflow_id` gates | `tests/golden/loop/receive/merge-settings/recipe.json` (shell + handoff); `tests/cli.rs:34989` (`loop_receive_ci_and_merge_gates`) |
| Take accepted, `--no-audit`, `action_required` approval, merge record, ff | `tests/golden/loop/receive/take-accepted/recipe.json` (shell + handoff); `tests/cli.rs:32707` (`loop_receive_merges_a_fresh_issue_pull_request`) |
| Rebase candidate, maintainer-edit guard, `lease_push`, `wait_own_pushed_head` | `tests/golden/loop/receive/rebase-push-and-wait/recipe.json` (shell + handoff); `tests/cli.rs:35817` (`loop_receive_reuses_audit_after_no_audit_push`) |
| `changes_needed_take`, `build_changes_comment`, author comment | `tests/golden/loop/receive/changes-needed/recipe.json` (shell + handoff); `src/loop/receive/take.rs:1150`; `tests/cli.rs:33571`, `tests/cli.rs:36799`, `tests/cli.rs:36915`, `tests/cli.rs:37014` |
| CI gates (`list_runs`, `run_identity`, `proven`, `ci_check`, `ci_inspect`, `wait_ci`, `ci_verify`, `pr_checks`) | `tests/golden/loop/receive/ci-gates/recipe.json` (shell + handoff); `src/loop/receive/take.rs:1174`, `src/loop/receive/take.rs:1244`; `src/loop/receive/exec.rs:899`; `tests/cli.rs:34989` |
| `fetch_base`, `merge_and_confirm`, `fast_forward_main`, `ff_stop` | `tests/golden/loop/receive/merge-and-ff/recipe.json` (shell + handoff); `tests/cli.rs:34189`, `tests/cli.rs:34249`, `tests/cli.rs:34296`, `tests/cli.rs:34338` |
| E1 no shell tools (`jq`/`awk`/`sed`/`date`/`mktemp`/`timeout`) | `tests/golden/loop/receive/no-jq/recipe.json` (`written`); `tests/cli.rs:40429` (`rbin/awk` poison in `loop_receive_take_timeouts`) |
| Real Rust `ci_wait_seconds` deadlines (G7) | `tests/cli.rs:36561` (`loop_receive_ci_wait_uses_loop_file`); `src/loop/receive.rs:907` |
| Mid-take timeouts (push, CI wait, CI approve, merge, ff) & signal cleanup | `tests/cli.rs:40400` (`loop_receive_take_timeouts`), `tests/cli.rs:40607` (`loop_receive_signal_during_take_cleans_up`) |

## Contract notes

- Written golden (`E1`): `tests/golden/loop/receive/no-jq/` (`source: "written"`, expected copied from `take-accepted/expected.json` call 0 without `Approved CI: 555\n`) — shell fallback requires `jq` in `role_receive`, so `Mode::Rust` runs with `PATH` limited to `loop/bin` and `work/tools` (`git`, `blt`, `gh`, `claude`, `codex`, `agy`).
- Ungoldened refusals: (1) local repo / `cleanup` OS write/dir creation errors (`git hash-object` local init error, `merge.md` write warning, OS temp dir failure) — OS fault injection not mocked in golden recipes; covered via direct inspect/unit behavior and CLI tests (`loop_receive_signal_*`); (2) OS `kill(2)` process-group kill & `SIGINT`/`SIGTERM`/`SIGHUP` interrupted system sleep — tested live in `src/loop/receive/exec.rs:745` and `tests/cli.rs:40607`; (3) mid-take 124 timeouts (`lease_push`, `wait_ci`, `approve`, `gh pr merge`, `fast_forward_main` fetch) — tested via `exit 124` shims in `tests/cli.rs:40400`.
- G7 test edits: `tests/cli.rs:36561` (`loop_receive_ci_wait_uses_loop_file`) previously wrote `rbin/date` (`date-deadlines`, `date-late`) to drive `RECEIVE_DEADLINE` in shell. Removed `rbin/date` and `date-deadlines`/`date-late`; updated it to test real 1s `ci_wait_seconds` timeouts (`1`, `1.0`, `1e0`), default 1800s non-expiry via poll #2 transition in `rbin/gh`, and `900`/`900.0`/`9e2` parsing in `src/loop/receive.rs:907`. No other `receive` tests shimmed `date`, `timeout`, `jq`, `awk`, or `sed`.
- Git/gh option parity & stderr visibility: verified `lease_push` runs `git_in_dir(wt, ["push", "--porcelain", ...])` without `-C` (matching `v1.5.0`), `fetch_base` and `fast_forward_main` pass `--no-tags --no-recurse-submodules`, `gh pr merge` passes `--rebase --match-head-commit`, `gh pr comment` passes `--repo ... --body ...`, and failure stderr lines are surfaced via `safe_line(&out.stderr)` (with `ff_stop` on `fast_forward_main` fetch/merge failures).
- Mutant checks (all run in temporary worktree `tmp/mut-check` with `tmp/` cleaned up afterward; mutants 1–5 in run prior to adding `parse_workflow_runs`, mutants 6 & 9–12 in run after):
  1. `loop/bin/loop` gate `receive` hand-off on `--audit-only`: caught by `loop_receive_take_timeouts` (`rbin/awk` poison).
  2. `src/loop/receive.rs` `extract_ci_wait_seconds` always return `1800`: caught by `extract_ci_wait_seconds_parses_valid_numbers_or_defaults`.
  3. `src/loop/receive.rs` `timed_out` ignore `self.deadline.is_some()`: caught by `loop_receive_take_timeouts`.
  4. `src/loop/receive/exec.rs` `parse_json_pages` drop `values.is_empty()` check: caught by `parse_json_pages_rejects_empty_and_non_arrays`.
  5. `src/loop/receive/take.rs` `build_changes_comment` omit `-- ` prefix on leading `-` finding: caught by `build_changes_comment_handles_key_and_non_key_cases`.
  6. `src/loop/receive/take.rs` `parse_workflow_runs` skip `total_count == runs.len()`: caught by `parse_workflow_runs_checks_shape_and_total_count` (and `receive/ci-gates` golden).
  7. `src/loop/receive/take.rs` `wait_ci` skip `run_needs_approval` lookup: caught by `loop_receive_ci_and_merge_gates` (capped at 20s; hangs waiting for `action_required` run).
  8. `src/loop/receive/take.rs` `evaluate_pr_checks` overwrite instead of keeping first commit status per context: caught by `evaluate_pr_checks_deduplicates_statuses_case_insensitively`.
  9. `src/loop/receive/take.rs` `lease_push` use `git_run` (`-C`) instead of `git_in_dir`: caught by `loop_receive_take_timeouts` (capped at 20s).
  10. `src/loop/receive/take.rs` `merge_and_confirm` leave `self.merged = false`: caught by `loop_receive_stops_during_local_cherry_pick_or_revert`.
  11. `src/loop/receive/candidate.rs` `no_edit` skip `self.author_comment()` in non-audit-only mode: caught by `loop_receive_repairs_and_comments`.
  12. `src/loop/receive/audit.rs` `prune_reflog_clear` invert `!non_worktree_ref`: caught by `loop_receive_keeps_a_commit_held_only_by_a_worktree_ref`.

## Checks run

All checks below ran and passed after the final code edit:
- `cargo fmt --check`: exited `0`.
- `cargo clippy --locked --all-targets -- -D warnings`: exited `0`.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exited `0`.
- `cargo test --locked -q`: `lib` `13 passed`, `blt-loop` `44 passed`, `tests/cli.rs` `487 passed`, `tests/loop_golden.rs` `31 passed`, `0 failed`.
- Clean-`PATH` `cargo test --locked -q --test cli` (verified `! command -v blt` on `PATH`): `487 passed`, `0 failed`.
- `cargo +1.89 test --locked -q`: `lib` `13 passed`, `blt-loop` `44 passed`, `tests/cli.rs` `487 passed`, `tests/loop_golden.rs` `31 passed`, `0 failed`.
- Mutant suite in `tmp/mut-check`: 12/12 behavior-point mutants caught and worktree/scratch removed (`git status -s` clean of `tmp/`).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD fd0a9f0476ec2781a778c64b6adb77674b9d8c77 diff 7181cdb09850 untracked 9d1b8a670942
