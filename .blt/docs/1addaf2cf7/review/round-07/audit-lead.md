# Audit: B116, round 07 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD e801d386934dd53973c670ea1e064a3b7e2cc282
diff ae3f969cd081 untracked e69de29bb2d1`. The worktree status did
not change after the probes or tests.

## Findings

### lead-1 (P2) A path only in main's history blocks a safe rebase

- Where: `loop/bin/loop:2193-2200,2229-2240,2314-2321`.
- Problem: The path check scans commits on both sides. It treats a
  path that main added and removed before the target as a path the
  rebase will write. This blocks the safe path kept by round 05 D1
  and round 06 D2.
- Reproduce: Make `code.txt` conflict. On main only, add
  `personal.cache` in one commit and remove it in the next, before
  the target. Get a conflict key, then write an ignored local
  `personal.cache` in the issue worktree. Both `--rebase` and
  `--approve-conflict KEY` exit 2 and name that file. In the same
  fixture, Git with `rebase --merge --no-update-refs` stops only on
  `code.txt` and keeps the local bytes through the stop and abort.
  With the local file moved, the same key saves approval.
- Expected: The first command shows the conflict and stops before
  yes. The matching retry saves approval and stops at the same
  conflict. Both keep the ignored bytes. Still block a path at risk
  from the target checkout or a commit Git will replay.

## Verified claims

- Round 06 D1: `tests/cli.rs:15489-15538` checks that the first
  rebase names the path and keeps local and tracked bytes, refs,
  HEAD reflog and the index tree. It prints no key and saves no
  approval or report. A mutant that checks only on retry failed.
- Round 06 D2: `tests/cli.rs:15542-15577` checks that the unrelated
  root deletion does not block approval or change the ignored
  bytes. A mutant that treats the parent of a changed path as
  replaced failed.
- Round 06 D2 and round 05 D1: `tests/cli.rs:15581-15669` checks
  moves into a directory and to the root, and a retry when main
  tracks the local path. The tests check refusal, preserved state
  and no saved approval or report. Mutants that skip move checks
  or skip the retry path check each failed.
- No yes: `tests/cli.rs:14914-14958` checks the key, restored branch
  and clean status, refused finish and no approval or report. A
  mutant that omits the first abort failed.
- Yes, gates and report: `tests/cli.rs:14963-15123` requires a saved
  pass and fast-forward, checks both sides in main, checks the
  committed report delta, and checks removal and closure. A
  mutant that writes no patch delta failed.
- Failed gate: `tests/cli.rs:15126-15190` runs a failed gate and
  checks that finish refuses and a check for an old tip cannot
  save a pass for a new one. A mutant that drops the required pass
  failed.
- Side merge: `tests/cli.rs:15193-15244` checks refusal with an
  intact worktree and branch and no report. A mutant that accepts
  any ancestor instead of a first-parent commit failed.
- Two stops: `tests/cli.rs:15248-15345` checks that cached fixes
  do not hide either stop, a gate check refuses during rebase, and
  both fixes reach main. A mutant that turns rerere on failed.
  `loop/roles/closer-branch.md:30-49` requires yes for each fix and
  stops on a failed gate. That is role text, with no mutant.
- Abort ends approval: `tests/cli.rs:15349-15446` checks refusal
  after abort and finish after fresh approval on the same base.
  A mutant that skips the rebase history check failed.
- Retry without a matching stop: `tests/cli.rs:15450-15482,
  15673-15742` checks rollback with no stop, refusal for a moved
  target or wrong stop, and finish with a matching key. Mutants
  that reset to the new tip or check only the target part of the
  key each failed.
- The probe in `lead-1` checks a path only in main's history.
  A second Git probe moved the add and remove to the issue
  branch: replay removed the local file before the `code.txt`
  stop. These two cases used probes, not mutants.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all --
  --check` and `cargo clippy --locked --all-targets --quiet -- -D
  warnings` passed. All 13 conflict tests passed. The full test
  runs passed on the default toolchain and Rust 1.89, including
  13 library and 344 CLI tests. Each of the 12 mutants failed its
  named test in a copy of the worktree.
- `Contract notes` is `None`. No contract note ID was listed.

## Not verified

- No live closer session with a person was run. The role text and
  CLI tests cover the steps, not how a live session follows them.
