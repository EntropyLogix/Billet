# Audit: B249, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`,
diff `2fb366bcddde`, untracked `e69de29bb2d1`. No contract notes.

## Findings

### lead-1 (P1) The real AGY quota error still ends as failed

- Kind: normal use
- Where: `src/loop/usage.rs:562-588,869-888`; `tests/cli.rs:13827-13832,14913-14949`.
- Problem: AGY ends its stream with `{"event":"result","result":{"status":"ERROR","error":"..."}}`. The scanner treats it as normal output and stops before the earlier quota lines. It does not read the error in the final result.
- Reproduce: Scan the B247 logs `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/{06,07}/log`. Both return `None`. Session 06 without the last line gives `Some(reset_at=1797784092)` at `1797775500`. In a temp copy, give the AGY cruise test the real stream shape and exit `3`. It retries once and stops with `failed`; Codex does not start.
- Expected: Detect the quota from the real stream or from its final result alone, store the reset, and start the next entry. AGY issue [#1018](https://github.com/google-antigravity/antigravity-cli/issues/1018) also shows this final result with exit `0`.

### lead-2 (P1) Other reset times in the catalog are lost

- Kind: normal use
- Where: `src/loop/usage.rs:165-213`; `src/loop/engine/driver.rs:944-948,2004-2029`.
- Problem: The scanner does not read these clock times. The engine writes `1`, so the entry stays used for the round instead of opening at the given time.
- Reproduce: At `1797753600`, the local Claude line with `resets 10:10am (Europe/Warsaw)` gives `Some` with no reset, not `1797757800`. The Codex `or try again at 9:10 AM` form and a JSON error with the OpenCode text `You've used today's free messages. They reset at 21:00.` also give `Some` with no reset. See the [Codex time formats](https://github.com/openai/codex/blob/896e6a6ae9598853d033d4287d74fb355c984bfb/codex-rs/protocol/src/error.rs#L1036-L1063) and [OpenCode report](https://github.com/anomalyco/opencode/issues/59387#issuecomment-6427327491).
- Expected: Keep the given reset. Test the named Claude zone, the Codex local clock with and without a date, and the reported OpenCode clock with and without a date. Fix the clock and zone in the tests.

### lead-3 (P1) An ordinary error that names a spend limit can trigger fallback

- Kind: normal use
- Where: `src/loop/usage.rs:417-433,625-640`; `src/loop/engine/driver.rs:923-949`.
- Problem: An error need only contain `spend limit` or `spend cap`. The scanner does not check that the limit was reached.
- Reproduce: Scan `Error: could not read the spend limit: permission denied.`. It returns `Some` with no reset. The engine handles that as a limit before it checks the exit code.
- Expected: This error follows the ordinary failure path. A message that says an API key, project, or workspace reached its spend limit still starts the next agent.

### lead-4 (P2) The list does not tie each real message to its source

- Kind: normal use
- Where: `handoff.md`, Evidence, Message catalog and sources; `src/loop/usage.rs:1088-1108`.
- Problem: The handoff groups sources by agent and gives short labels. The code has sample strings. Neither gives one list that ties each real form to its source and log shape.
- Reproduce: Compare the catalog row and test strings with the cited reports. The OpenCode test ends at `free messages.`; [the report](https://github.com/anomalyco/opencode/issues/59387) includes reset text, also with [a date](https://github.com/anomalyco/opencode/issues/59387#issuecomment-6430961246). The cited AGY issue and local logs include the final JSON record; the handoff does not list that form.
- Expected: List the real forms for all six agents in the issue documents. Give a source for each, the log shape Billet reads, and any reset field or text.

### lead-5 (P2) Most catalog tests do not show the next agent start

- Kind: normal use
- Where: `src/loop/usage.rs:1088-1108`; `tests/cli.rs:13821-13833,14913-14949`.
- Problem: The catalog test only checks a Boolean in the test scanner. The CLI tests use generic messages for Claude and Codex and do not drive the OpenCode Go form through the engine.
- Reproduce: In a temp copy, make the real file scanner return `None` when the limit line starts with `OpenCode Go `. All seven limit unit tests and all five `loop_cruise_uses_the_next_agent_after*` tests still pass.
- Expected: For each catalog form, a test feeds its real log shape through the engine, checks that the next role entry starts, and checks the stored reset if the message gives one.

## Verified claims

- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet` passed.
- The catalog, compact reset and Devin reset unit tests passed. The submitted AGY CLI test checks the next agent and mark `1797784092`; its fake AGY prints one line and exits `0`. `loop_modes_same_steps_and_stops` checks `failed` for an ordinary error. Against the base product code, the new catalog failed on the API key spend limit, and the new AGY CLI test wrote `1` instead of `1797784092`.
- Mutants: missing OpenCode Go detection in the file scanner survived (lead-5); dropping the seconds part of a mixed duration was caught (`1797784080` instead of `1797784092`); treating `invalid API key` as a limit was caught. No mutant for the source list or gates: these are document and check points. Probes checked the real AGY path and missing clock forms.
- Files: checked by a probe. A missing file, an empty file, a file with normal output, and a path that opens as a directory but fails to read as a log all return no limit.
- A tool failing in the middle of a change: not used here, because the changed code only reads the log. It does not change how the engine writes state.
- Parallel work: not used here, because the scanner reads one finished session log, not `main` or another loop's files.
- The repository: not used here, because the scanner does not use Git, history, submodules, nested checkouts, or renamed paths.
- The system: not used here for OS, Git version, path length, or file name case, because the changed code reads the same text on that path. The clock probe covers the named zone in lead-2.
- A run started again or stopped in the middle: checked by a probe. `loop_cruise_waits_for_a_devin_usage_limit_reset` stops the driver, resumes at the stored reset, and checks that Devin starts again.

## Not verified

No live paid agent calls. OpenCode clock wording is from public reports;
the JSON check used the current CLI's envelope shape, not a local capture.
