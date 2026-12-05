# Audit: B89, round 01 (lead)

## Verdict

changes needed only if the person accepts the contract point in lead-1; else accepted.

## Code state

`Code:` line of `blt-loop audit B89`: matches the handoff (HEAD 4324ee0, diff 763ff2adf382, untracked e69de29bb2d1). Audited the worktree `/config/workspace/Billet-b89`, diff against `main` (3 files, 16 insertions, 3 deletions, not committed).

## Findings

### lead-1 (P3) "the word `work`" also matches the words of the old case

- Where: `loop/roles/invoke.md:13-16`, `loop/README.md:284-288`; contract item 1 has the same words.
- Problem: the rule says words start `work` when the person uses "the word `work`", and in the next line says "take over" an issue is not clear. In English the case of this issue is "take over the work on B89": it has the word "work" and also "take over". The two lines then give two answers, and an agent can read the first one and start `work` again. The text follows the contract word for word, so this is a point of the contract, not of the developer's work.
- Reproduce: read `loop/roles/invoke.md:13-16` with the person's words "take over the work on B89".
- Expected: the rule names the command, not a word in a sentence, for example "the command `work` (`work B89`)", so "take over the work on B89" is clearly not clear and the agent asks.

## Verified claims

- Item 1 (`invoke.md`): read in the diff; the new bullet is after "Start only a role ..." and before "Never start the next step ...", with `{{LOOP}}` in place of the command name. `tests/cli.rs:11734-11735` (`loop_invoke_prints_the_value_and_its_rules`) checks the printed output of `blt-loop invoke`; `tests/cli.rs:15793-15794` (`loop_shows_people_only_the_usage_forms`) checks the file. Both in the passing `cargo test`. No mutant: text point, checked by reading.
- Item 2 (`README.md` "Roles from words"): `loop/README.md:284-288` has the same rule. Other README places that point to this section (lines 36, 111, 399) say nothing against it (read).
- Item 3 (Basic English, length): 4 lines added to `invoke.md`, no other line changed; words are simple, one meaning, except lead-1.
- No other copy of the rule: `grep -rni` for "clearly asked", "next step of the loop", "take over" in `loop`, `src`, `docs`, `README.md` finds only these two files. `loop/SKILL.md:33` only points to the output of `invoke`.
- Contract notes: the header of `blt-loop audit B89` lists none; the handoff says none.
- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D warnings` exit 0; `cargo test -q` exit 0, 11 + 213 passed, 0 failed.

## Not verified

- How a real agent reads the new rule with "take over the work on B89" (lead-1). A session test with the `"here"` value and these words would confirm it.
