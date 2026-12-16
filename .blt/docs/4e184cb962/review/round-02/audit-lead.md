# Audit: B158, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff f826e0247cb6 untracked 7546d61fb213`.
Read the worktree diff from `git merge-base main HEAD` and the new files.
Contract: `blt show B158`, hash `963b166ea436a09e`.

## Findings

### lead-1 (P1) The handoff counts an edit hidden from fingerprint and commit

- Kind: normal use
- Where: `src/loop/close/git.rs:193-217,229-263`, `src/loop/accept.rs:411-434`, `src/loop/close/proof.rs:160-180`.
- Problem: The temporary index drops `assume-unchanged`. The new tree counts an edit that the fingerprint and the closer's real index skip. The closer cannot commit the change it is told to commit.
- Reproduce: In an accepted linked worktree, run `close` to save the tree. Run `git update-index --assume-unchanged hidden` on a tracked file. Edit `hidden` and `code`. `git diff HEAD --name-only` lists only `code`. Run `accept --no-audit`: round 02 lists `M code` and `M hidden`. Start `close` and commit with its `git add -A` step: the commit has only `code`. `close --rebase` exits 2 because the commit does not match round 02.
- Expected: The handoff, fingerprint and closer use the same files. A local edit skipped by Git is not accepted as part of the change.

### lead-2 (P1) The unchanged round points to the wrong step

- Kind: normal use
- Where: `src/loop/accept.rs:352-360,391-400`, `src/loop/status.rs:956-967`, `tests/cli.rs:41291-41298`.
- Problem: An unchanged round with `accepted with notes` points to `close`, which refuses that verdict. The current contract says to use the step from `status`.
- Reproduce: Set the last decision to `accepted with notes`, leave the code unchanged, and run `status` and `accept ID --reason same`. `status` points to `audit`; `accept` exits 2 with `Next: blt-loop close ID`. No registry file changes.
- Expected: Exit 2 with `Next: blt-loop audit ID`. Keep `close` as the step for `accepted` and leave the closer's verdict rules alone.

### lead-3 (P1) A file name can look like a Git operation

- Kind: normal use
- Where: `src/loop/accept.rs:231-263`.
- Problem: The search for Git operation text also reads the file list in `git status --long`. A file name can make `accept` refuse a worktree with no operation.
- Reproduce: In a changed worktree after acceptance, stage a file named `You are currently rebasing.txt`. `git status --long` lists that name under staged changes. `accept` exits 2 and says the worktree is in the middle of a rebase.
- Expected: Accept the change when no operation is in progress. Still refuse a real merge, rebase or cherry-pick.

### lead-4 (P1) A line break in an untracked name stops acceptance

- Kind: rare system
- Where: `src/loop/fingerprint.rs:132-166`.
- Problem: Git ends each path with NUL. The fingerprint code also splits on LF, so the checked form asks Git to hash parts of a name that do not exist.
- Reproduce: After acceptance, add an untracked file with a name such as `space\nname` with a real LF. `fingerprint` exits 0 and warns once for the correct name. `accept` exits 2 and says Git could not compute the fingerprint.
- Expected: Accept the valid name and list it as one changed path. Keep the public fingerprint compatible and still refuse real Git failures.

### lead-5 (P1) Accept cannot find a registry that status can find

- Kind: rare system
- Where: `src/loop/accept.rs:513-534`, `src/store.rs:316-342`.
- Problem: `accept` finds the registry a second way. That code splits `rev-parse` output on LF, which can be part of the main checkout path.
- Reproduce: Set up a main checkout with a name ending in LF and a linked worktree with a plain name. Use a valid review handoff with no decision and run from the linked worktree. `status` reads the issue and the handoff. `accept ID --reason checked --no-audit` exits 2: `git rev-parse` returned 5 lines instead of 3.
- Expected: Read and write the same registry that `status` uses. Save the decision and note in the main checkout.

### lead-6 (P2) A refusal can finish a save for a different issue

