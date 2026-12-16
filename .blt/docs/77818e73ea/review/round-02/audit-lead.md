# Audit: B172, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B172`: `Code: matches the handoff (HEAD ff328a999ebca7c431507fa80d17c232eea8d1e9 diff d884e30c6938 untracked 607a07c801fe)`. Audited the worktree `/config/workspace/Billet-b172` as a diff against `ff328a9` (merge base with `main`), with the new file `src/loop/cruise.rs`. Probes and mutants ran in a copy under the project's `tmp/` (removed at the end).

## Findings

### lead-1 (P2) A closed issue with `close ID --finish` still to do counts as done

- Kind: normal use
- Where: `src/loop/cruise.rs:163` (`role_done`, `Role::Closer`), `src/loop/cruise.rs:967` (`NextStep::Closed => break`), `src/loop/status.rs:692-694`
- Problem: cruise takes the closer's work as done when the issue status is `closed`. The closer's work ends with `blt-loop close ID --finish` (`loop/roles/closer.md:15`), which commits the issue files. When the closer stops after the close and before `--finish` (a usage limit, a failed step), cruise prints `closed` and starts the next ID. The next agent in the list is not used. When the same command runs again, the D1 change skips every closed ID with no output, so the step that `status` gives (`Next: blt-loop close B1 --finish`) is never shown. The navigator sees `closed` for every ID while the files of B1 are not committed. This breaks "its work is not done", "One close at a time" and "goes on from the state that `status` gives". The test `tests/cli.rs:12567` asserts that this step is not printed.
- Reproduce: probe test in the copy with the test closer shim (it runs `blt close` only): `navigate cruise B1` prints `Step: closer B1, agent claude, round 01, closed`. `blt-loop status B1` gives `Uncommitted: .blt/closed/... .blt/docs/...` and `Next: blt-loop close B1 --finish (commits the files of B1)`. Then `navigate cruise B1 B2` prints only the B2 steps (dev, lead, closer `closed`), with no line for B1. After that, `status B1` still gives the same `Uncommitted:` and `Next: ... --finish`.
- Expected: the closer's work is done only when `status` no longer gives `close ID --finish` for the ID. A closer that ends before that is `not done` (or `usage limit`, with the next agent), and cruise does not take the next ID. A run again on a closed ID whose `status` gives `close ID --finish` does not go past it with no output. It runs the closer, or stops with that `Next:`. A closed ID with nothing left to do is still skipped (D1). Tests cover both cases.

### lead-2 (P3) The agent's own prose that starts with limit words starts the next agent

- Kind: normal use
- Where: `src/loop/cruise.rs:652-653` (`starts_with_limit_statement` on any plain line), `src/loop/cruise.rs:679-700` (`usage_limit_bytes`)
- Problem: a plain last line of the log that starts with a limit phrase is taken as a usage limit message. For an agent in text mode, that line is often its own final message. A dev that ends with no handoff and the line `Rate limited requests now get a clear message; I could not finish the handoff.` is taken as limited, and cruise starts the next agent in place of the `not done` stop with `Log:`. Decision D2 asks for the next agent only on a usage limit message from the agent.
- Reproduce: probe unit test in the copy: `usage_limit_bytes(b"Rate limited requests now get a clear message; I could not finish the handoff.\n", false)` returns `true`. Control: `Claude AI usage limit reached|1765900000` gives `true`, as it should.
- Expected: a line of the agent's prose that starts with limit words, then goes on as normal text, is not a usage limit message. The known short limit lines (unit test `src/loop/cruise.rs:1102`) still match. A test covers it.

### lead-3 (P3) No test: a non-error JSON event with a top-level limit message

