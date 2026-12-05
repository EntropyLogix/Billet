# Audit: B89, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` line of `blt-loop audit B89`: matches the handoff (HEAD 4324ee0, diff 621bec7827b6, untracked e69de29bb2d1). Audited the worktree `/config/workspace/Billet-b89`, diff against `main` (3 files, 19 insertions, 3 deletions, not committed).

## Findings

none

## Verified claims

- Round 01 D1 (lead-1): done. `loop/roles/invoke.md:13-18` and `loop/README.md:284-289` name the command `work` (`work B89`) and say that "take over the work on B89" is not clear (read in the diff). `grep -rn "the word \`work\`" loop src docs README.md` finds nothing.
- Item 1 (`invoke.md`): new bullet after "Start only a role ..." and before "Never start the next step ..."; `work` starts only for the command `work` or words such as "run the whole loop" / "run the supervisor"; "take over", "continue", "do" are not clear, also with the word "work"; the agent asks which role or `work` and recommends the next step from `{{LOOP}} status ID` (read). `tests/cli.rs:11734-11735` (`loop_invoke_prints_the_value_and_its_rules`) checks the printed output of `blt-loop invoke`; `tests/cli.rs:15793-15794` (`loop_shows_people_only_the_usage_forms`) checks the file. Both pass in `cargo test`. No mutant: text point, checked by reading and by these tests.
- Item 2 (`README.md` "Roles from words"): `loop/README.md:284-289` has the same rule, with "the agent asks" in place of "ask" and `blt-loop` in place of `{{LOOP}}` (read).
- Item 3 (Basic English, length): one bullet of 6 lines in `invoke.md`, no other line changed; simple words, one meaning; the lead-1 conflict of round 01 is gone (read).
- No other copy of the rule: `grep -rn` for "whole loop", "take over", "clearly asked" in `loop`, `src`, `docs`, `README.md` finds only these two files.
- Contract notes: the header of `blt-loop audit B89` lists none; the handoff says none.
- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy -q --all-targets -- -D warnings` exit 0; `cargo test -q` exit 0, 11 + 213 passed, 0 failed.

## Not verified

- How a real agent reads the rule with "take over the work on B89". A session test with the `"here"` value and these words would confirm it.