- Kind: forced failure
- Where: `src/loop/accept.rs:522-557`, `src/store/review_write.rs:145-158`.
- Problem: `accept` recovers the registry's pending save before it checks the target issue. The status refusal promises no file change but can write a different issue's note and remove the journal.
- Reproduce: Use `tests/cli/loop_accept_fault.c` to stop `accept B1 --no-audit --reason checked` after it renames `decision.md` and before it writes B1. With B2 still open, run `accept B2 --reason checked`. It exits 2 with `Next:`, but B1's issue file changes and the pending journal is gone.
- Expected: A refusal for B2 leaves the files alone. A retry for B1 still finishes the save once.

## Verified claims

- A, case 1: A probe checked the refusal without `--no-audit`, then wrote a decision with `None.` and closed the issue. `tests/cli.rs:41302-41344` also checks the full decision text, note, `status` and `report`.
- A, case 2: Probes checked the full audit message without a saved tree and the link removal with a saved tree, both with a lead decision and with `--no-audit`. Both link probes kept the real commit on main and closed the issue. `tests/cli.rs:41347-41419,41472-41673` also checks A/M/D, the note, status and report.
- A, refusals: `tests/cli.rs:41070-41299,41872-41937` checks exit 2, `Next:` and file state. It checks the equal fingerprint with `accepted` but not with `accepted with notes`. The latter fails in the probe for lead-2. The handoff's `Disputed` entry predates the approved contract at hash `963b166ea436a09e`.
- D1: A probe kept three accepted commits after a fast-forward and closed the issue. A different third commit was refused and left the issue in review. `tests/cli.rs:41981-42032` checks both cases.
- D2: With the fault hook, a retry after a stop saved one note in each case and made no extra round. `tests/cli.rs:42211-42345` also checks sync failures. The refusal for a different issue fails in lead-6.
- D3: A probe made `git diff --binary` fail. `accept` refused with `Next:` and did not change the registry. `tests/cli.rs:42094-42155` also checks the old public output on failure. See lead-4 for a valid path that the checked form refuses.
- D4: A real `git cherry-pick --no-commit` conflict was refused; the index and registry stayed the same. `tests/cli.rs:41883-41937` also checks a merge and rebase. See lead-3 for a false refusal.
- D5: A dirty submodule was refused with `Next:`. After a commit inside it, the probe listed `M sub`. `tests/cli.rs:41941-41977` checks tracked and untracked dirt and the clean commit.
- D6: A probe refused an empty handoff without a note or decision. The case 1 probe worked with all three code fields. `tests/cli.rs:41225-41253` covers missing fields.
- D7: A probe started `audit --extra` by hand, saw it in progress in `status`, and got a refusal with no file change. `tests/cli.rs:41070-41299,42036-42062` also checks managed sessions.
- D8 and B: Probes saw distinct warnings for two names that differ in an invalid UTF-8 byte, no warnings for an ignored folder, a warning for the symlink, and ten warnings plus `... and 2 more` for twelve paths. `tests/cli.rs:41768-41851,42065-42090` checks stdout and exit as well.
- Git contract note: The handoff records the Git rule. `src/loop/fingerprint.rs:132-146` asks Git for non-ignored paths. `src/loop/accept.rs:204-284` asks Git for operation state and unresolved paths; it does not read the operation files.
- Help, flow and prompts: Read the changes in `loop/SKILL.md`, `loop/README.md`, the three role texts and `src/loop/text.rs`. `tests/loop_prompts/prompts.rs:389-400` and the changed snapshots check the prompt text and the two `close` refusal steps. Read the changed text for Basic English.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked -q --all-targets -- -D warnings`, `cargo test --locked -q`, `cargo +1.89 test --locked -q` and `git diff --check` all exited 0. Each suite passed 586 tests with one ignored.
- Mutants: None. Probes check the costly behavior in the changed evidence for A, B and D1 through D8. Text and snapshots do not need mutants. All probes used new temporary projects; `git status --short` showed no change to the audited worktree afterwards.

## Not verified

- The tests and probes ran on Linux with Git 2.43.0. No run on Windows or macOS.
