# Handoff: B129, round 38

## Summary

Fixed round-37 findings D1–D7 for stage 11 (`receive N --audit-only`) in `/config/workspace/Billet-b129` on branch `b129-port-blt-loop-to-rust`, with no changes to `src/` or `loop/bin/loop`.

- **D1**: Set `core.autocrlf false` on `work/owner` in the six `receive-audit` cases whose temporary worktree checks out files outside `.blt/` (`accepted-and-cache`, `candidate-rebase-renumber`, `changes-and-auditor-errors`, `dirty-main-other-issue`, `no-jq`, `workflow`), so Git for Windows system `core.autocrlf=true` cannot turn LF into CRLF after `receive` drops `GIT_*`. In `candidate-rebase-renumber`, added `git fetch -q origin main` in setup after the pushes of `up2` and `up3` and removed the `work/owner/.git/refs/remotes/origin/main` delta rules from calls 0 and 4 so the delta does not depend on whether `refs/remotes/origin/main` is updated during `receive`; re-recorded the five recorded cases from `v1.5.0`.
- **D2**: Moved `contract-checks` call 12 (`.blt` / `.BLT` alias) and `unix-blt-tree` call 1 (`Foo.md` / `foo.md` under `.blt/docs`) into a new recorded Linux-only golden case `tests/golden/loop/receive-audit/linux-case-paths/` (`linux_only: true`), and re-recorded `contract-checks`, `unix-blt-tree`, and `linux-case-paths` from `v1.5.0`.
- **D3**: Fixed the macOS startup race in `tests/cli.rs:13197-13236` (`loop_session_does_not_start_a_gone_role_again`). On macOS (`detach` in `loop/bin/loop:7659-7664`), `perl -e 'setpgrp(0, 0); exec ...' &` runs asynchronously while the parent immediately prints `$!`, so `kill -KILL -- -<pid>` could run before `setpgrp(0, 0)` created PGID `pid`. Waiting up to 5s for `pids` (written by `FAKE_ACT=sleep` after `perl` calls `setpgrp(0, 0)` and starts `sleep 300`) ensures PGID `pid` exists and is active before `kill -KILL -- -<pid>`, and `assert!(killed.success() || gone(&pid), "{out}")` also avoids failing if the group already ended.
- **D4 & D5**: Added `tests/cli.rs:40201-40324` (`loop_receive_audit_only_cleans_agent_env`) and recorded golden `tests/golden/loop/receive-audit/unix-path-filter/` (`unix_only: true`) from `v1.5.0`.
- **D6**: Added recorded golden `tests/golden/loop/receive-audit/cache-patch-rule/` from `v1.5.0`, testing `accepted.json` with same origin and contract, different base and candidate, and both (a) a different patch (re-audits) and (b) the same patch (reuses cached verdict).
- **D7**: Added `tests/cli.rs:40328-40387` (`loop_receive_audit_only_timeouts_for_git_and_blt`) covering `git` (`merge-base`) and `blt` (`check`) exit-124 timeouts mid-run, verifying `git did not answer in time.` / `blt did not answer in time.`, `Next:`, and cleanup of lock, state dir, and worktree.

## Changes

- **New golden cases (`tests/golden/loop/receive-audit/`)**:
  - `linux-case-paths/{recipe,expected}.json` (`source: recorded`, `ported: true`, `linux_only: true`): holds the `.BLT` alias and `Foo.md`/`foo.md` case-folding refusals moved from `contract-checks` and `unix-blt-tree`, recorded from `v1.5.0`.
  - `unix-path-filter/{recipe,expected}.json` (`source: recorded`, `ported: true`, `unix_only: true`): tests `PATH` filtering with a relative `../rel` directory containing failing `git`, `gh`, `blt`, and `claude` scripts, recorded from `v1.5.0` (catches `L8`).
  - `cache-patch-rule/{recipe,expected}.json` (`source: recorded`, `ported: true`): tests `accepted.json` reuse rules across two upstream advances (`up1 -> up2` dropping one PR commit changes `patch` and forces re-audit; `up2 -> up3` keeps `patch` and reuses cached verdict), recorded from `v1.5.0` (catches `L11`).
  - No new `written` cases added in this round; existing `receive-audit/no-jq` (`source: written`, `ported: true`, updated with `core.autocrlf false` on `work/owner`) keeps its round-37 reason (G3, E1: `v1.5.0` shell `receive` requires `jq` and POSIX tools while Rust `receive` does not).
