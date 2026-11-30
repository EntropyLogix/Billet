# Decision: B34, round 06

## Verdict

changes needed

## Changes

### D1 (P2) Test the `HEAD0` floor of the main-mode commit proof

- Change: add a test. The code is correct; the floor in
  `accepted_on_main` (crew/bin/crew:798, called with `"$HEAD0"` at :840)
  is not protected: removing it passes every test, and then crew takes a
  commit that is the accepted change plus a revert of the audited commit
  as the proof.
- Where: tests/cli.rs.
- Done when: a test with `Closer::new` (not linked): commit `pre.txt` on
  main and write the new fingerprint in the handoff's `Fingerprint:` line
  (so the audited commit is the `pre` commit); `blt-crew close` (exit 0);
  one commit that removes `pre.txt` and adds `code.txt` and `new.txt`;
  `blt-crew close` exits 2 with the full refusal "files of the accepted
  change of ID were changed by commits on main after the handoff:
  code.txt, new.txt." and its `Next:` line; `Closer::state` and the issue
  status do not change. The mutant that calls `accepted_on_main` without
  `"$HEAD0"` fails it, and so does the mutant that replaces the floor
  check with `true`.

### D2 (P2) Test the point-8 refusal of a closed issue in main mode whose audited commit left main

- Change: add a test. The code is correct (crew/bin/crew:828); the mutant
  that drops line 828 (so the open-issue refusal "the branch was
  rewritten after the handoff" is printed) passes every test.
- Where: tests/cli.rs.
- Done when: a test with `Closer::new_with_committed_code(.., linked =
  false, .., committed = true)`: `blt-crew close`; `c.closed_by_hand()`;
  `git reset -q --keep HEAD~2`; then `c.refused_closed_unchanged()`. The
  mutant above fails it.

### D3 (P2) crew reads and writes only its own `Change:` and `File:` lines

- Change: today `store_change` (crew/bin/crew:730) deletes every line of
  the handoff that starts with `File: ` or `Change: `, also lines the
  developer wrote in the body, and `accepted_list` (:690) and
  `recorded Change` read such lines anywhere in the file. crew must read
  and replace only the lines it wrote itself, in the block after
  `Fingerprint:` at the end of the handoff. Lines in the body stay as
  written and are never taken as accepted files or as `Change:`.
- Where: crew/bin/crew `store_change`, `accepted_list`, the reading of
  `Change:`; tests/cli.rs.
- Done when: a test with `Closer::new` (not linked) adds the lines
  `File: notes about crew` and `Change: not a hash` under `## Changes` in
  the handoff before the first `blt-crew close`; after `blt-crew close`
  (exit 0) both lines are still under `## Changes`, the step-1 command
  names only `code.txt new.txt`, and steps 1–3 run to a closed issue. The
  mutant that restores the whole-file delete in `store_change` fails it.

### D4 (P3) The closer's code commit in main mode takes only the accepted files, also when other files are staged

- Change: the person's round-05 decision says that changes in other files
  do not go into the commit and do not block the closer. The step-1
  command in crew/roles/closer-main.md:11 ends with `git commit`, which
  commits the whole index, so a file another session staged goes into the
  commit, or (when the closer checks `git diff --cached` first, as step 1
  says) blocks the closer on every run. Make step 1 commit only the
  accepted files and leave the other staged files staged; change the text
  of step 1 to match (the check of `git diff --cached` that stops the
  closer is then not needed for other files).
- Where: crew/roles/closer-main.md step 1; crew/README.md if it describes
  it; tests/cli.rs (`Closer::expected(1)` for main mode, if the command
  changes).
- Done when: a test like `crew_closer_leaves_other_uncommitted_files_in_main`
  with `session.txt` staged (`git add session.txt`) before the second
  `blt-crew close`: it prints `Start: step 1 of 3`; after step 1, run as
  printed, the new commit holds only `code.txt` and `new.txt`, and
  `git diff --cached --name-only` still shows `session.txt`; the next
  `blt-crew close` prints `Start: step 2 of 3`. Today's step-1 command
  fails this test.

### D5 (P3) Test the refusal when the handoff has `Change:` but no `File:` lines

- Change: add a test. The guard at crew/bin/crew:838 is not protected:
  without it, `files_git` runs with no paths and the checks and the
  step-1 `git add` cover the whole repository.
- Where: tests/cli.rs.
- Done when: a test with `Closer::new` (not linked): `blt-crew close`;
  remove the `File:` lines from the handoff; `blt-crew close` exits 2 with
  the full refusal "the code of ID is not the code of the last handoff."
  (with its `Code:` lines and `Next:` line as printed), and
  `Closer::state` does not change. The mutant that replaces
  `[ -n "$(accepted_list)" ] ||` at :838 with `true ||` fails it.

### D6 (P3) Main mode: a clear `Next:` after a change in an accepted file

- Change: in main mode, the refusal after the closer's commit when an
  accepted file has uncommitted changes (crew/bin/crew:843, through
  `changed_refusal` at :744–746) has the `Next:` "a person makes main the
  accepted change of round NN again and runs blt-crew close ID, or …".
  This is not simple Basic English (AGENTS.md), gives no real action, and
  has no "again" after `close ID`. Give main mode its own `Next:` in
  simple words that says what a person does: restore these files as they
  are in the closer's commit and run `blt-crew close ID` again, or return
  the issue with `blt rework ID --reason TEXT`. Name the files the same
  way as the other main-mode refusals (no C quotes from
  `git status --porcelain`; a name with a space is printed as it is).
  Branch mode keeps its text.
- Where: crew/bin/crew `main_code` (:841–843), `changed_refusal`;
  tests/cli.rs (`crew_closer` main-mode refusal after step 1).
- Done when: the main-mode test asserts the new full text with its
  `Next:` line; a test (or the same one) with an accepted file
  `new name.txt` changed after step 1 asserts the name without quotes.

### D7 (P3) crew/roles/closer.md: a full sentence and the wrap

- Change: lines 7–9 say "In the main checkout, only the files of the
  accepted change are; other sessions may change other files there." Add
  the missing words ("are the accepted work"). Wrap the permission
  paragraph (line 15 is too long) like the rest of the file.
- Where: crew/roles/closer.md.
- Done when: the sentence is complete, no line of the file is longer than
  the other paragraphs' lines, and the prose check in `crew_closer` still
  passes (update its expected text if it quotes this sentence).

## Rejected points

| Point | Reason |
| --- | --- |
| Q7: another session commits the accepted files with the accepted content together with its own file; crew refuses | Safe refusal. The contract and the round-05 decision ask for proof by a commit that is the accepted change; this commit is not. No change. |
| Handoff note: a path with a newline in its name | crew cannot prove the change and refuses; safe. No change. |
| Handoff note: branch mode after the branch is removed has no `HEAD0` floor and no empty-change case | Out of the round-05 decision; the contract's proof rule for branch mode (an ancestor commit of the branch on main, or the accepted change) is met by the existing tests. No change. |
| Mutants M3 and M20 survive | Equivalent: M3's guard is repeated at :838 with the same refusal; M20's tree differs from main only in files the check before it already proved unchanged. No change. |

## Decided by the person

The person asked the lead to check the texts against AGENTS.md (simple
Basic English). The developer changed old texts only where the closer
replaces "the person closes it" (crew/README.md, crew/roles/lead.md, the
`status` `Next:` for an accepted decision, and the same strings in
tests/cli.rs), which is in the scope of contract point 5. The new texts
that are not clear are D6 and D7.

No other auditor report existed when the lead decided (`blt-crew status
B34` listed only the lead's report).

## Sources

- .blt/docs/6433a1/review/round-06/audit-lead.md (lead-1 … lead-7,
  mutants M1–M22, probes Q1–Q9)
- .blt/docs/6433a1/review/round-06/handoff.md
- .blt/docs/6433a1/review/round-05/decision.md
- `blt show B34` (contract points 1–8)
- AGENTS.md
