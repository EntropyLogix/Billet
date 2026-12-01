# Audit: B38, round 09 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD `3e0a77f947fc6c83727359aac275410a0dc51d2c`, diff `28d5883330f8`, untracked `e69de29bb2d1`). Audited `/config/workspace/Billet-b38` on `b38-let-crew-roles-act-on-contract-decisions`.

## Findings

### lead-1 (P2) Tests allow an update before the person sees the new text

- Where: `crew/roles/dev.md:15-20`, `crew/roles/lead.md:16-20`, `tests/cli.rs:7604-7624,7838-7857,8134-8145,8352-8369`.
- Problem: Tests look for the preview, the yes rule, and the update command on their own. They pass if a role runs the update after a yes and only then shows the exact text. Point 2 needs a yes to that text before the update.
- Reproduce: In a scratch copy, move the "show the exact replacement text for every changed point" step after the `blt update` and its yes rule in the developer prompt (M10). Run `cargo test --locked --test cli crew`: 54 passed, exit 0. Restore the file and do the same in the lead prompt (M13): 54 passed, exit 0.
- Expected: Tests for both rendered prompts fail if the update can come before the exact text is shown and approved. Keep the current order in both prompts.

## Verified claims

- Round 08 D1: `tests/cli.rs:8158` checks the person's choice, all four commands in order, and when to stop. M6 fails at that check.
- Round 08 D2: `tests/cli.rs:8364` checks the full lead note, with the current issue ID. M3 fails at that check.
- Round 08 D3: `tests/cli.rs:8309` checks older, tied, and later notes for an old revise. M8 fails on the tie. `tests/cli.rs:8274,8287` checks same-second order with a note count. M11 and M12 fail there. `crew/README.md:247-248,316-320` says to update both parts and explains the old rule. In a test registry, both roles stayed in `Next:` with an older or tied legacy note and left `Next:` with a later note. With a count, only the fresh same-second note ended the wait.
- Round 08 D4: `tests/cli.rs:8128-8130,8172,8207,8222` checks exit 2, the same `Next:` as `status`, no approval hint while the role is pending, and the normal refusal otherwise. M9 fails at the `Next:` check. A separate test registry gave the same result for both roles and let each named role start.
- Contract points 1, 3, 4, and 5: In a test registry, `blt update ID --body -` changed only point 1 in both `claimed` and `review`. `blt show ID --json` showed that point 2, history, and status stayed the same and that each note had the right author. In the next round, both auditor prompts named `blt show ID` as the contract, and it showed the new text.
- Gates: `cargo fmt --all -- --check`, `sh -n crew/bin/crew`, `git diff --check`, and `cargo clippy --locked --all-targets -- -D warnings` exited 0. `cargo test --locked --test cli crew` passed 54 tests; `cargo test --locked --lib --test cli` and `cargo +1.89 test --locked` passed 11 library and 123 CLI tests each. The first test run hit a fixture error because `TMPDIR` was under the real registry. A Git boundary in the scratch directory fixed the fixture without changing code or tests.

Each mutant ran alone in a scratch copy with `cargo test --locked --test cli crew`. The first run added three fixture errors to the control and each mutant; the check in each failure row below is a new test failure, not a fixture error. The clean control and the two surviving mutants each passed 54 tests.

| Mutant | Point | Change | Result |
| --- | --- | --- | --- |
| M1 | 1 | Developer: allow a decision from any time | New failure at `tests/cli.rs:7614` |
| M2 | 2 | Lead: allow an update without yes | New failure at `tests/cli.rs:7842` |
| M3 | 3, D2 | Lead: ask for a transcript instead of a one-line note | New failure at `tests/cli.rs:8364` |
| M4 | 4 | Developer: clear history | New failure at `tests/cli.rs:7614` |
| M5 | 5 | Lead: name only the main changed point | New failures at `tests/cli.rs:7834,8359` |
| M6 | 6, D1 | Developer: revise before unclaim | New failure at `tests/cli.rs:8158` |
| M7 | 7 | README: drop the rule for no yes | New failure at `tests/cli.rs:7355` |
| M8 | 6, D3 | Let a tied note end an old revise | New failure at `tests/cli.rs:8309` |
| M9 | 6, D4 | Tell the person to approve while the first role is pending | New failure at `tests/cli.rs:8129` |
| M10 | 2 | Developer: run the update before showing the text | Exit 0; see `lead-1` |
| M11 | 6 | Count the last note before the revise as new | New failure at `tests/cli.rs:8274` |
| M12 | 6 | Skip the first note after the revise | New failure at `tests/cli.rs:8287` |
| M13 | 2 | Lead: run the update before showing the text | Exit 0; see `lead-1` |

## Not verified

The audit checked rendered prompts and commands in test registries. It did not run a live session with a person and an agent.