- **Updated golden cases (`tests/golden/loop/receive-audit/`)**:
  - `accepted-and-cache`, `changes-and-auditor-errors`, `dirty-main-other-issue`, `workflow`, `no-jq`, `candidate-rebase-renumber`: added `git config core.autocrlf false` on `work/owner`; `candidate-rebase-renumber` also fetches `origin main` in setup before calls 0 and 4 and drops the `refs/remotes/origin/main` delta rules; recorded cases re-recorded from `v1.5.0`.
  - `contract-checks`, `unix-blt-tree`: removed the moved case-folding call from each and re-recorded from `v1.5.0`.
- **CLI tests (`tests/cli.rs`)**:
  - `tests/cli.rs:13197-13236` (`loop_session_does_not_start_a_gone_role_again`): wait for `s.root.join("pids")` before `kill -KILL -- -<pid>` and tolerate `gone(&pid)` if already ended.
  - `tests/cli.rs:40201-40324` (`loop_receive_audit_only_cleans_agent_env`): verifies audit agent env only receives `RECEIVE_AGENT_ENV_NAMES` (rejecting caller leaks like `RECEIVE_SECRET_TEST`, `GH_TOKEN`, `GITHUB_TOKEN`, `CLAUDECODE`, `GH_DIR`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, `BLT_LOOP_RUST`) and receives the exact filtered absolute `PATH` without `../rel-bin` (catches `L8` and `L9`).
  - `tests/cli.rs:40328-40387` (`loop_receive_audit_only_timeouts_for_git_and_blt`): verifies mid-run `git` and `blt` exit-124 timeouts emit 1.5.0 messages and clean up lock, worktree, and state dir (catches `L12`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 Windows config & ref independence | `tests/golden/loop/receive-audit/{accepted-and-cache,changes-and-auditor-errors,dirty-main-other-issue,no-jq,workflow,candidate-rebase-renumber}/recipe.json`; Linux `cargo test --locked -q --test loop_golden` (`31 passed`, `0 failed`); Windows remote run pending |
| D2 Case-folding Linux-only split | `tests/golden/loop/receive-audit/linux-case-paths/{recipe,expected}.json`, updated `contract-checks` and `unix-blt-tree`; `cargo test --locked -q --test loop_golden` (`31 passed`, `0 failed`); macOS/Windows remote runs pending |
| D3 Gone session timing fix | `tests/cli.rs:13197-13236` (`loop_session_does_not_start_a_gone_role_again`, `cargo test --locked -q --test cli` passed); macOS remote run pending |
| D4 Clean agent env (`L9`) | `tests/cli.rs:40201-40324` (`loop_receive_audit_only_cleans_agent_env`); mutant `L9` (drop `.env_clear()` in `src/loop/receive/audit.rs:782`) failed `tests/cli.rs:40304` (`exit 101`) |
| D5 Relative `PATH` filter (`L8`) | `tests/golden/loop/receive-audit/unix-path-filter/{recipe,expected}.json` and `tests/cli.rs:40282-40292`; mutant `L8` (`if dir.is_absolute()` -> `if true` in `src/loop/receive.rs:519`) failed `tests/cli.rs:40288` (`exit 101`) |
| D6 Cached decision patch rule (`L11`) | `tests/golden/loop/receive-audit/cache-patch-rule/{recipe,expected}.json`; mutant `L11` (skip `patch` check in `src/loop/receive/audit.rs:407-411`) failed `receive-audit/cache-patch-rule [handoff] call 1` in `loop_goldens` (`exit 101`) |
| D7 `git` and `blt` timeouts (`L12`) | `tests/cli.rs:40328-40387` (`loop_receive_audit_only_timeouts_for_git_and_blt`); mutant `L12` (`timed_out` prints `"other"` for tools != `"gh"` in `src/loop/receive.rs:325`) failed `tests/cli.rs:40355` (`exit 101`) |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: exit `0`
- `cargo clippy --locked -q --all-targets -- -D warnings`: exit `0`
- `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit `0`
- `cargo test --locked -q --lib --bins`: exit `0` (`13` lib + `39` `blt-loop`)
- `cargo test --locked -q --test loop_golden`: exit `0` (`31` passed, `0` failed)
- `PATH="$(dirname "$(rustup which cargo)"):/usr/bin:/bin" sh -c '! command -v blt && cargo test --locked -q --test cli'`: exit `0` (`485` passed, `0` failed)
- `cargo +1.89 test --locked -q`: exit `0` (`13` lib + `39` `blt-loop` + `485` `cli` + `31` `loop_golden`, all passed, `0` failed)
- `git diff --check`: exit `0`
- `BLT_LOOP_GOLDEN=record` on `receive-audit/` cases from `v1.5.0`: recorded cleanly (`exit 0`); `tmp/mut-check` deleted after verifying mutants `L8`, `L9`, `L11`, `L12`
- Not run locally: Windows and macOS runtime test execution

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 118b0b45bffdbb859cbc4279db708564af78497d diff 02b0f3eb0e5f untracked 280686b25d25
