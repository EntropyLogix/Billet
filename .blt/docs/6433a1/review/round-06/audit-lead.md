# Audit: B34, round 06 (lead)

## Verdict

changes needed

## Code state

crew reports: matches the handoff (HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0
diff 5910dab7e271 untracked 123405cc8c39). I audited the worktree
/config/workspace/Billet-b34 (branch b34-closer-role). Mutants and probes
ran in a copy under the main checkout's `tmp/` (no `.git`, own `target`,
so the test binary reads the copy's `crew/bin/crew`); the copy is deleted.
Probes are tests added to the copy's tests/cli.rs that use the `Closer`
fixture and print the crew output.

The person asked me to also check the texts against AGENTS.md ("Write text
for agents in simple Basic English"). Result: the developer changed old
texts only where the closer takes the place of "the person closes it"
(crew/README.md flow table and loop text, crew/roles/lead.md, the
`Next:` of `status` for an accepted decision, and the same strings in
tests/cli.rs); all are in the scope of contract point 5. Two new texts
are not clear: lead-6, lead-7.

## Findings

### lead-1 (P2) No test protects the `HEAD0` floor of the main-mode commit proof

- Where: crew/bin/crew:798 (`accepted_on_main`, the `floor` check), called
  at crew/bin/crew:840.
- Problem: round-05 D1 asks that in main mode only a commit after `HEAD0`
  gives the proof. The floor does this, but mutants M11
  (`accepted_on_main` without `"$HEAD0"`) and M22 (the floor check
  replaced by `true`) pass all 33 crew tests. Without the floor, crew
  takes a false proof: a commit that holds the accepted change plus a
  revert of the audited commit.
- Reproduce: probe Q8: `Closer::new` (not linked); commit `pre.txt` on
  main and write the new fingerprint in the handoff (so `HEAD0` is the
  `pre` commit); `blt-crew close` (exit 0); one commit that removes
  `pre.txt` and adds `code.txt`, `new.txt`; `blt-crew close`. Real code:
  exit 2, "files of the accepted change of B1 were changed by commits on
  main after the handoff: code.txt, new.txt." With M11: exit 0,
  `Code:  the accepted change of round 01, on main (65a781e)`, step 2
  (`blt close`) printed.
- Expected: a test with this setup asserts the refusal and unchanged
  `Closer::state`; M11 and M22 fail it.

### lead-2 (P2) No test for the point-8 refusal of a closed issue in main mode whose audited commit left main

- Where: crew/bin/crew:828.
- Problem: round-05 D1: when `HEAD0` is not on main, a closed issue gets
  the point-8 refusal `closed_before_integration`. Mutant M18 (line 828
  replaced by `true`, so the open-issue refusal "the audited commit … is
  not on main" is printed) passes all crew tests. The real code is
  correct (probe Q4).
- Reproduce: probe Q4: `Closer::new_with_committed_code(.., linked =
  false, .., true)`; `blt-crew close`; `blt close B1 --reason TEXT`
  (`closed_by_hand`); `git reset -q --keep HEAD~2`; `blt-crew close`.
  Real: exit 2, "B1 is closed, and its accepted code is not on main. A
  person reopens it …" with its `Next:`. With M18: exit 2 with the
  open-issue text "the branch was rewritten after the handoff".
- Expected: a test with this setup uses `refused_closed_unchanged`; M18
  fails it.

### lead-3 (P2) crew deletes lines of the handoff body that start with `File: ` or `Change: `

- Where: crew/bin/crew:730 (`store_change`: `/^Change: / || /^File: / {
  next }` for the whole file) and crew/bin/crew:690 (`accepted_list`
  greps the whole file); `recorded Change` too.
- Problem: crew writes its `Change:` and `File:` lines under
  `Fingerprint:`, but it removes and reads such lines anywhere in the
  handoff. A line the developer wrote in the body (for example in
  "Changes") that starts with `File: ` is silently deleted on the first
  close, and the handoff is not committed at that time, so the text is
  lost. Before the first close (or after a hand edit) the same line would
  also be read as an accepted file.
- Reproduce: probe Q1: `Closer::new` (not linked); add the line
  `File: notes about crew` under `## Changes` in the handoff;
  `blt-crew close` (exit 0). After it, the line is gone from `## Changes`;
  only `File: code.txt`, `File: new.txt` under `Fingerprint:` are left.
- Expected: crew reads and replaces only its own lines in the block after
  `Fingerprint:` (the last lines of the handoff); lines in the body stay
  as written and are never taken as accepted files or as `Change:`. A test
  with a body line `File: …` and `Change: …` shows both lines unchanged
  after `blt-crew close`, and the step-1 command names only the accepted
  files.

### lead-4 (P3) A file another session staged in the main checkout goes into the closer's code commit, or blocks it

- Where: crew/roles/closer-main.md:11 (`git --literal-pathspecs add -A --
  FILES && git commit`).
- Problem: the person's round-05 decision: changes in other files "do not
  go into the commit and do not block the closer". `git commit` commits
  the whole index. A file that another session staged (not only
  untracked or changed) goes into the commit when the command is run as
  printed; when the closer checks `git diff --cached` first, as step 1
  says, it must stop, and every new `blt-crew close` prints the same step
  1 again, so the closer is blocked until a person unstages the other
  session's work. D3 test (c) covers only an untracked file.
- Reproduce: probe Q3: `Closer::new` (not linked); `blt-crew close`;
  `session.txt` written and `git add session.txt`; `blt-crew close` exits
  0, `Start: step 1 of 3`; the printed step-1 command run as given: the
  new commit holds `code.txt`, `new.txt`, `session.txt`.
- Expected: the step-1 command commits only the accepted files, also when
  other files are staged, and leaves the other staged files staged. A test
  like D3 (c) with `session.txt` staged shows the commit holds only
  `code.txt`, `new.txt`, and `git diff --cached --name-only` still shows
  `session.txt`.

### lead-5 (P3) No test for the refusal when the handoff has `Change:` but no `File:` lines

- Where: crew/bin/crew:838.
- Problem: mutant M21 (`[ -n "$(accepted_list)" ] ||` replaced by
  `true ||`) passes all crew tests. Without the guard, `files_git` runs
  with no paths, so the checks and the step-1 `git add -A --` cover the
  whole repository.
- Reproduce: probe Q9: `Closer::new` (not linked); `blt-crew close`;
  remove the `File:` lines from the handoff; `blt-crew close`. Real:
  exit 2, "the code of B1 is not the code of the last handoff." With M21:
  exit 2 with "… the files of the accepted change of B1 () …" (and with
  no other file in the checkout, the check over the whole repository can
  match).
- Expected: a test with this setup asserts the real refusal and unchanged
  `Closer::state`; M21 fails it.

### lead-6 (P3) Main mode: the `Next:` line after a change in an accepted file is not clear

- Where: crew/bin/crew:744–746 (`changed_refusal`), used in main mode at
  crew/bin/crew:843.
- Problem: in main mode the text is "Next: a person makes main the
  accepted change of round 01 again and runs blt-crew close B1, or …".
  "makes main the accepted change" is not simple Basic English (AGENTS.md)
  and says nothing a person can do: main has the closer's commit; what
  changed is the uncommitted text of the named files. "again" is missing
  after `close B1` (other `Next:` lines have it). The file list comes from
  `git status --porcelain`, so a name with a space is in C quotes
  (`"new name.txt"`), while the other main-mode refusals print names
  without quotes.
- Reproduce: probe Q5: `Closer::new` (not linked); `blt-crew close`;
  step 1 run; `code.txt` changed; `blt-crew close` → the text above.
  Probe Q2 (accepted file `new name.txt`) → `…: "new name.txt".`
- Expected: in main mode the `Next:` says in simple words what a person
  does (for example: restore the files as they are in the closer's commit,
  then run `blt-crew close ID` again, or return the issue with
  `blt rework`), and the files are named the same way as in the other
  main-mode refusals. The test of this refusal in `crew_closer` asserts
  the new full text.

### lead-7 (P3) crew/roles/closer.md: a sentence with a missing word and an over-long line

- Where: crew/roles/closer.md:7–9 and :15.
- Problem: "In the main checkout, only the files of the accepted change
  are; other sessions may change other files there." leaves out the
  words "the accepted work", which is not simple Basic English
  (AGENTS.md). Line 15 is longer than the other lines (the wrap was not
  redone after an edit).
- Reproduce: read the file.
- Expected: a full sentence (for example "In the main checkout, only the
  files of the accepted change are the accepted work; …") and the
  paragraph wrapped like the rest of the file.

## Verified claims

Gates, run by me in /config/workspace/Billet-b34, each exit 0:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings` (no warnings)
- `cargo test --locked`: lib 11, cli 100, all pass.
- `cargo +1.89 test --locked`: lib 11, cli 100, all pass.

Previous decision (round 05), item by item (tests read and run by me):

- D1: done. `main_code` checks that `HEAD0` is an ancestor of main
  (crew/bin/crew:827) and accepts an empty change only with that proof.
  Test (a) `crew_closer_closes_committed_main_code_after_main_moved`
  (tests/cli.rs:9525) and test (b)
  `crew_closer_rejects_committed_main_code_after_main_was_rewritten`
  (9566, full refusal with `Next:`, `c.state()` unchanged, status
  `review`) pass. M10 (ancestor check off) fails (b); M16 (no empty-change
  case) fails (a) and (b). Gaps: lead-1 (floor), lead-2 (closed case).
- D2: done. `crew_closer_rejects_closed_main_code_whose_commit_left_main`
  (9590) uses `refused_closed_unchanged`. M17 (the M23 equivalent, line
  846 off) fails it.
- D3: done. Tests (a) 9605, (b) 9641, (c) 9664 pass and assert what the
  decision asks. M15 (step 1 back to `git add -A -- . …`) fails (a); M13
  (the commit check of the accepted files off) fails (b); M12 (the
  uncommitted check after the closer commit off) fails `crew_closer`.
  README 225–244 and closer-main.md step 1 describe it. Gap: lead-4
  (staged file).

Mutants per contract point (each in the copy, `cargo test --locked --test
cli crew`, 33 tests; "killed" = at least one test fails):

- Point 1: M1 ("Never push, unless the" replaced in closer.md) killed by
  `crew_closer`.
- Point 2: M2 (no check of the accepted decision) killed by 3 tests.
- Point 3: M4 (no gates after a moved base) and M5 (no `git rebase
  --abort`) killed by `crew_closer`.
- Point 4: M6 (`git merge --no-edit` for `--ff-only`) killed by 12 tests;
  M7 (main-mode `blt close` without `--summary`) killed by 9 tests.
- Point 5: M8 (status `Next:` for an accepted decision is not the closer)
  killed by `crew_closer` and `crew_review_loop`.
- Point 6: M9 (no same-repository check) killed by
  `crew_closer_refuses_a_registry_outside_the_repository`.
- Point 7: M10, M12, M13, M14 (final compare off: killed by 2 tests), M15,
  M16, M19 (branch removed: `accepted_on_main` always true; killed by 2
  tests) all killed. Survived: M11, M22 (lead-1), M21 (lead-5).
  Equivalent, no finding: M3 (the first `not_handoff` guard off: the
  guard at line 838 gives the same refusal, because a missing `Change:`
  also has no `File:` lines); M20 (final compare on a tree from `HEAD0`
  in place of main: the check before it proves that the accepted files
  are the same in `HEAD0` and main).
- Point 8: M17 killed. Survived: M18 (lead-2).

Other probes:

- Q2: main mode, an accepted change with a deleted file (`gone.txt`) and
  a renamed file with a space (`old name.txt` → `new name.txt`): the
  `File:` lines name all five paths, step 1 quotes them, runs with exit 0,
  and the commit holds `M code.txt`, `D gone.txt`, `R100 old name.txt →
  new name.txt`, `A new.txt`; the next close prints step 2. Correct.
- Q6: first close with an untracked file of another session in main:
  refused "not the code of the last handoff" (contract point 2, as the
  round-05 decision says for the first run). Correct.
- Q7: before step 1, another session commits `code.txt`, `new.txt` (with
  the accepted content) together with its own `later.txt`: refused
  "files of the accepted change of B1 were changed by commits on main
  after the handoff: code.txt, new.txt." Safe; the contract and the
  round-05 decision ask for proof by a commit that is the accepted change,
  and this commit is not. No finding.

## Not verified

- A path with a newline in its name (the handoff's own note): I did not
  run it. A probe with such an accepted file would confirm that crew
  refuses.
