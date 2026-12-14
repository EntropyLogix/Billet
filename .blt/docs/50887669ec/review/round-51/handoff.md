# Handoff: B129, round 51

## Summary

Ready for the final audit of the whole Rust port (QB). Round 50 accepted
stage 14. This round checks the branch and changes no code or tests.

## Changes

- Audit `git diff main...HEAD` in the worktree. The base is `67a8f6b`,
  `main` is `ef5ba72`, and the last stage is `1e42e05`. `git log main..HEAD`
  shows the harness, the port stages, the prompt cases and the final switch.
- `git diff main...HEAD -- src` adds only files under `src/loop/`.
  `Cargo.toml` adds the binary and the built-in text files to the crate.
  Stage 14 removes the shell entry and test recorder and packs the
  Rust binary in the release archives.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Change: commands, text and tools | `src/loop/main.rs:187` dispatches the commands; `src/loop/text.rs:76` includes the README, roles and templates. `git diff --exit-code main...HEAD -- loop/SKILL.md loop/roles loop/templates loop/agents/openai.yaml` is empty. The native CLI and retained prompt tests run with the Rust entry. No new full comparison with 1.5.0 was run after removal. |
| Done when 1 | `Cargo.toml:32` names the second binary. The package and temporary install checks are under Checks run. |
| Done when 2, 4; G1-G7 | Historical: `round-02/handoff.md` gives the recorder refusal for a different shell blob and the normalizer tests for commit names from two repos, a changed commit id, unchanged blob and tree ids, and durations. Later stage handoffs give the recorded cases, reasons for written cases and replaced shims. `round-44/handoff.md` lists gaps: live process trees use CLI tests; not every refusal shape and repeat sequence has a golden. No fresh coverage audit of the removed cases. |
| Done when 3; B138, QC | `src/loop/session.rs:859` and `src/loop/session_state.rs:495-502` share `start_block`; `src/loop/status.rs:817-822` uses it for optional open roles. `tests/cli.rs:14119` starts optional roles and checks the exact `Next:` for failed, busy and capped roles. The paired `session/start-status` cases and the review and retry rules are in `round-44/handoff.md`. The failed extra role can retry even when `Next:` shows only the lead. |
| Done when 3; navigator writes and read failures (E3) | `tests/cli.rs:38977,39024` check that failed writes or unreadable inputs leave all note bytes unchanged, including for `decide`, `open` and `done`. Reads to build the index now happen before the write; the old shell fault after a write is not a separate case (`round-14/handoff.md`). |
| Done when 3; thread count, cleanup and name errors (E3) | `tests/cli.rs:38920,39084,39126` check no leftover files, refusal with no change at thread count overflow, and no topic file after an index write fails. `tests/cli.rs:40074` checks a late write failure keeps the old file and its inode. The name check no longer runs a tool that can fail (`round-13/decision.md`); no separate tool fault was run. |
| Done when 3; B147 and B153 (E4) | The old `status/unix-cwd-line-break` and `navigate/unix-cwd-line-break` cases check the real registry (`round-13` and `round-17` handoffs). `tests/cli.rs:11969` runs the renamed command's `Next:` with a program path ending in a line break. `round-04/handoff.md` records the written `fingerprint/unix-top-path-line-break` case: the shell refuses, while Rust prints the real folder's fingerprint. |
| Done when 5; QD | Before removal: the B129 note of `2026-12-14 01:35:28 UTC` records CI `49189383997` green on Ubuntu, macOS and Windows at `8a71ff2`. The `002841`, `005257`, and `011807` macOS logs and `002841` Windows log in `tmp/remote` show the pre-removal native runs passed. At `1e42e05`, `git ls-tree` finds no shell entry, recorder or golden suite, and `rg` finds no `BLT_LOOP_RUST`, `BLT_LOOP_GOLDEN` or `git archive v1.5.0` in `src tests loop .github`. `tests/cli.rs:7625` selects the built binary. Not verified: the CI result for the final commit (`49215643774` in the navigator note). |
| Done when 6; E5 and E8 | Prior native Windows runs are in the logs above and `tmp/remote/billet-win-20261214-050502.log` (round 50). `round-44/handoff.md` gives the Windows path and process group checks; it does not verify stopping a live tree on Windows. `src/loop/sync/contribute.rs:1081-1147` finds `sh` or Git for Windows `sh.exe` and runs gates with `-c`. The written Windows refusal case and shell lookup evidence are in the round 35 and 36 handoffs. Windows Clippy here is a compile check, not a native run. |
| Done when 7; Q2 | `.github/workflows/release.yml:88-110` puts `loop/bin/loop[.exe]` and `loop/VERSION` in the archive; it checks for CR before copying the Windows binary. `tests/cli.rs:24976,25201,25256` check skill files and link, missing or wrong sibling versions, and each installed skill path. `install.ps1:88-89` keeps the Git Bash step. Not verified: the release trial on `main`, Git Bash archive install and Homebrew install, which stay for the person. |
| Done when 8; E6 | `tests/cli.rs:24796` checks the warning for a newer `blt` using the built-in skill version, and no warning for equal or older `blt`. |
| Done when 9 | `rg -n 'jq\|Git Bash\|POSIX shell' README.md loop/README.md CONTRIBUTING.md TESTING.md install.sh loop/install.sh install.ps1` finds no `jq`. The other hits describe only running `loop/install.sh`. |
| Done when 10 | See Checks run. No install into the person's `PATH`. |
| Done when 11; E2 and E7 | `tests/loop_prompts.rs:693` checks the full snapshot bytes after setting the listed variable values to the same tokens. `tests/loop_prompts/prompts.rs:403` rejects missing source and field cases. `tests/cli.rs:20960,25256` check the built-in summary with no template file and the named skill paths. `round-49/handoff.md` records the no-tag run and compares 268 calls with `8a71ff2`: only two archive calls changed, both E7. `round-47/handoff.md` lists prompt paths and limits, including no separate snapshot for a closed closer's no-summary `FINISH`. No new audit of each prompt path here. |
| Decision round 50; Q1, Q3, QA, QB | No fixes requested. The last commit holds the accepted README text and wrong-`blt` version test (D1 and D2). Stage checks and mutants are in the earlier rounds; this round does not repeat them. Next is the lead's whole branch audit, not a closer. No commit, push, rebase, release or integration in this round. |

## Contract notes

No contract change. No new written cases or shim changes.

## Checks run

- `git diff --check main...HEAD` and `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass on
  Linux and with `--target x86_64-pc-windows-msvc`.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  569 pass each, including 489 CLI tests and 22 prompt tests. One fixture
  test is ignored in each run.
- `cargo test --locked --quiet --test cli` with no `blt`, `blt-loop` or
  `jq` on `PATH`: 489 pass, one ignored.
- `cargo package --locked --quiet` and
  `sh packaging/check-release.sh 1.5.0`: pass.
- `cargo install --path . --locked --quiet --root <temp>`: pass. The
  installed programs print `blt 1.5.0` and `blt-loop 1.5.0` (internal
  version check). The temporary install was removed. `git status --short
  --branch` shows no worktree changes.

## Disputed

None. The round 36 question about a close gate's background child is
open for the lead, as the navigator note of `2026-12-14 04:55:50 UTC`
asks. The passing background child test at `tests/cli.rs:30936` covers
`contribute`, not `close`. No close probe was run in this round.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 1e42e05b18dec12b0b11bee8b072bb64eb610bbe diff e69de29bb2d1 untracked e69de29bb2d1
