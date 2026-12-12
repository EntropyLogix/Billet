# Handoff: B129, round 37

## Summary

Ported `blt-loop receive N --audit-only` (stage 11) to Rust in `/config/workspace/Billet-b129` on branch `b129-port-blt-loop-to-rust`.

- Added `src/loop/receive.rs` (`845` lines) and `src/loop/receive/{exec,preflight,contract,candidate,audit}.rs` (`804`, `1377`, `784`, `1118`, `1402` lines), wired `receive` dispatch in `src/loop/main.rs`, and added the `--audit-only` hand-off in `loop/bin/loop` (`11436-11450`), leaving `receive N`, `receive N --no-audit`, `work`, `session`, and later commands in the shell script.
- Extended `tests/loop_golden.rs` and `tests/loop_golden/{commits,normalize,recipe,sandbox,stub,stubs}.rs` (G6) for multi-repo `receive` stubs, stdin input, clean-env stubs, `${PATH_SEP}`, `FromStdout` / nested commit pins, and `wrap_tool` for `claude`, `codex`, and `agy`.
- Recorded all 14 `receive-audit/*` golden cases from `v1.5.0` before porting, added written cross-platform E1 golden `receive-audit/no-jq`, unit tests in `src/loop/receive*.rs`, and Unix signal/fork-lock tests in `tests/cli.rs`.
- All 6 local gates (`cargo fmt --check`, Linux Clippy, Windows `x86_64-pc-windows-msvc` Clippy, `cargo test --locked -q`, `cargo +1.89 test --locked -q`, clean-`PATH` `cli` without `blt`), `receive-audit/` re-record parity check, and all 15 mutants (`exit 101`) pass. Windows and macOS runtime test execution is not checked locally.

## Changes

