# Audit: B34, round 01 (lead)

## Verdict

changes needed

## Code state

crew printed `Code: matches the handoff (HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0 diff d18ca69a3640 untracked 3c9aa2fa9626)`
for /config/workspace/Billet-b34 (branch b34-closer-role). I audited that
tree. Probes ran in /config/workspace/Billet/tmp/b34-audit with the
worktree's `target/debug/blt` and `crew/bin/crew`; mutants ran in a copy of
the worktree there.

## Findings

### lead-1 (P2) Registry commit fails when the registry is not at the top of the main checkout

- Where: crew/roles/closer-branch.md step 6, crew/roles/closer-main.md
  step 3 (`cd {{MAIN}} && git add -A -- ':(glob).blt/*/{{KEY}}.md' {{DOCS}}`);
  crew/bin/crew `role_close` sets MAIN to the git top level, while KEY and
  DOCS are relative to ROOT (the registry's directory).
- Problem: crew supports a registry in a subdirectory of the checkout
  (`locate` uses `find_registry "$main${here#"$CODE"}"`), and with BLT_DIR
  ROOT is `dirname` of the named `.blt` (read in `locate`). Then ROOT is
  not MAIN, and the printed registry commit names paths that do not exist
  under MAIN. It fails at the last step, after the worktree and branch are
  removed and the issue is closed, so the issue stays closed but
  uncommitted on main. Contract point 4 is not met there.
- Reproduce: `git init repo; mkdir repo/sub; cd repo/sub; blt init`,
  add and approve B1, commit, `git worktree add -b b1 ../repo-b1`; from
  `repo-b1/sub` run `blt-crew dev B1`, change code, write the fingerprint,
  `blt review`, `blt-crew audit B1`, set the verdict to accepted,
  `blt-crew close B1`, and run the printed commands in order. Step 6 gives
  `fatal: pathspec ':(glob).blt/*/7f873b.md' did not match any files`;
  `git status` shows ` D sub/.blt/open/7f873b.md`, `?? sub/.blt/closed/`,
  `?? sub/.blt/docs/`.
- Expected: the printed registry commit stages exactly the issue's files
  wherever the registry is inside the main checkout's repository, in both
  modes. When the registry is not inside that repository (BLT_DIR naming
  another place), crew refuses before any step, with a message that
  says why (see "Decided by the person" in the decision).

### lead-2 (P2) No test protects "stop on a conflict or a failed gate"

- Where: crew/roles/closer.md (stop rule), crew/roles/closer-branch.md
  step 2; tests/cli.rs `crew_closer`.
- Problem: contract point 3 requires the closer to stop on a conflict or a
  failed gate and change nothing more. The test checks only the words
  "stop at once" and "run the repository's gates". Mutant M25 (remove
  "On a conflict, run `git rebase --abort` ... and stop.", remove "If a
  gate fails, stop.", and change the stop rule's list to "(a git or Billet
  error)") survives: `cargo test --test cli crew_` gives 10 passed.
- Reproduce: apply M25 in a copy and run `cargo test --locked --test cli crew_`.
- Expected: a test fails when the closer text no longer tells it to stop
  (and abort the rebase) on a conflict, or to stop on a failed gate.

### lead-3 (P2) No test protects "for this issue only" and "never start close yourself"

- Where: crew/roles/closer.md first paragraph after the title; crew/SKILL.md
  "Your own choice"; tests/cli.rs.
- Problem: contract point 1 gives the permission for this issue only, and
  only when the person runs the command. Mutant M2 (remove "for this issue
  only," from closer.md) and mutant M15 (remove `close` from the roles
  SKILL.md says an agent never starts itself) both survive (10 passed).
- Reproduce: apply M2 or M15 in a copy and run the crew tests.
- Expected: each of these mutants makes a test fail.

### lead-4 (P3) The flow table row and the lead's hand-over are not protected

- Where: crew/README.md table row 5; crew/roles/lead.md "Nothing to
  change"; tests/cli.rs:7547 area.
- Problem: mutant M16 (row 5 back to "the person runs `blt close ID
  --reason ...`") and mutant M14 (lead.md back to "The person closes the
  issue") survive. The flow test checks only the sentence after the table.
  These are the places, next to `status`, where the person sees that the
  closer comes after an accepted decision.
- Reproduce: apply M16 or M14 in a copy and run the crew tests.
- Expected: each mutant makes a test fail.

### lead-5 (P3) Refusal with an empty branch name when the handoff has no Worktree/Branch lines

- Where: crew/bin/crew `role_close`, branch check.
- Problem: for a handoff without `Worktree:`/`Branch:` lines (older
  handoffs), `code_dir` falls back to ROOT and BRANCH is empty. crew prints
  `the code of B1 is not on the branch the handoff names: ... (branch ).`
  and `Next: check out  in ..., then run blt-crew close B1 again`, which
  the person cannot follow.
- Reproduce: in a main-checkout probe, delete the `Worktree:` and
  `Branch:` lines from an accepted round's handoff and run
  `blt-crew close B1`.
- Expected: crew refuses with a message that says the handoff does not
  record where the code is, and a `Next:` line that can be followed
  (for example, a new round through `blt-crew dev`).

### lead-6 (P3) Safety checks in the steps are not protected

- Where: crew/roles/closer-branch.md steps 1 and 6, crew/roles/closer-main.md
  step 3.
- Problem: mutants M10 and M11 (remove "Before the commit,
  `git diff --cached --name-only` must show only those files ...") and
  M12 (remove "If `git status --porcelain` still shows changes after the
  commit, stop.") survive.
- Reproduce: apply each in a copy and run the crew tests.
- Expected: each mutant makes a test fail.

## Verified claims

- Gates in /config/workspace/Billet-b34: `cargo fmt --all -- --check` OK;
  `cargo clippy --locked --all-targets -- -D warnings` finished without
  warnings; `cargo test --locked`: 11 (lib) and 77 (cli) passed.
- Point 1: `close` in usage and dispatch; mutant M1 (remove the `close)`
  case) killed (8 passed). "Never push" in closer.md; mutant M3 killed.
- Point 2: not accepted refused; mutant M4 (accept any existing verdict)
  killed. Fingerprint refused; mutant M5 (`matches*` check made always
  true) killed. Wrong branch refused; mutant M18 killed. Mode choice;
  mutant M17 (always branch mode) killed.
- Point 3: rebase is printed before merge (order assertion, read in
  `crew_closer`); "run the repository's gates" is checked (but see lead-2).
- Point 4: order commit, rebase, merge, remove, close, registry commit is
  asserted in `crew_closer` and matches the person's decision in the notes.
  The printed commands run as-is in my probe for a registry at the top
  (and in the test). `blt close` changes only the issue's own file, also
  when another issue depends on it (probe r2: ` D .blt/open/<key>.md`,
  `?? .blt/closed/`). Mutant M9 (drop "Never use --force or -D") killed.
- Point 5: `status` prints `Next: blt-crew close B1 (the closer integrates
  and closes it)` after an accepted decision (probe r4); mutant M13 (old
  Next text) killed. The closer is also named in the `dev` refusal Next,
  in the lead's text, and in `flow` (probe r4). An extra auditor ends with
  the `status` Next line (audit.md rule), so it names the closer too.
- Main checkout mode (the person's decision): the closer prints the mode
  line and no rebase, merge or removal (probe r4 and `crew_closer`).
- Mutants that survive but are text without a contract point of their
  own: M19 (main mode "do not run the gates again"), M20 ("do not run the
  next steps"), M21 ("Do not change code ... stop"), M22 ("Do this from
  MAIN"). The stop rule's "stop at once" still covers M20 and M21.

## Not verified

- A worktree with ignored build output (`target/`): `git worktree remove`
  without `--force` should accept ignored files; I did not run it with a
  real `target/` directory. A run in such a worktree would confirm it.
- `shellcheck` is not installed here; not run.
- After a stopped closer run (for example `blt close` fails after the code
  commit), `blt-crew close` refuses with "the code of B1 is not the code of
  the last handoff" and `Next: restore the code of round 01, or a person
  returns it with blt rework`, although the code is the same, only
  committed (probe r4). The contract does not ask for a resume, so this is
  a point for the person, not a finding.
