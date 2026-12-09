# Audit: B116, round 05 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `e801d386934dd53973c670ea1e064a3b7e2cc282`,
diff `db3d8bdbf022`, untracked `e69de29bb2d1`. The probes did not change
either checkout's Git status.

## Findings

### lead-1 (P1) A refused retry can delete an ignored local file

- Where: `loop/bin/loop:2223-2225,2248-2254`.
- Problem: The clean check does not see ignored files. Git can replace
  an ignored local file when the target tracks the same path.
  `git reset --keep` restores the branch and index but does not
  restore the local file. This breaks round 04 D1.
- Reproduce: On the fixture from `tests/cli.rs:14877`, exclude
  `personal.cache` in `.git/info/exclude`. Force-add and commit
  `personal.cache` with `upstream copy` on `main`. Run `--rebase` to
  get the `code.txt` conflict key. After the abort, write `local bytes`
  to `personal.cache` in the issue worktree. `git check-ignore` finds
  it; `git status --porcelain` is empty. Set `merge.default=union`
  and run `--approve-conflict KEY` with that key. The probe in a copy
  got the refusal that says the branch was restored. The old tip and
  index were back and no approval or report was saved, but reading
  `personal.cache` returned `NotFound`.
- Expected: The retry refuses without a saved yes or report, and the
  branch, index and files are as before the retry, including the local
  bytes in `personal.cache`.

## Verified claims

- Round 04 D1: `tests/cli.rs:15441-15473` passes for the tracked
  file, index and both refs. Dropping `--no-update-refs` makes the side
  ref check fail. The ignored file case is `lead-1`.
- Retry without a key: A probe used `merge.default=union`,
  `commit.gpgsign=true` and `gpg.program=/bin/false`. When Git could
  not sign, the retry refused without a key. It left the same branch
  tip, index and tracked file, no active rebase, and no yes or report.
  No mutant: this path was checked by the probe.
- Round 03 D1: `tests/cli.rs:15477-15546` passes for a moved target,
  a wrong key and a matching key. Dropping the key match makes the
  wrong key save an approval instead of refusing.
- No yes: `tests/cli.rs:14914-14958` passes. Skipping the abort makes
  the restored tip check fail.
- Approved fix, pass and report: `tests/cli.rs:14963-15112` passes,
  including finish after the worktree lock is removed. Replacing the
  patch delta with fixed text makes the report check fail.
- Failed gate: `tests/cli.rs:15117-15179` passes. Allowing an empty
  pass makes finish skip the required gate refusal. The test also
  refuses the save command for an older tip.
- Round 01 D1: `tests/cli.rs:15184-15234` passes. Dropping the
  first-parent check makes finish accept a tip on the side of a merge.
- Round 01 D2 and round 02 D2: `tests/cli.rs:15239-15335` passes.
  Leaving rerere on at the first stop lets Git stage the cached fix
  and breaks the test. The test uses the printed continue command at
  the later stop. `loop/roles/closer-branch.md:35-42` says to wait
  for yes before a fix not covered by the first yes. No mutant for
  that text.
- Round 02 D1: `tests/cli.rs:15340-15436` passes. Skipping the
  reflog check lets an unapproved retry pass `--check-base`. The
  fresh yes path finishes after an abort.
- `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check` and
  `cargo clippy --locked --all-targets --quiet -- -D warnings` pass.
  `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each pass 13 library tests
  and 340 CLI tests.
- No `Contract notes:` IDs were listed for this audit.

## Not verified

No live closer session was run. The tests exercise the approval and
gate commands. The role text says to wait for the person's yes and to
stop on a failed gate.
