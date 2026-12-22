# Audit: B274, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B274`: matches the handoff (HEAD ea660dde884c, diff fdff61f82cfa, untracked e69de29bb2d1). Diff read against `main` (ea660dd): `src/loop/answer.rs`, `src/text.rs`, `tests/cli.rs`.

## Findings

### lead-1 (P3) The other write error brings all of the `blt note` error output into the refusal

- Kind: normal use
- Where: `src/loop/answer.rs:291-294` with `src/loop/engine.rs:1873-1876`
- Problem: the refusal puts the full stderr of `blt note` after "blt note failed: ". The navigator gets a `Usage: blt note ID TEXT [--by NAME]` line for a command it did not run, a `See 'blt help note'..` line with two periods, and two prefixes (`blt note failed: blt: note text must ...`). The refusal is three lines before `Next:`.
- Reproduce: probe test in a copy of the worktree, on the `failed_closer_stop` setup: `blt-loop answer B1 stop --reason $'two\nlines'`. stderr:
  ```
  blt-loop: could not write the note for B1: blt note failed: blt: note text must be a single line without control characters or Unicode line separators
  Usage: blt note ID TEXT [--by NAME]
  See 'blt help note'..
  Next: blt-loop status B1
  ```
- Expected: one `blt-loop:` line with the cause (the error line of `blt note`, one prefix, one period at the end), no `Usage:` or `See` lines of `blt note`. The test for the other write error checks this form.

### lead-2 (P3) Tests do not fix how the room for the reason is counted

- Kind: normal use
- Where: `src/loop/answer.rs:280-283`; tests `loop_answer_takes_a_reason_up_to_the_room_left_in_the_note`, `loop_answer_says_how_long_a_reason_may_be_and_changes_nothing` (`tests/cli.rs`)
- Problem: the contract says the refusal gives the length the reason may have "in this answer", and the text before the reason is different for each stop kind. All new tests use one stop (`failed round 01: stop: `, 23 characters) and only ASCII text. Case group, both mutants live through the full suite (`cargo test`):
  - room fixed to `NOTE_MAX - 23` (prefix of the other stops not used);
  - lengths counted in bytes (`len()`) and not in characters.
- Reproduce: make one of the mutants above in a copy of the worktree, run `cargo test`: all pass.
- Expected: a test fails for each mutant: for example a stop with another prefix (probe: `prepare designer=no architect=no contract-audit=no auditors=lead` gives room 402; 403 refused with "takes at most 402.", 402 accepted) and a reason of multi-byte characters at the room and one over it (probe: 477 `é` accepted, 478 refused with "has 478 characters").

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D warnings` exit 0; `cargo test`: all pass (cli 975 passed, 1 ignored).
- Reason at the maximum: test read; 477 accepted, note in `blt show`. Probe: same.
- One over: test read; refusal text and `Next: blt-loop answer B1 stop --reason TEXT` asserted; `blt show` and `status` equal before and after. Probe output same.
- Other write error: test read; asserts "single line" and `blt show` unchanged (see lead-1 for the form of the text).
- "New tests fail without the fix": confirmed by mutants (below): without the pre-check the over-maximum test fails; with the old message the other-error test fails.
- Contract notes: the issue has no `Contract notes:` IDs; handoff says none.
- Code read: the length check and the `blt note` write come before `write_answer` and `clear_stop`, so a refusal changes no loop state.

Cases:
- files missing, unreadable, not made by the tool, empty: not used here, because the change reads no file; it adds a check on text in memory and the error text of a subprocess.
- a tool failing in the middle: checked by a probe: `blt note` refused a reason with a line break; then the same stop took a new answer (stop still there, nothing written).
- parallel work: not used here, because the change adds no state and runs under the issue lock that was there before.
- the repository (submodules, nested checkouts, renames, long histories): not used here, because the change does not touch git.
- the system: checked by a probe for multi-byte characters (count in characters: 477 `é` accepted, 478 refused). Other OS, git version, long paths, case: not used here, because no path or git code changed.
- a run started again or stopped in the middle: checked by a probe: after two refusals, `answer` again with a good reason was accepted (`Answer: B1 failed round 01: stop (note by navigator)`).
- Reason too long and with a line break: probe: the length refusal comes first ("has 601 characters; ... at most 477."); after a shorter reason the line-break error comes. Not a break of the contract.

Mutants (copy in a temporary directory, `cargo test --test cli loop_answer_`, then full suite for live ones):
- `>` to `>=` in the length check: caught (2 tests fail).
- no length pre-check: caught (over-maximum test fails).
- old message without the error: caught (other-error test fails).
- room fixed to `NOTE_MAX - 23`: lives through the full suite (lead-2).
- lengths in bytes: lives through the full suite (lead-2).
- `NOTE_MAX` in `src/text.rs`: no mutant; the existing unit tests at `src/text.rs:306-309` check 500 and 501.

## Not verified

- Other `blt note` errors (registry locked, `blt` not on PATH): not probed. Code read: they go through the same `{error}` path, so lead-1 applies to their text too.