- Kind: normal use
- Where: `src/loop/cruise.rs:495` (`classify_json_event`, `Some(_) => false`); tests `src/loop/cruise.rs:1140`, `tests/cli.rs:12592`
- Problem: mutant Md (`Some(_) => true`, so every typed JSON event is an error event) is not caught. The JSON cases in the tests put the text only in nested fields (`item.aggregated_output`, `item.text`) or in a `result` event, and the classifier does not read those fields. One agent text event with a top-level `message` string makes the mutant start the next agent.
- Reproduce: in the copy, change `Some(_) => false` to `Some(_) => true` in `classify_json_event`. `cargo test --bin blt-loop -- usage_limit_` and `cargo test --test cli -- loop_cruise_stops_not_done_when_limit_words_are_only_quoted` pass. A probe assert `!usage_limit_bytes(br#"{"type":"agent_message","message":"usage limit reached"}"#, false)` fails with the mutant.
- Expected: a test with a non-error JSON event that has limit words in a top-level `message` (or `result`, `error`) string: no usage limit. The mutant makes it fail.

## Verified claims

Gates (run by me in the worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14 + 0 + 51 + 586 + 23 + 0 passed, 1 ignored).

Previous decision:

- D1 (P1) Run again goes past a closed issue: done for an issue with nothing left to do. `src/loop/status.rs:692-694` gives `NextStep::Closed`; `src/loop/cruise.rs:967` takes the next ID. Test `tests/cli.rs:12533` passed; it asserts the first run (`closer first ... closed`, `Verdict: changes needed, 2 changes (P1: 1, P2: 1)`, `Next: read ..., then run blt-loop navigate cruise first second again`) and the second run starting `Step: dev second, agent claude, round 02, handoff written`, then `closed`. Mutants Ma (no `closed` check in `next_step_kind`) and Mb (`Closed` stops the run): both killed by that test. A closed issue with `--finish` still to do: lead-1.
- D2 (P2) Only a usage limit message from the agent starts the next agent: done for quoted prose, nested JSON tool output, indented lines, compiler errors and non-limit errors. Read `src/loop/cruise.rs:494-728`. Unit tests `src/loop/cruise.rs:1102`, `src/loop/cruise.rs:1140` and CLI test `tests/cli.rs:12592` passed. `tests/cli.rs:12371` and `tests/cli.rs:12402` (the tests at 12355/12386 in the decision, moved) passed. Mutant Mc (`Normal => continue` in `usage_limit_bytes`): killed by the unit tests, not by `tests/cli.rs:12592` (one line in the log, so the same result there). Mutant Me (indented lines not set aside): survives with the same behavior, because an indented line matches no prefix and is `Normal` anyway; no finding. Mutant Md: lead-3. Own prose: lead-2.
- D3 (P2) Test with a limit message and the work done: `tests/cli.rs:12654` passed. It asserts `handoff written`, no `usage limit`, no `agent codex`, `closed`, and no `codex` call. Mutant M10 (limit check before `role_done` in `run_role`): killed by it (exit 101), run by me.
- D4 (P2) Test where the closer ends with the issue not closed: `tests/cli.rs:12692` passed. It asserts `Step: closer first ..., not done`, `Log:`, `Next:`, no step for `second`, statuses `review` and `open`. Mutant M11 (`Role::Closer` always done): killed by it (exit 101), run by me.
- D5 (P3) Full command in the README example: `loop/README.md` has `blt-loop navigate cruise B1 B2 --profile one` in a fenced `sh` block. The handoff's reason for the block (`loop_shows_people_only_the_usage_forms` refuses concrete inline commands) was not checked by a mutant; the full suite passes with it.

Contract points from round 01, checked again: the full suite passed, with every `loop_cruise_` test and the `work` tests (`blt-loop work` as before). `loop/README.md` (`## Navigator`) and `loop/roles/navigator.md` diff read again: Basic English, neutral names. The navigator note (`Documents: PATH (none)`): the shim takes the path without ` (none)` and every cruise test starts on an issue with no documents; cruise reads `run.issue.docs` after `reload`.

Contract notes: the handoff gives `None`; the issue has no contract note IDs.

Mutants: Ma, Mb, Mc, M10, M11 killed; Md not caught (lead-3); Me survives with the same behavior (no finding). No mutant for D5 (text).

## Not verified

- Real agent logs on a real usage limit (claude, codex, agy in the modes the loop starts them): whether the limit message is in the last 4 non-empty lines, with no normal line after it. A log from a real limited session would confirm it.
- A real closer that stops between `blt close` and `--finish`: lead-1 uses the test shim, which never runs `--finish`. A closer session stopped at that point would confirm the same result.
