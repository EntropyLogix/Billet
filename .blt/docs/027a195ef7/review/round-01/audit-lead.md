# Audit: B189, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B189` printed: "Code:  matches the handoff (HEAD 029422be65285236c9e3de488532cd9aa56accfb diff 971d2c9ad1dd untracked e69de29bb2d1)". The base is main at 029422b; the change is not committed. `Contract notes: None` in the handoff; the issue has no contract note ID.

## Findings

### lead-1 (P2) Old role rules forbid what the work contract allows

- Kind: normal use
- Where: `loop/roles/navigator.md:34` and `:176`, against `:134-135`
- Problem: The new text says to act within the decisions of chapter `cruise` at each stop, and points 4, 5 and 6 can be answered "decide alone" or "alone". Two older rules stay with no exception: "Never pass an answer the person did not agree to." (line 34, for questions of loop roles, which are cruise stops) and "Commit code only when asked." (line 176). A navigator that follows them asks at each stop, which is the problem of this issue. The text has two meanings; AGENTS.md asks for one.
- Reproduce: `grep -n "did not agree\|Commit code only\|decide alone\|within them" loop/roles/navigator.md`. The word "contract" in the sense of the work contract is in no line of `## In the talk` or in the commit rule.
- Expected: These rules say that a decision in chapter `cruise` counts as the person's agreement or request for what it covers. Without such a decision they stay as now.

### lead-2 (P3) The command to record an answer is refused

- Kind: normal use
- Where: `loop/roles/navigator.md:130-132`
- Problem: The text says to make the chapter, then run `navigate decide cruise.TOPIC TEXT`. The topic does not exist yet, so the first command for each new topic is refused.
- Reproduce: in a new project: `blt-loop navigate make`, `blt-loop navigate chapter cruise "Cruise work contract"`, `blt-loop navigate decide cruise.agents "dev codex"`. Output: `blt-loop: there is no topic agents in chapter cruise of ...` and `Next: blt-loop navigate topic cruise.agents`. After that command, `decide` and `decide ... --replaces 1` work.
- Expected: The section names making the topic before `decide`, so its commands work in the order given.

### lead-3 (P3) README question 2 is not the contract text

- Kind: normal use
- Where: `loop/README.md:715`, `tests/cli.rs:48270`
- Problem: The command in question 2 has no backticks: `(blt-loop audit ID --gate)`. The contract, the role text and the other commands in the README have them. The test fixes the different form.
- Reproduce: compare the eight question lines of `blt show B189` with whole lines (`grep -qxF`): role 8 of 8, README 7 of 8.
- Expected: The README line and its test are the same as the contract line.

## Verified claims

- Start with no chapter `cruise`: checked by a probe and the test; the hint is printed with no notes, after `make`, after `remove chapter cruise`, and from a linked worktree.
- Start with chapter `cruise`: checked by a probe and the test; `Work contract: chapter cruise`, no interview hint in the header, also while paused.
- Role text: the eight questions are word for word (8 of 8 whole lines). Chapter `cruise`, one decision for each point, `--replaces N` and the stop rule are there. The old B189 placeholder is gone from the role text and README.
- Mutants, in a copy, with `loop_navigator_start_tells_to_interview_without_work_contract` (passes on the code with no mutant): always present, never present, any chapter counts, hint only when the notes are ready. The test failed for all 4. Points about text and documents: no mutant, as the rules allow.
- Gates, run by me in the worktree: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: exit 0 each. Both test runs: 14, 63, 739 and 23 passed, 1 ignored, as in the handoff.
- Gates run again when the round continued: `fmt`, `clippy` and `cargo +1.89 test`: exit 0. The first `cargo test --locked --quiet`: exit 101, 1 test failed, `loop_engine_repeated_stop_block_appended_and_printed_once` (`tests/cli.rs`). After that: the test alone passed 8 of 8, and the full run with `--no-fail-fast` had exit 0 (14, 63, 739 and 23 passed, 1 ignored). The test is from b275551, and this change does not touch the loop engine. Not a finding of this issue.
- The reproductions of lead-1, lead-2 and lead-3 were run again: same results. The mutants were not run again.
- First-round cases:
  - files: missing notes and notes with no chapter checked by a probe. Unreadable, empty and foreign files: only in report 2, not run again by me.
  - a tool or command failing in the middle of a change: not used here, because the start only reads and prints.
  - parallel work: not used here, because the start writes nothing; main is still at the base of the branch.
  - the repository: start from a linked worktree checked by a probe; the rest not used here, because the new code compares only a chapter name.
  - the system: not used here, because the new code has no path, git or OS call.
  - a run started again or stopped in the middle: checked by a probe. An interview stopped after the chapter is made, with 0 or 1 of 8 points, gives `Work contract: chapter cruise`. This agrees with "Done when", so it is a contract point for the person, not a finding.
- Report 2 (accepted, no findings): its results for the start line, the mutants and the role questions agree with mine. It saw the missing backticks in the README and did not count them. It did not see lead-1 and lead-2.

## Not verified

- Why `loop_engine_repeated_stop_block_appended_and_printed_once` failed once: the log was deleted before it was read. The test has 3 second limits, and other test runs loaded the computer, so a time limit is possible. The log of another failure would confirm.
- Windows and macOS: no such system here; a test run there would confirm.
- What a live navigator does with the two rules of lead-1: only the text was read; a cruise with a role question stop would confirm.
- `blt-loop audit ID --gate` is refused today (checked by a probe). The contract text names it, and B197 adds it. B197 waits for B189, and release B191 waits for both, so it is not a finding.