- **Rust `receive --audit-only` implementation (`src/loop/receive.rs`, `src/loop/receive/*.rs`, `src/loop/main.rs`, `loop/bin/loop`)**:
  - Parses arguments (`receive N --audit-only` and usage refusals) cleanly; stops with exit `2` (`only blt-loop receive N --audit-only is available here`) if called without `--audit-only`.
  - Runs only `git`, `gh`, `blt`, and configured audit agents (`claude`, `codex`, `agy`) from `PATH` with `GIT_*` and `BLT_DIR` stripped; sets `GIT_ATTR_NOSYSTEM=1`, `GIT_TERMINAL_PROMPT=0`, `GIT_OPTIONAL_LOCKS=0`, and exact `v1.5.0` `GIT_CONFIG_COUNT` options (`core.hooksPath=/dev/null`, `core.fsmonitor=false`, `submodule.recurse=false`, `fetch.recurseSubmodules=false`, `push.recurseSubmodules=no`, `push.followTags=false`, `rebase.autoStash=false`, `merge.autoStash=false`, `rebase.autoSquash=false`, `rebase.updateRefs=false`, `rerere.enabled=false`, `commit.gpgsign=false`, `merge.verifySignatures=false`, `protocol.ext.allow=never`, `core.attributesFile=/dev/null`, plus dynamic `credential.https://<host>.helper=!gh auth git-credential` and `filter.<name>.{clean,smudge,process,required}`).
  - Runs preflight, PR/live/merge-settings/`ci.yml` checks, exact-head detached checkout, `.blt` tree and worktree-byte checks, contract read/confirmation/confirm-base, candidate rebase and renumber reuse/reapply, `audit_recall`/`audit_store`, audit agent runs (`include_str!("../../../loop/roles/receive-audit.md")`, A2), report writing/pruning, findings extraction, `.github/workflows/` verdict + refusal, and signal/exit cleanup.
  - Enforces timeouts in Rust (`120s` tools, `300s` agents) with process-group cleanup (`process_group(0)` + `kill(-pid, SIGTERM)`/`SIGKILL` on Unix; `CREATE_NEW_PROCESS_GROUP` + `taskkill /F /T /PID` on Windows, E5) and no external `jq`, `awk`, `sed`, `timeout`, `gtimeout`, `mktemp`, `date`, or `sh`.
  - Normalizes all tool/agent/printed paths through `crate::paths::{canonical,plain}` and `path_bytes` so no `\\?\` Windows verbatim prefix escapes.
  - Shows (`safe_line`, 240-char cap) or hides `git` and `gh` stderr lines as in `v1.5.0`.
  - Preserves on-disk compatibility (`accepted.json`, `report-owner`, `report-commits`, `audit-*.md`, `decision.md`, `renumber-*`, `pushed-*`) so unported shell `receive N` reuses decisions written by Rust `receive N --audit-only` (verified by `loop_receive_audit_only_reuses_accepted_decision`).
- **Golden harness (`tests/loop_golden.rs`, `tests/loop_golden/*.rs`)**:
  - Added `Call.stdin`, `${PATH_SEP}` expansion in `expand_env`, `StubReply.write_flag` and `git_checkout`, `PinTarget::FromStdout`, nested `${PIN:...}` in `Rev`, `Rule.unless`, `Target::Paths` child/dir handling, `wrap_tool` support for `claude`/`codex`/`agy` with `ancestors()` stub lookup, `BLTSTUB2` clean-env lookup with `${ANY}`, and `blt-loop-receive`/`.lock` snapshot support.
- **Goldens added (`tests/golden/loop/receive-audit/`)**:
  - 14 recorded cases from `v1.5.0`: `usage`, `preflight-repo`, `preflight-gh`, `preflight-state`, `unix-preflight-tools`, `pr-refusals`, `merge-and-live-refusals`, `contract-checks`, `unix-blt-tree`, `accepted-and-cache`, `changes-and-auditor-errors`, `candidate-rebase-renumber`, `workflow`, `dirty-main-other-issue`.
  - 1 written cross-platform E1 case (`receive-audit/no-jq`, `source: written`, `ported: true`): runs an accepted audit with `PATH=${HOME}/loop/bin${PATH_SEP}${CASE}/work/tools` where `work/tools` wraps only `git`, `blt`, `gh`, `claude`, `codex`, and `agy` (no `jq`, `awk`, `sed`, `timeout`, `gtimeout`, `mktemp`, `date`, or `sh`). Reason (G3, E1): `v1.5.0` shell `receive` requires `jq` and POSIX tools and refuses without them, while Rust `receive` does not.
- **G7 & `tests/cli.rs`**:
  - Kept all existing `tests/cli.rs` tests unchanged (`receive N` / `--no-audit` remain in shell; no tool-shim tests needed removal). Added Unix signal cleanup and live fork-tool lock tests in `tests/cli.rs:35560-35710`.
- **Refusals with no golden case (reasons)**:
  - Missing `roles/receive-audit.md` template: removed by A2 (compiled in via `include_str!`).
  - Non-audit guard (`only blt-loop receive N --audit-only is available here`): unreachable through shell `loop/bin/loop` because Stage 11 hands off `--audit-only` calls only.
  - Process-group timeout kill, `SIGTERM`/`SIGINT` cleanup, and live `.git/blt-loop-fork/.pid` fork-tool lock: need async signals, background child PIDs, or process-group grandchildren, so covered by unit/CLI tests (`timeout_kills_process_group_and_cleans_stdio`, `loop_receive_audit_only_signal_cleans_up_worktree_and_lock`, `loop_receive_audit_only_refuses_when_fork_tool_lock_is_live`).
  - Internal/OS-level faults (`HOME` unset; state/temp/lock/file creation or write errors; unreadable tool stdout; symlink/permission races inside state dir; low-level `git` plumbing errors after passing preflight; post-`blt update` invariant checks; >100k-char `agy` prompt cap): match `v1.5.0` defensively and would need fault injection not in `tests/loop_golden`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Stage 11 parity (14 recorded cases) | `tests/golden/loop/receive-audit/*` (`cargo test --locked -q --test loop_golden`: `31 passed`, `0 failed` in both `shell` and `handoff` modes) |
| Written E1 case (`no-jq`, no `jq`/`sh`) | `tests/golden/loop/receive-audit/no-jq/{recipe,expected}.json` (`cargo test --locked -q --test loop_golden`: passes under `Mode::Rust`) |
| Shell `receive N` interop | `tests/cli.rs:35363` (`loop_receive_audit_only_reuses_accepted_decision`, `cargo test --locked -q --test cli -- loop_receive`: `53 passed`) |
| Git options parity & non-verbatim paths | `src/loop/receive/exec.rs:708-803` (`apply_clean_tool_env_sets_git_options_and_find_tool_is_plain`) |
| Helpers, hash, renumber, prompt/findings units | `src/loop/receive.rs:769-845`, `contract.rs:742-784`, `candidate.rs:1078-1118`, `audit.rs:1351-1402` (`cargo test --locked -q --bin blt-loop`: `39 passed`) |
| Timeout group kill & stdio cleanup | `src/loop/receive/exec.rs:661-701` (`timeout_kills_process_group_and_cleans_stdio`) |
| Unix `SIGTERM`/`SIGINT` cleanup & fork lock | `tests/cli.rs:35562-35710` (`loop_receive_audit_only_signal_cleans_up_worktree_and_lock`, `loop_receive_audit_only_refuses_when_fork_tool_lock_is_live`) |
| `M1-handoff-no-audit` (`loop/bin/loop` hand off all) | Failed `tests/cli.rs:32521` in `loop_receive_audit_only_reuses_accepted_decision` (`exit 101`) |
| `M2-usage-zero-pr` (`parse_number` accepts `0`) | Failed `src/loop/receive.rs:770` in `parse_number_validates_positive_i32_range` (`exit 101`) |
| `M3-keep-git-env` (skip stripping `GIT_*`) | Failed `tests/cli.rs:35702` in `loop_receive_audit_only_refuses_when_fork_tool_lock_is_live` (`exit 101`) |
| `M4-timeout-no-group-kill` (`child.kill()` only) | Failed `src/loop/receive/exec.rs:668` in `timeout_kills_process_group_and_cleans_stdio` (`exit 101`) |
| `M5-preflight-linked-wt` (skip `gd != common`) | Failed `receive-audit/preflight-repo [handoff] call 1` in `loop_goldens` (`exit 101`) |
| `M6-preflight-dirty-other` (stop on unrelated `.blt/`) | Failed `receive-audit/dirty-main-other-issue [handoff] call 0` in `loop_goldens` (`exit 101`) |
| `M7-live-head-drift` (skip live SHA check) | Failed `receive-audit/merge-and-live-refusals [handoff] call 11` in `loop_goldens` (`exit 101`) |
| `M8-blt-tree-symlink` (allow `120000` under `.blt`) | Failed `receive-audit/unix-blt-tree [handoff] call 0` in `loop_goldens` (`exit 101`) |
| `M9-contract-two-keys` (allow 2 contract keys) | Failed `receive-audit/contract-checks [handoff] call 4` in `loop_goldens` (`exit 101`) |
| `M10-contract-dup-number` (skip dup number) | Failed `receive-audit/contract-checks [handoff] call 14` in `loop_goldens` (`exit 101`) |
| `M11-candidate-no-renumber` (skip renumber) | Failed `receive-audit/candidate-rebase-renumber [handoff] call 2` in `loop_goldens` (`exit 101`) |
| `M12-workflow-allow` (skip `.github/workflows/` stop) | Failed `receive-audit/workflow [handoff] call 0` in `loop_goldens` (`exit 101`) |
| `M13-audit-cache-skip` (`audit_recall` returns `false`) | Failed `receive-audit/accepted-and-cache [handoff] call 1` in `loop_goldens` (`exit 101`) |
| `M14-audit-lead-verdict` (accept `changes needed`) | Failed `receive-audit/changes-and-auditor-errors [handoff] call 5` in `loop_goldens` (`exit 101`) |
| `M15-signal-cleanup` (skip lock removal) | Failed `tests/cli.rs:35636` in `loop_receive_audit_only_signal_cleans_up_worktree_and_lock` (`exit 101`) |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: exit `0`
- `cargo clippy --locked -q --all-targets -- -D warnings`: exit `0`
- `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit `0`
- `cargo test --locked -q`: exit `0` (`13` lib + `39` `blt-loop` + `483` `cli` + `31` `loop_golden`, all passed, `0` failed)
- `cargo +1.89 test --locked -q`: exit `0` (`13` lib + `39` `blt-loop` + `483` `cli` + `31` `loop_golden`, all passed, `0` failed)
- `PATH="$(dirname "$(rustup which cargo)"):/usr/bin:/bin" sh -c '! command -v blt && cargo test --locked -q --test cli'`: exit `0` (`483` passed, `0` failed)
- `git diff --check`: exit `0`; `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=receive-audit/ cargo test --locked -q --test loop_golden loop_goldens` exited `0` (`git diff tests/golden/loop/receive-audit/` is empty)
- Cleanliness: zero disallowed comments in `src/loop/receive.rs` and `src/loop/receive/*.rs`; `Cargo.toml` and `Cargo.lock` untouched; `tmp/mut-check` deleted after mutant runs
- Mutants in scratch worktree copy (deleted afterward): all 15 (`M1` through `M15`) failed their catching test with `exit 101`
- Not run locally: Windows and macOS runtime test execution

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 118b0b45bffdbb859cbc4279db708564af78497d diff 26dd09b779ce untracked 11095acd9912
