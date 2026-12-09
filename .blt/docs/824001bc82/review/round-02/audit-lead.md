# Audit: B134, round 02 (lead)

## Verdict

changes needed

## Code state

The worktree matched the handoff: HEAD `07f5641b98ba59c76b30c2e5dbdfbfd50edbc146`,
diff `beb7548748fb`, untracked `e69de29bb2d1`. The diff from the common
base changes `loop/bin/loop`, `tests/cli.rs`, and `loop/README.md`.
The probes and mutants ran in copies. `git status --short` still lists
only those three files in the worktree.

## Findings

### lead-1 (P1) Receive takes a PR during a local cherry-pick

- Where: `loop/bin/loop:4073`, `loop/bin/loop:4209`,
  `loop/bin/loop:6063`, and `loop/bin/loop:6107`.
- Problem: The operation check sees `MERGE_HEAD` but not
  `CHERRY_PICK_HEAD`. Once the conflict is staged, the path check lets
  the change through. The mock GitHub merge moves `origin/main`;
  the local fast-forward stops with
  `fatal: You have not concluded your cherry-pick (CHERRY_PICK_HEAD exists).`
  The `Next:` line tells the person to pull without first ending the
  cherry-pick.
- Reproduce: Make two commits that change the same issue title on
  different branches. On `main`, run `git cherry-pick local-work`.
  Resolve the conflict and stage just that issue file, but do not
  continue. Receive a PR for a different issue. The probe found status
  `M ` for the staged issue file, `CHERRY_PICK_HEAD` present and no
  `MERGE_HEAD`. Against the base script, receive refused before the
  mock merge. Against the handoff, it merged the PR and returned
  `Verdict: merged`. Local `HEAD`, the marker, and the staged file
  stayed in place.
- Expected: Refuse before the GitHub merge and say to finish or stop
  the cherry-pick before retrying. If it starts after the GitHub merge,
  leave local `main` in place and say how to end it before pulling.

### lead-2 (P2) An issue-shaped file passes without an issue

- Where: `loop/bin/loop:4101-4124`.
- Problem: An open or closed issue path is accepted by name alone.
  The registry lookup covers only documents. A new file with a valid
  key in its name but with no issue in it is not a change to another
  issue.
- Reproduce: In the owner checkout, write `not an issue` to an
  untracked `.blt/open/1abcab.md`. `blt show 1abcab --json` refuses:
  `missing frontmatter fence`. Receive a PR for a different key.
  The base script refused before the mock merge. The handoff returned
  exit 0 and `Verdict: merged`; both `main` tips moved and the bad
  file stayed in the checkout.
- Expected: Refuse before the GitHub merge when the local file does
  not belong to an issue. A valid local issue file for a different key
  can still pass.

## Verified claims

| Claim | Proof |
| --- | --- |
| Keep local work on another issue | `tests/cli.rs:28633` checks the linked session, new tip, same status, same staged claim, unstaged note, and new document. The test failed when the linked worktree was made to block receive. |
| Stop for a PR path or a change to its issue | `tests/cli.rs:28723` checks a changed PR file and a new document for its key, with no mock merge or local move. The test failed when the check for the same issue key was removed. |
| Check for a new conflict again before the fast-forward | `tests/cli.rs:28771` checks the mock merge, the stop and `Next:` line, the two tips, and the preserved edit. The test failed when the dirty check before the fast-forward was removed: Git hit the conflict instead. A separate probe added a new document for the PR key at mock merge time, at a path not in the PR. Only origin moved; the document and `Next:` line stayed. |
| Stop for changes outside `.blt/` | The existing dirty `dirty.txt` check in `tests/cli.rs:28529` passed. No mutant: this check is not new or changed. |
| Round 01 D1: stop for a local merge | `tests/cli.rs:28818` checks the stop and `Next:` line, no mock merge, and the same local `HEAD`, `MERGE_HEAD`, staged path and origin tip. The test failed when the merge check was skipped. |
| Round 01 D2: check that a document has an issue | `tests/cli.rs:28860` checks that an orphan document stays and neither tip moves. The test failed when the registry lookup was skipped. `tests/cli.rs:28892` checks that a new document for another issue survives the local fast-forward. The test failed when the fast-forward required a clean checkout. A separate probe kept a valid document with a newline and a space in its name; no mutant was needed for this probe. |
| Gates | `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`, and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed. `cargo test --locked --quiet --test cli loop_receive_` passed (28 tests). `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` passed (363 tests each). No mutants for gates. |

`blt show B134` lists no contract note IDs. The handoff lists none.

## Not verified

No live GitHub merge was run. The receive tests and probes use a mock
GitHub merge with local Git repositories.
