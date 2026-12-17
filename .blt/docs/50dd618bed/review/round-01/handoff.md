# Handoff: B121, round 01

## Summary

blt-loop now supports submodules (gitlinks) and nested checkouts in the
closer, conflict finish and receive. It proves each merged gitlink is the
one in the audited diff or on main, and keeps a nested checkout unchanged
when receive takes a pull request. It also accepts an untracked nested Git
repository as a gitlink when the accepted tree is saved.

## Changes

- `src/loop/close/git.rs`, `src/loop/close/proof.rs`, `src/loop/close.rs`,
  `src/loop/close/gates.rs`: check every gitlink in the merged code against
  the audited diff (new side) and the main target. Main checkout moves with
  a submodule run the gates again; branch gate checks and finish use the
  same proof. A failed proof keeps the 1.5.0 refusal.
- `src/loop/close/conflict.rs`: remove the blanket gitlink stops and check
  the proof on the merged candidate after an approved conflict fix. Update
  the closer branch role text and README.
- `src/loop/receive/preflight.rs`, `src/loop/receive/take.rs`: recognize a
  real nested worktree root with a commit in main, allow its paths to
  overlap incoming paths, and fast-forward the other paths while a
  skip-worktree index guard keeps the nested checkout unchanged. Document
  this in `loop/README.md`.
- `src/loop/fingerprint.rs`: let the checked fingerprint keep the public
  fingerprint input for an untracked nested Git repository with a commit,
  so `accept` lists it once as `A nested` without staging it.
- `tests/cli.rs`, `tests/snapshots/loop/close/branch*/expected.json`: add
  safe and refused cases with real submodules and nested checkouts; update
  the snapshots for the changed role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| B112 closer main moved with a submodule: gates run again and safe path goes on | `tests/cli.rs:18841` uses a real submodule, asserts `Gates: run again`, saves the pass, sees `Gates: still valid`, finishes and closes the issue. `tests/cli.rs:18909` checks a branch move with a real submodule through gates and finish. `src/loop/close.rs:680` forces the gate run on a moved main; `src/loop/close/git.rs:403` checks the gitlink proof. |
| B112 branch accepted gitlink change goes on | `tests/cli.rs:19339` moves a real gitlink on the branch, moves main, runs gates, merges and finishes; main has the accepted gitlink. |
| B112 gitlink not in audited diff or on main is refused as in 1.5.0 | `tests/cli.rs:18867` moves a real submodule after handoff and hides it with `diff.ignoreSubmodules=all`; `close` refuses with `the code of`, leaves the handoff unchanged and keeps the issue in review. `src/loop/close/proof.rs:127` compares the recorded diff hash and main gitlinks. |
| B116 conflict fix touching a gitlink goes on when proof passes | `tests/cli.rs:19606` approves a text conflict whose accepted change moves a real gitlink, keeps both text sides, runs gates, merges and finishes; the accepted gitlink is on main. `tests/cli.rs:19394` resolves a gitlink conflict from main, finishes and closes. `tests/cli.rs:19494` covers a later gitlink conflict in the same rebase; it finishes with the main gitlink. `src/loop/close/conflict.rs:1070` checks the proof. |
| B116 gitlink not in audited diff or on main is refused as in 1.5.0 | `tests/cli.rs:19685` adds a gitlink in the fix; `--check-base` refuses with `touches a gitlink (submodule)`, leaves the saved approval and pass unchanged; after merge both finish forms refuse and keep the worktree, branch and issue. |
| B134 receive takes a pull request whose paths overlap a nested checkout, without changing it | `tests/cli.rs:39384` (checkout present before merge), `tests/cli.rs:39396` (checkout made during merge before fast-forward) and `tests/cli.rs:39390` (whole nested directory ignored) use a real nested checkout. They assert exit 0, `Merged: #7`, `Main: fast-forwarded to <sha>`, both tips at the merged commit, the nested draft bytes, nested status and nested HEAD unchanged. `src/loop/receive/preflight.rs:106` detects the root; `src/loop/receive/take.rs:1178` guards the index during fast-forward and `src/loop/receive/take.rs:1287` runs it. |
| B134 refusal stays as in 1.5.0 when the nested checkout proof fails | Existing tests `tests/cli.rs:39167` (overlapping dirty document stops) and `tests/cli.rs:39402` (dirty files of the pull request stop) pass; a non-nested overlapping path still gets `main has changes that are not committed.` |
| B158 round 06 note: accept lists an untracked nested repository once without git add | `tests/cli.rs:48656` creates a nested Git repository with a commit, checks the public fingerprint and warning are unchanged, `accept --no-audit` succeeds, the real index bytes stay the same, the round 02 change list is `A nested`, and the path stays untracked and unstaged. `src/loop/fingerprint.rs:58` recognizes the nested worktree root. |
| Documentation and role text | `loop/README.md`, `loop/roles/closer-branch.md` and the two updated close snapshots describe the proof, the conflict rule and the receive nested checkout behavior. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `git diff --check`: passed.
- `cargo clippy --locked -q --all-targets -- -D warnings`: passed.
- `cargo test --locked -q`: passed (14, 0, 60, 635 passed and 1 ignored, 23).
- `cargo +1.89 test --locked -q`: passed (same counts).
- `cd /config/workspace/Billet-b121 && blt-loop fingerprint`:
  `HEAD c4b13672eaf0e2b256d31e1c3dc4aa78948c48a1 diff 28cc85ff7b29 untracked e69de29bb2d1` (no untracked warning).

## Disputed

Designer and Architect are not reviewed. I asked if the architect or
designer goes first, but this run is non-interactive and the question was
cancelled, so I went on from the contract. Assumptions: "the one in the
audited diff" means the new-side gitlink of the accepted change (branch
tree or conflict approval range); "on main" means the main tree of the
merge target (or the moved main HEAD in the main checkout); the B158 round
06 accept note is in B121 scope as the person moved it there.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b121
Branch: b121-support-submodules-and-nested-checkouts-in-blt-loop
Fingerprint: HEAD c4b13672eaf0e2b256d31e1c3dc4aa78948c48a1 diff 28cc85ff7b29 untracked e69de29bb2d1
