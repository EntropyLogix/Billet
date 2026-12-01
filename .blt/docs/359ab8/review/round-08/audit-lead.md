# Audit: B38, round 08 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD `3e0a77f947fc6c83727359aac275410a0dc51d2c`, diff `50b0651792fb`, untracked `e69de29bb2d1`). Audited `/config/workspace/Billet-b38` on `b38-let-crew-roles-act-on-contract-decisions`.

## Findings

### lead-1 (P2) The test allows the wrong order in the developer prompt

- Where: `crew/roles/dev.md:21-25`, `tests/cli.rs:8154-8163`.
- Problem: The test looks for each command on its own. It passes if the prompt tells the developer to revise before unclaiming. The test that runs the commands uses its own fixed order.
- Reproduce: Swap the `blt unclaim` and `blt revise` lines in the prompt (M19). All 54 crew tests pass. In a test registry, `blt revise ID --reason "architect first: more work"` on a claimed issue exited 1 with `issue B1 is claimed and cannot revise`; the issue stayed claimed.
- Expected: A test requires the rendered first-role commands in order: unclaim, revise, note, status.

### lead-2 (P2) The test allows the wrong lead note

- Where: `crew/roles/lead.md:19`, `tests/cli.rs:7860-7874,8326-8335`.
- Problem: The tests check parts of the note, but not the full line the contract requires from the lead.
- Reproduce: In the lead prompt, replace `<one line>` with `<a full transcript>` in the contract-change note only (M17). All 54 crew tests pass.
- Expected: The test requires `blt note ID --by lead "contract changed with the person's approval: <one line>"` with the current issue ID.

### lead-3 (P2) The old revise rule is not tested or clear at install time

- Where: `crew/bin/crew:263-266`, `crew/README.md:223-242,314-317`, `tests/cli.rs:8254-8286`.
- Problem: The tests do not protect the strict time check for a revise with no note count. The install guide names `blt` but does not tell the person that updating the skill alone leaves that old rule in use for new revisions if they keep an old `blt`.
- Reproduce: Change the no-count comparison from `> at` to `>= at` (M18). All 54 crew tests pass. With the installed older `blt` and the new crew script, a fresh revise followed by the chosen role's ready note in the same second did not end the wait. The history did not have a note count. In a fixed-time probe of both roles, a tied note kept the role in `Next:` and a later one returned `Next:` to approval.
- Expected: Tests cover the no-count rule with fixed times. The install guide says that `blt` must also be updated to get same-second ordering for new revisions. Old entries still use the strict time check.

### lead-4 (P3) An early developer command says to approve first

- Where: `crew/bin/crew:237-244,637-639`.
- Problem: The developer command refuses a proposed issue, but tells the person to approve even while `status` says the chosen role goes first.
- Reproduce: In a test registry, claim and unclaim an approved issue, revise with `architect first: more work`, and leave the developer's note. `blt-crew status ID` names the architect. `blt-crew dev ID` exits 2 and says to run `blt approve ID`. The same happens with `designer first: more work`.
- Expected: The developer command still refuses, but points to the same pending role as `status` instead of telling the person to approve first.

## Verified claims

- Round 07 D1: `tests/cli.rs:8254-8286` fixes the times for both roles. M14 and M15 check the old and new note cases. In a separate run of the real commands, both roles kept waiting after an old ready note in the same second. Each new ready note in that second ended the wait.
- Round 07 D2: `tests/cli.rs:8288-8309` gives the latest revise two lines. M16 fails at `:8309`. A separate run with no ready notes returned to the normal approval step.
- Round 07 D3 to D5: `tests/cli.rs:8152-8163,8311-8318,8326-8335` checks both full update commands, both bad prefixes, and the person's choice. M10 to M13 fail at those checks.
- Contract points 3 to 5: In a test registry, `blt update ID --body -` in `claimed` and in `review` changed point 1 and kept point 2. The lead update and note left history intact. `blt show ID --json` showed both notes with the right author, and the next lead and extra auditor prompts both named `blt show ID` as the contract source.
- Gates: `cargo fmt --all -- --check`, `sh -n crew/bin/crew`, `git diff --check`, `cargo test --locked --lib --test cli`, `cargo test --locked`, `cargo +1.89 test --locked`, and `cargo clippy --locked --all-targets -- -D warnings` exited 0. The full tests passed 11 library and 123 CLI tests on stable and on 1.89.

One mutant ran at a time in a scratch copy, not the shared worktree. `cargo test --locked --test cli crew` passed 54 tests without a mutant. It was the test for each row unless noted.

| ID | Point | Change | Result |
| --- | --- | --- | --- |
| M1 | 1 | Developer: allow a decision from any time | Exit 101 at `tests/cli.rs:7618` |
| M2 | 2 | Lead: update with no yes | Exit 101 at `:7856` |
| M3 | 3 | Developer: use `--by lead` | Exit 101 at `:7623` |
| M4 | 4 | Developer: clear history, with the same word count | `cargo test --locked --test cli crew_review_loop`, exit 101 at `:7618` |
| M5 | 5 | Lead: name only the largest change | Exit 101 at `:7848` and `:8333` |
| M6 | 6 | Match `architect first:` anywhere | Exit 101 at `:8318` |
| M7 | 6 | Count a ready note from any role | Exit 101 at `:8144` |
| M8 | 2, 7 | README: drop the rule for no yes | Exit 101 at `:7355` |
| M9 | 5, 7 | README: audit against the old handoff | Exit 101 at `:7355` |
| M10 | 1 | Developer: use `--body OLD_TEXT` | Exit 101 at `:8160` |
| M11 | 1 | Lead: use `--body OLD_TEXT` | Exit 101 at `:8333` |
| M12 | 6 | Match `designer first:` anywhere | Exit 101 at `:8318` |
| M13 | 6 | Developer: let the role choose | Exit 101 at `:8160` |
| M14 | 6, round 07 D1 | Count the last note at the revise boundary (`NR >= before`) | Exit 101 at `:8272` |
| M15 | 6, round 07 D1 | Skip the first note after the revise (`NR > before + 1`) | Exit 101 at `:8285` |
| M16 | 6, round 07 D2 | Skip revise entries with no text on their first line | Exit 101 at `:8309` |
| M17 | 3 | Lead: ask for a transcript instead of a one-line note | Exit 0 (lead-2) |
| M18 | 6, 7 | Let a tied note end an old revise (`>= at`) | Exit 0 (lead-3) |
| M19 | 6 | Developer: revise before unclaiming | Exit 0 (lead-1) |

## Not verified

The prompt checks do not show how a live agent acts after the person answers. The audit used rendered prompts and real commands in test registries, not a live agent session.
