# Audit: B116, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD e801d386934dd53973c670ea1e064a3b7e2cc282
diff da422c8bb437 untracked e69de29bb2d1`. The probes did not change
the worktree. No other auditor reports in this round.

## Findings

### lead-1 (P1) The first rebase can delete an ignored file before yes

- Where: `loop/bin/loop:2280-2307,2324-2342`;
  `loop/roles/closer-branch.md:10-14`.
- Problem: Only `--approve-conflict` checks ignored paths. Git can
  replace an ignored local file when `--rebase` checks out the target.
  The abort restores the branch tip but does not restore the file.
- Reproduce: In an accepted linked worktree, make `code.txt` conflict
  with main. Track `personal.cache` on main only. Exclude it in
  `.git/info/exclude` and write different local bytes in the issue
  worktree before `blt-loop close ID --rebase`. The probe got a
  `Conflict key:` and exit 2. The branch tip matched its old value,
  but `personal.cache` was gone.
- Expected: The first rebase must not lose or replace the ignored
  file. If the file is at risk, refuse before changing it, with no
  saved approval or report. A safe first rebase must still show the
  conflict and stop for yes.

### lead-2 (P2) An unrelated deletion blocks a safe retry

- Where: `loop/bin/loop:2226-2235`.
- Problem: A deletion anywhere and an add in any parent of an ignored
  file count as a directory move risk, even when they are unrelated.
  This breaks round 05 D1's rule to keep the matching retry when the
  ignored file is not at risk.
- Reproduce: Make `code.txt` conflict. On main, delete root
  `gone.txt` and add `keep/new.txt` with different content, leaving
  `keep/old.txt` in place. Get a key with `--rebase`, then write
  ignored `keep/personal.cache`. `--approve-conflict KEY` exits 2
  and names `keep/personal.cache`. In the same fixture, `git -c
  core.logAllRefUpdates=true -c rerere.enabled=false rebase --merge
  --no-update-refs main` stopped on `code.txt` and left the local
  bytes unchanged through abort. With the ignored file moved, the
  same key saved an approval.
- Expected: A matching retry saves the approval and leaves the
  unrelated ignored file unchanged. It still refuses when a local
  file is at risk.

## Verified claims

- Round 05 D1: `tests/cli.rs:15486-15531` confirms the retry names
  the path and keeps the bytes, tracked file, branch, HEAD reflog and
  index, with no approval or report. A mutant that checks overlap
  only for modified paths missed the added file and failed the test.
- Round 04 D1: `tests/cli.rs:15450-15482` checks a retry that ends
  without a conflict. The branch, side branch, main tip, index and
  file stay as before. Resetting to `HEAD` instead of the old tip
  failed the branch assertion.
- Round 03 D1: `tests/cli.rs:15535` checks a moved target and a
  changed first stop, then finishes with the matching key. A mutant
  that checks only the target part of the key accepted a wrong stop;
  the test failed.
- No yes: `tests/cli.rs:14914-14958` checks the abort, restored tip,
  clean status, refused finish and no approval or report. Skipping
  the first abort failed the tip assertion. The first stop with an
  ignored file is covered by the probe in `lead-1`, not this test.
- Matching yes and finish: `tests/cli.rs:14963-15123` keeps an
  unrelated ignored file during the retry, saves the yes, requires a
  pass and merge, and checks the merged files, report, worktree,
  branch and issue status. Writing only the delta header failed the
  report assertion.
- Failed gate: `tests/cli.rs:15126-15190` checks no pass after a
  failed gate and rejects a pass for an old tip. Not requiring a
  saved pass to finish failed the refusal assertion.
- Round 01 D1: `tests/cli.rs:15193` rejects a tip on the side of a
  merge, keeping the worktree and branch and writing no report.
  Accepting any ancestor made the finish succeed and failed the test.
- Round 01 D2 and round 02 D2: `tests/cli.rs:15248` checks two
  stops despite saved fixes, refuses the gate check during rebase,
  and finishes after both fixes. Turning rerere on in the first
  rebase staged the old fix and failed the test. The later yes rule
  is in `loop/roles/closer-branch.md:35-42`; it is text, with no mutant.
- Round 02 D1: `tests/cli.rs:15349,15397` checks that the old yes
  ends at abort, even without a close command before the next
  rebase, and that a fresh yes works. Skipping the rebase history
  check made the gate check succeed and failed the test.
- Other paths: probes of `conflict_ignored_paths_safe` checked an
  intermediate add and delete, a file over an ignored directory,
  a possible `~HEAD` name, and a safe sibling add with no deletion.
  The first three were flagged and the last was not. The probe in
  `lead-2` shows the false refusal with a deletion. No mutants for
  these probe cases.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all --
  --check` and `cargo clippy --locked --all-targets --quiet -- -D
  warnings` passed. `cargo test --locked --quiet --lib --test cli`
  and `cargo +1.89 test --locked --quiet` each passed 13 library
  and 341 CLI tests. All nine mutants failed their named test.
- `Contract notes` is `None` in the handoff; no contract note is
  listed for this round.

## Not verified

- No live closer session with a reply from a person. The role text
  says to wait for yes, and the CLI tests run the resulting commands.
  A live session would check how those steps are used together.
