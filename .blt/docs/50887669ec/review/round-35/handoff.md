# Handoff: B129, round 35

## Summary

Stage 10 is ported: `blt-loop contribute ID [--force]` runs in Rust and
the shell hands off to it. Local gates pass. Windows and macOS did not run.
The gate question is answered (note of 2026-12-12 07:15:40): gates run with
`sh -c`; Windows with no `sh` refuses before the push.

A first dev session (Devin) wrote the port and the recorded goldens. A
second one checked them against `v1.5.0`, fixed and tested the rest.

## Changes

- `src/loop/sync/contribute.rs`, `contribute/receive_tip.rs` (new): the port.
- `src/loop/sync.rs`: lock, checks and pick are shared with `contribute`.
  `close.rs`, `close/git.rs` (`change_of` is visible), `issue.rs`
  (`depends_on`), `main.rs`, `session_state.rs`.
- `loop/bin/loop`: `contribute` is handed off. `receive`, `work`, `session`
  stay in the shell.
- `tests/golden/loop/contribute/**`: 15 cases.
- `tests/loop_golden*`: `windows_only` cases, `copy_tool` step, `${BIN}` and
  `${GIT_BIN}` in `env`, `${CASE}` in stub arguments.
- `tests/cli.rs`: four new tests (failed steps, two signal points, remote
  URL forms), each in shell and Rust.
- Not the same as 1.5.0 inside: the path log of `receive_tip` splits the
  names into calls of at most 24000 bytes (1.5.0: `xargs`), for the Windows
  command line limit.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Start after stage 9 | `git log -1` = `7d3311c Port sync of blt-loop to Rust`. |
| Recorded goldens are from `v1.5.0` | Recorded again with `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=contribute/`; `diff -r` with the earlier files: same. |
| Goldens: usage, success, `--force`, replay map, dependency, secret | `tests/golden/loop/contribute/{forms,send,force,replay-map,deps}`. |
| Goldens: other refusals | `stops` (not closed, code commit not on main; also "already upstream"), `conflict`, `diverged`, `remotes`, `gh`, `gate-fail`, `push-fail`, `pr-fail`. |
| Refusals with a CLI test and no golden | No recorded code commit: `tests/cli.rs:29460`. `gh` not installed, old `gh`: `:29249`. Wrong checkout, dirty, session: `:28870`. Failed `ls-remote origin`, worktree add, issue commit, `blt update`, number commit, `branch -f`: `:30672` (a fault shim; a golden can not fail one `git` call). |
| Refusals with no test | Search limit (needs 256 replay attempts). "cannot restore the temporary worktree" (needs an accepted receive tip and then a failed reset). "the temporary worktree is gone" (it must vanish between the file list and the gates). |
| Written case `gates-nosh` | Why written: `PATH` has only `git`, `blt`, `gh`, so the 1.5.0 script can not run there. |
| Written case `gates-nosh-windows` | Why written: the refusal text is the person's decision; 1.5.0 has no such path. **Not run** (Windows only). |
| Failure in the middle, then the same command again | Steps: `tests/cli.rs:30672` (shell and Rust give the same bytes; the next run opens the pull request). Gates: `:29370`. Push: `:30527`, `:30565`, `:30595`. PR: golden `pr-fail`. |
| Signal | `tests/cli.rs:30759` (in a gate), `:30787` (in the origin tip check): exit 143, nothing sent, lock gone. |
| Lock of a dead process | `tests/cli.rs:30900`; live process: `:31095`. |
| Git options | All golden cases run with a `git` logger: no option set of the Rust run is new against the shell run. One line, `diff-tree` of `change_of`, showed as Rust only because two log writes mixed; the shell log has the same command. The logger did not see `receive_tip` calls (CLI tests only): checked by reading against `fork_receive_*`. |
| Git and `gh` error lines | Goldens `push-fail`, `pr-fail`, `conflict`; `tests/cli.rs:30672` compares all of stderr. |
| No verbatim path | By reading: all paths come from `paths::canonical` or `path_bytes`. Windows runtime: not verified. |
| Shell `receive` after Rust `contribute` | `tests/cli.rs:30120`, `:30341`-`:30359` pass with the hand-off. |

## Mutants

Each mutant ran on a copy of the sources. All 37 fail a test.

| Test | Mutants it caught |
| --- | --- |
| golden `forms` | two IDs accepted |
| golden `remotes`, `stops` | no "already upstream" check |
| golden `pr-fail` | no `gh` error line |
| `:29460` | no "not closed" check; no "no code commit" check; many matches accepted |
| `:30341`-`:30359` | replay map not used; base order of receive |
| `:29819` | no "code covered" check |
| `:31022` | no dependency check; wrong singular/plural |
| `:29411` | "rebuilt from" lost; no `Issue:` line |
| `:30120` | no origin tip check; receive tip always refused; renumber candidate not skipped; number bytes not compared; no "(replaced)"; no `pr edit` |
| `:29072` | docs not on the branch; gate box not checked; handoff text not used; `## ` heading not cut |
| `:29145`, `:30672` | no renumber on the branch |
| `:31040`, `:29321` | `.pem` not a secret; `--force` ignored |
| `:29370` | gate failure ignored; no gate output |
| `:30527`, `:30565`, `:30595` | no push lease; branch not put back |
| `:29249` | no `gh` option check; no `gh auth` check |
| `:28870` | origin = upstream accepted |
| `:30759` | no signal check after a gate |
| `:30787` | no signal check after the origin tip check |
| `:30824` | no owner in `--head`; wrong `--repo` form |

## Contract notes

None in the role header. No contract change.

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked -q --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked -q`: exit 0 (479 CLI tests, 26 golden harness tests, unit tests).
- `cargo +1.89 test --locked -q`: exit 0, same counts.
- `git diff --check`: exit 0.
- No commit, push, CI run or install from the branch.
- Not verified: Windows and macOS runs.

## Disputed

None.

## Unrelated problems recorded

None new. The red CI of the stage 9 commit (note of 2026-12-12 07:12:19)
is not fixed here: it is a change of the next lead decision.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 7d3311c58354f86e72e10909fb1696ed94e6c72d diff e71effd16e48 untracked d36d3a782bb3
