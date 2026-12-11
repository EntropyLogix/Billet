# Audit: B129, round 24 (lead)

## Verdict

changes needed

## Code state

`blt-loop status B129` and `blt-loop fingerprint` in the worktree give the
fingerprint of the handoff, before and after the audit: HEAD `4159bd2`,
diff `292aaa3e4423`, untracked `c32601b2918d`. Audited: D1-D3 of round 23
and the diff since `4159bd2` (stage 6), with its new files.

## Findings

### lead-1 (P3) A false "not inside a git repository" line

- Kind: rare system
- Where: `src/loop/status.rs:619-625` (`code_state`),
  `src/loop/fingerprint.rs:114` (`top_of`), `:131` (`at`).
- Problem: `at` returns nothing for three different faults, and
  `code_state` prints `blt-loop: not inside a git repository` for all of
  them. 1.5.0 prints that line only when `git rev-parse --show-toplevel`
  fails in the recorded worktree. In the other two it prints only a shell
  error line, which E1 leaves out:
  - blt-loop cannot enter the folder (no permission);
  - git names a top folder that does not exist (`core.worktree`).

  The line is not true there, and E1-E6 do not allow it. Exit code, stdout
  and files are the same as in 1.5.0. In `status` the fix of D2 added
  this: before it, `status` printed nothing. `audit` takes the same path.
- Reproduce: an issue in review, with a handoff that has
  `Worktree: ../plain` and
  `Fingerprint: HEAD a diff b untracked c`. Then one of:
  - `mkdir plain; chmod 000 plain` (not as root);
  - `git init plain; git -C plain config core.worktree /nonexistent`.

  Run `status ID`, `audit ID` and `audit ID --extra` with the 1.5.0
  script, the hand-off and the Rust binary. stderr of 1.5.0:
  `...: cd: can't cd to ../plain` (or `/nonexistent`). stderr of the
  hand-off and of Rust: `blt-loop: not inside a git repository`.
- Expected: no `blt-loop:` line in these two cases. The line stays when
  the folder is not in a Git repository.

## Verified claims

- Gates, run here: `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets -- -D warnings`, the Windows
  Clippy command, `sh -n loop/bin/loop`, `git diff --check`: pass.
  `cargo test --locked` and `cargo +1.89 test --locked`: 496 pass each.
- Goldens: `BLT_LOOP_GOLDEN=record` in a copy (from `v1.5.0`) changed no
  file of `tests/golden`.
- Round 23 D1: done. Ten values as ID (`--help`, `-h`, `--version`, `-V`,
  `--json`, `--`, empty, `-x`, `nope`, `show`) with `dev`, `audit`,
  `--extra`, `--extra 2`, `design`, `arch`, `status`, `status ID 1` and
  `report`: 90 calls, each the same in 1.5.0, the hand-off and Rust,
  without the shell and `jq:` lines (E1). `dev/help-as-id` is `written`
  with a good reason (E1).
- Round 23 D2: done for a folder with no Git; also the same with a broken
  `.git` file, an empty repository, a bare repository, a path in `.git`, a
  file, a missing folder and a subfolder. Not the same: lead-1.
- Round 23 D3: done. The four calls named in the handoff show what it
  says. No golden needed a product change.
- More probes: 15 registry shapes with 5 calls each (rework and reopen,
  contract notes, claim of the contract auditor, kept, new, old and
  missing worktree, round 2, `architect first`): 75 calls, all the same.
- Mutants, in a copy, only with `--test loop_golden`; all 7 are caught:
  silent exit 2, and `null` in empty fields (`dev/help-as-id` call 0); no
  error line (`status/review-worktree-no-git` call 0,
  `audit/review-worktree` call 3); no `reopened:` (`dev/checkout` call
  20); all priorities in `accepted with notes` (`dev/checkout` call 5); no
  file check of the previous decision (`audit/review-checkout` call 10);
  no verdict check at the takeover (`dev/forms` call 21).
- First-round cases and mutants for the rest of stage 6: done in round 23
  (`review/round-23/audit-lead.md`), not repeated.
- `Contract notes:`: none were printed for this round.

## Not verified

- macOS and Windows runs: by the note of 2026-12-11 05:08:03 the lead
  checks no CI.
- A main checkout directly under `/` (see round 23): this account cannot
  write to `/`. A run in a container with a repository at `/app` would
  show it.
