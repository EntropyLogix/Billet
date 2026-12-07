# Audit: B106, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B106`: `Code: matches the handoff (HEAD ef57d5ea02bb diff 1aed2c677412 untracked a6668f79b9ad)`. Audited the worktree `/config/workspace/Billet-b106` as it is: `git diff` against `main` (ef57d5e) and the new files `loop/bin/receive.py`, `loop/roles/receive-audit.md`.

## Findings

### lead-1 (P2) Branch protection is checked only after the push and the CI approval

- Where: `loop/bin/receive.py:1774` (`require_strict_protection_without_queue(r)` in `run`), after `run_audits` (1744), `lease_push` (1764) and `wait_for_ci` (1770), which approves waiting runs.
- Problem: when `main` has no strict protection, or has a merge queue, `receive` always stops, but only at the end. Before that it runs all audit sessions, pushes to the fork, and approves CI runs. A push and an approval cannot be undone. The stop could be known before the first step.
- Reproduce: read `run` in `loop/bin/receive.py:1715-1781`: the protection is not read in `preflight` (360) or before `run_audits`.
- Expected: `receive` reads the protection and merge queue rules before the audit (for example in `preflight`), stops there with the same message, and checks them again before the merge as now. A test covers a stop with no audit session, no push and no approval.

### lead-2 (P3) The top-level requirements do not name Python

- Where: `README.md:31` ("blt-loop needs `git` and `jq`"), `install.sh:15-16` ("It needs jq and git"); `loop/install.sh:147` checks only `blt`, `jq`, `git`.
- Problem: `receive` needs Python 3.9 and `gh` (`loop/bin/loop` `receive)` case; `loop/README.md:496`). Only `loop/README.md` says it.
- Reproduce: `grep -n -i python README.md install.sh loop/install.sh` prints nothing.
- Expected: the requirement lines say that `receive` also needs Python 3.9 or newer and `gh`.

## Verified claims

- Gates (run by the lead in the worktree, `TMPDIR` and `CARGO_TARGET_DIR` outside it): `cargo fmt --all -- --check` pass; `cargo clippy --locked --quiet --all-targets -- -D warnings` pass; `cargo +1.89 test --locked --quiet` pass (13 + 297); `cargo test --test cli loop_receive` pass (7).
- Items 1-9 of the handoff: the named tests exist and pass. Read `run` (1715), `run_agent` (1109), `run_audits` (1230), `wait_for_ci` (1477), `proven_runs` (1414), `merge_and_confirm` (1589), `cleanup` (1696).
- Diff only, no PR code (item 4): audit agents run in a scratch dir with no tools: `claude -p --safe-mode --tools '' --strict-mcp-config --setting-sources ''`, `codex exec --sandbox read-only --disable shell_tool`, `agy --mode plan`; the environment keeps only `AGENT_ENV_NAMES` and `PATH`. The diff and contract go in the prompt as JSON data. Checked that the `claude` and `codex` flags exist (`claude --help`, `codex exec --help`). Git runs with `core.hooksPath=/dev/null` and `--no-ext-diff --no-textconv`.
- Mutants (in a copy under a temporary dir):
  - workflow change stop removed (`if r.workflow_changed` disabled): `loop_receive_stops_for_contract_problems` fails at `tests/cli.rs:26108`. Caught.
  - failed CI ignored (`if failed` disabled): `loop_receive_ci_and_merge_gates` fails at `tests/cli.rs:25507`. Caught.
  - CI run head SHA filter removed in `proven_runs`: `loop_receive_ci_and_merge_gates` fails at `tests/cli.rs:25507`. Caught.
  - No mutants for docs, help and usage (text points).

## Not verified

- Live GitHub and live audit CLIs: tests use a fake `gh` and fake sessions.
- An audit session has 300 s (`run_agent`); a large diff with high effort may need more. A live run with a large PR would show it.
- The kept worktree after a report stays in `git worktree list` of the main repository; no command removes it. A live run of a few `changes needed` rounds would show how many are left.
