# Audit: B158, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff 11f89cd89e2a untracked fe28f14bee15`.
Probes ran in new temporary directories. Git status showed no probe changes in either checkout.

## Findings

### lead-1 (P1) Close can take a different symlink than the person accepted

- Kind: normal use
- Where: `src/loop/fingerprint.rs:156-173`, `src/loop/accept.rs:416-442`, `src/loop/close/proof.rs:150-165`.
- Problem: The public fingerprint does not see a change from one directory symlink target to another. The round made by `accept` can record the right Git tree, but `close` trusts the fingerprint and stores the new tree as the accepted change.
- Reproduce: Save the closer tree for round 01. Add untracked `deps -> ../dep-a`, with an existing directory at `../dep-a`, and run `accept B1 --reason "accept link A" --no-audit`. Check `git show CURRENT_TREE:deps`: it says `../dep-a`. Replace the link with `deps -> ../dep-b`, another existing directory. The public fingerprint stays the same. Run the closer steps, including commit, rebase, fast-forward and finish. The issue closes and `git show main:deps` says `../dep-b`.
- Expected: For a round made by `accept`, `close` must not take code other than the code accepted in that round. It must refuse before it lets the closer commit or integrate the new target. The public fingerprint output does not need to change to make close safe.

### lead-2 (P2) The new handoff drops contract notes that still apply

- Kind: normal use
- Where: `src/loop/accept.rs:123-127`, `src/loop/review_role.rs:993-1003`, `loop/roles/lead.md:3-10`.
- Problem: `accept` leaves the new `Contract notes` section empty even when the last handoff has evidence for those notes. The lead prompt demands a finding for each missing ID, even when the lead only needs to audit a small difference.
- Reproduce: Give B1 a contract audit with verdict `accepted with notes` and finding `contract-1 (P3)`. Put `contract-1: done` in the accepted round 01 handoff. Let `close B1` save its tree, edit one tracked file, and run `accept B1 --reason "small change"` and `audit B1`. The new handoff lists only the edited file. Its notes section is empty, but the prompt lists `contract-1` and asks for a finding because the ID is missing.
- Expected: Keep or point to the prior note and its evidence when it is still valid. The new audit checks whether the listed code change affects that evidence. Do not ask for a finding just because the command did not copy the note.

## Verified claims

- Round 02 D1: checked by a probe. `git show` on the saved tree gave the tracked text from Git, not the edit hidden with `--assume-unchanged`. Round 02 listed only the visible edit. `tests/cli.rs:41734-41800` also checks the real closer commit and code on main.
- Round 02 D2: checked by a probe. Both verdicts gave exactly the `Next:` line from `status`; each refusal exited 2 and left the registry unchanged.
- Round 02 D3: checked by a probe. A staged `You are currently rebasing.txt` did not block `accept`. A real two-commit `cherry-pick --no-commit` with paths resolved still did, even without `CHERRY_PICK_HEAD`. `tests/cli.rs:42121-42175` checks merge, rebase, cherry-pick and unresolved paths.
- Round 02 D4: checked by a probe. A real LF in an untracked name gave one warning and one A line; editing its content changed the public fingerprint and the handoff used that fingerprint. `tests/cli.rs:42332-42393` checks a real Git command failure through a stub.
- Round 02 D5: checked by a probe. From a linked worktree with an LF at the end of the main checkout name, `status` saw the handoff and `accept` wrote one decision and one note in the same registry. The branch copy stayed the same.
- Round 02 D6: checked by a probe. After an exit at the decision rename, a refusal for a second issue kept the full registry unchanged, with and without `BLT_DIR`. A retry for the first issue saved one note and no new round.
- Other A claims: `tests/cli.rs:41114-41355,42274-42300` check refusals, exit 2, `Next:` and no change; `41358-41398` checks case 1 through close; `41403-41729` checks the new round, A/M/D paths, report, status and both close paths after a partial commit; `42219-42271` checks finish after a fast-forward and refusal for the wrong final commit.
- B and role text: `tests/cli.rs:42006-42089,42303-42329` check clean and ignored paths, warnings for files and symlinks, escaping, the limit, stdout and exit status. `tests/loop_prompts/prompts.rs:389-402` checks the prompt sources against the snapshots. The usage, flow, skill and loop README name the command. Git supplies the untracked path list; the new checks do not read ignore files or Git operation files. Both contract notes named in the handoff are covered.
- Mutants: none. Independent probes cover the behavior changed by D1 through D6. Text and prompt changes need no mutants. The other tests in the handoff are from earlier rounds.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked -q --all-targets -- -D warnings`, `cargo test --locked -q`, `cargo +1.89 test --locked -q` and `git diff --check` passed. Each test run had 591 passed and one ignored.

## Not verified

No macOS or Windows run. The probes used Linux and Git 2.43.0.
