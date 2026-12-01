# Audit: B38, round 07 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD `3e0a77f947fc6c83727359aac275410a0dc51d2c`, diff `f1b16e46161d`, untracked `e69de29bb2d1`). Checked `/config/workspace/Billet-b38` on `b38-let-crew-roles-act-on-contract-decisions`.

## Findings

### lead-1 (P1) An old ready note can end a new first-role step

- Where: `crew/bin/crew:258-263`, `src/clock.rs:30-34`.
- Problem: The note and the revise can get the same time even when the note came first. `first_role` counts that note as new and skips the role.
- Reproduce: In a test registry, add an approved issue, leave `blt note ID --by architect "contract ready: old work"`, claim and unclaim it, then run `blt revise ID --reason "architect first: new work"`. Leave the developer's handoff note and run `blt-crew status ID`. The probe got `08:55:17` on both entries and `Next:` said to approve. Repeated with `designer` and `design ready:`; `Next:` said to approve there too.
- Expected: An old note does not end the new step, even in the same second. A new ready note from the chosen role ends the step, even in that second.

### lead-2 (P1) A later revise with two lines leaves the old first role in place

- Where: `crew/bin/crew:252-256`, `src/commands.rs:851-860`.
- Problem: `first_role` skips a `revised:` history line with no space after the colon. This is the form Billet writes for a reason with more than one line.
- Reproduce: On a new approved issue, run `blt revise ID --reason "architect first: old work"`, `blt approve ID`, then `blt revise ID --reason` with one argument that has `Needs more detail` and `No first role this time` on two lines. Leave no ready notes. In the probe `blt show` had both revise entries, but `blt-crew status ID` still gave `Next: blt-crew architect B3 (the last blt revise sends it to the architect first)`.
- Expected: `Next:` shows the normal approval step. It does not act on an older revise.

### lead-3 (P2) The role tests do not check the exact update command

- Where: `crew/roles/dev.md:16`, `crew/roles/lead.md:17`, `tests/cli.rs:8152,8248`.
- Problem: The checks for the rendered roles accept any `blt update` text. They do not test `--body -` for either role.
- Reproduce: Change `--body -` to `--body OLD_TEXT` in the update command of either role, one at a time. All 54 crew tests pass for M10 and M11.
- Expected: The role tests require `blt update ID --body -` with the current issue ID for both roles.

### lead-4 (P2) Only the architect's reason is tested for a bad prefix

- Where: `crew/bin/crew:255`, `tests/cli.rs:8224-8239`.
- Problem: The tests do not catch a designer reason matched in the middle of the line.
- Reproduce: Change the `designer first:` case to match anywhere in the reason, as in M12. All 54 crew tests pass.
- Expected: On a new issue with no ready notes, the reason `the designer first: wrong form` gives the normal approval line, not the designer step.

### lead-5 (P2) The developer test does not check who decides to revise

- Where: `crew/roles/dev.md:21`, `tests/cli.rs:7605-7637,8149-8162`.
- Problem: The tests check the commands but do not check that their use depends on the person's choice in the developer session.
- Reproduce: Change `If the person chooses the architect or designer first` to `If you choose the architect or designer first` in the developer role. All 54 crew tests pass for M13.
- Expected: A check on the rendered developer role rejects that change.

## Verified claims

- Round 06 D1: `tests/cli.rs:8224-8239` uses a fresh issue without ready notes. M6 fails at `:8235`.
- Round 06 D2: `tests/cli.rs:8181-8182` adds the developer's ready note and still checks for the architect. M7 fails at `:8144`.
- Round 06 D3: `tests/cli.rs:7347` checks the README rule for no approval. M8 fails at `:7355`.
- Contract points 3 to 5: In a test registry, after review I used `blt update ID --body -` to replace point 1 and left the lead note. `blt show ID --json` showed the new point 1, kept point 2, and kept the same history. After rework and a new review, both auditor headers told the reader to run `blt show ID` for the contract. It returned the new text (`crew/bin/crew:855,888`).
- Gates in `/config/workspace/Billet-b38`: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --lib --test cli`, `cargo +1.89 test --locked`, and `git diff --check main` all exited 0. Both test gates passed 11 lib and 123 CLI tests. For the test runs, an empty `.git` and `GIT_CEILING_DIRECTORIES` in the test temp root kept discovery out of the real registry.

Mutants ran one at a time in a temp copy under `tmp/`. The copy was removed. The unedited `cargo test --locked --test cli crew` passed 54 tests. The table says which test ran for each change.

| ID | Point | Change | Test and result |
| --- | --- | --- | --- |
| M1 | 1 | Developer: allow a change from any time | `crew_review_loop`, exit 101 at `tests/cli.rs:7618` |
| M2 | 2 | Lead: allow an update after the person sees the text, with no yes | `crew_review_loop`, exit 101 at `:7856` |
| M3 | 3 | Developer: write the note `--by lead` | `crew_review_loop`, exit 101 at `:7623` |
| M4 | 4 | Developer: tell the role to clear the history | `crew_review_loop`, exit 101 at `:7618` |
| M5 | 5 | Lead: name only the largest contract change | `crew_review_loop`, exit 101 at `:7848` |
| M6 | 6 | Match `architect first:` anywhere in the reason | `crew`, exit 101 at `:8235` |
| M7 | 6 | Treat a ready note from any role as done | `crew`, exit 101 at `:8144` |
| M8 | 2, 7 | README: remove the rule for no yes | `crew`, exit 101 at `:7355` |
| M9 | 7 | README: tell the next auditors to use the old handoff | `crew_review_loop`, exit 101 at `:7355` |
| M10 | 1 | Developer: pass `OLD_TEXT` instead of `-` as the body | `crew`, exit 0 (lead-3) |
| M11 | 1 | Lead: pass `OLD_TEXT` instead of `-` as the body | `crew`, exit 0 (lead-3) |
| M12 | 6 | Match `designer first:` anywhere in the reason | `crew`, exit 0 (lead-4) |
| M13 | 6 | Developer: let the role decide to revise | `crew`, exit 0 (lead-5) |

## Not verified

The role checks test the rendered text, not how an agent acts in a live session.
