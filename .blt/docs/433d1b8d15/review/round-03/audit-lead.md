# Audit: B286, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B286` reports `Code: WARNING: CHANGED since the handoff.` The handoff and current fingerprints are the same (`HEAD 21d59873a4d25748a48bea850df2528960290f3a`, diff `0e16ec17d0de`, untracked `bf90d78929c1`). I audited the worktree at `/config/workspace/Billet-b286` as it is. The warning is not a reason to skip the audit.

## Reports used

I used `.blt/docs/433d1b8d15/review/round-03/audit-2.md`. `blt-loop status B286` showed that report finished and no other report in progress. Every finding in that report is accepted below.

## Findings

### lead-1 (P1) Person text is cut by literal XML tags

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:299-332`, `person_text` and `slash`
- Problem: An unclosed `<system-reminder>` in a person's message removes the rest of that message. A closed injected block trims the person's surrounding whitespace. A message or paste that mentions `<command-name>...</command-name>` anywhere is converted to only the slash command and loses the surrounding words.
- Reproduce: Use a Claude transcript with person messages `Make sure <system-reminder> blocks go away and KEEP THIS IMPORTANT END` and `Why does Claude wrap <command-name>/help</command-name> in XML? KEEP MY QUESTION`. `navigate save` writes only `Make sure` and `/help` for those entries.
- Expected: Keep each person's text byte for byte. Remove only a complete injected system-reminder block. Format slash arguments only for the command wrapper record, not for tags inside prose or pasted text.

### lead-2 (P1) Codex multi-block messages lose person text or keep skill text

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:287-297, 498-505`, `joined_text` and `codex`
- Problem: All Codex content blocks are joined before filtering non-person content. A non-person block first causes the whole message, including later person words, to be dropped. A person block first causes a later `<skill>` block to be kept in the talk.
- Reproduce: Use a Codex user message with person text followed by a `<skill>` block, and another with `<environment_context>` followed by person text. `navigate save` keeps the loaded skill body and drops the second person's words.
- Expected: Apply person and non-person filtering to each content block, then keep the person's blocks byte for byte and drop injected environment and skill blocks.

### lead-3 (P1) Register read errors overwrite previous sessions

- Kind: forced failure
- Where: `src/loop/navigate/talk.rs:168-201`, `registered` and `register`
- Problem: Every error from reading `sessions` becomes an empty register. The next registration replaces the file with only the current session. Non-UTF-8 path bytes also make the read fail and are lost on the next command.
- Reproduce: Register two sessions, then make `sessions` unreadable or put a non-UTF-8 path byte in it. Run `navigate`, `navigate load` or `navigate save` for a new session. The command succeeds and `sessions` contains only the new session.
- Expected: Treat only a missing register as empty. Return other read errors without replacing the existing register, and preserve all existing entries.

### lead-4 (P2) `--talk` parsing accepts invalid forms or ignores the option

- Kind: normal use
- Where: `src/loop/navigate.rs:3080-3106, 3344-3349`
- Problem: Values such as `2`, `1D`, `last` and `foo` are not consumed as `--talk` values, so they produce unrelated errors or are treated as a saved-state argument. `load --list --talk` exits successfully and ignores `--talk`. A second `--talk` is treated as a subcommand.
- Reproduce: Run `navigate load --talk 2`, `navigate --talk last`, `navigate load --list --talk all` and `navigate --talk 1d --talk 2d` in an isolated project. The first command loads state `2` with the default talk window, the second and fourth print unrelated usage errors, and the third silently lists states.
- Expected: Consume the token after every `--talk`, reject an invalid value with `unknown --talk value ...`, reject duplicate options, and reject `--talk` with `load --list`.

### lead-5 (P2) The `started`-first register rule has a surviving mutant

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:183`; tests around `src/loop/navigate/talk.rs:1601-1641` and `tests/cli.rs:59392-59445`
- Problem: The required rule that an unlisted `started` session is inserted before existing `sessions` entries has no test when the register is non-empty. Replacing `out.insert(0, session)` with `out.push(session)` leaves the named test suites passing.
- Reproduce: In a temporary copy, make that one-line mutation and run `cargo test --locked --bin blt-loop` and `cargo test --locked --test cli loop_navigator_talk`. Both pass.
- Expected: Add a test with a non-empty `sessions` file and a different `started` ID that asserts the `started` session is at index zero.

### lead-6 (P3) README does not say that a running talk returns

- Kind: normal use
- Where: `loop/README.md:1106-1110`
- Problem: The removal instructions name `talks/`, `sessions` and `started`, but do not say that the running session's talk is written again by the next `save` or `--talk` while its transcript remains.
- Reproduce: Remove those three paths during a running session and run `navigate save`. The talk file is recreated from the live transcript.
- Expected: Add one Basic English sentence that the running session's talk comes back with the next `save` or `--talk` while its transcript exists.

## Advice to the person

- Fix lead-1, lead-2 and lead-3 before another review because they can lose person text or registered sessions.
- Fix lead-4 and add the started-order test in lead-5 before another review.
- Add the README sentence in lead-6.
- Keep the contract text unchanged. The existing CA1, CA2, CA3 and CA4 notes are present in the handoff and remain addressed.

No answers were available in this supervised session.

## Previous decision

D1, D2 and D3 from round 02 are done. The frame test passes with `This is the past talk with the person.`. The role-session CLI test passes and the code guards `started`, registration and talk refresh for `BLT_LOOP_SUPERVISED=1`. The README names `talks/`, `sessions` and `started`.

## Verified claims

- Handoff files and the code diff were read. The named frame test and role-session CLI test passed.
- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked -q` passed.
- Files missing, unreadable, not made by the tool and empty were checked by a probe in `audit-2.md`.
- A tool or command failing in the middle of a change and all-or-nothing writes were checked by a probe in `audit-2.md`.
- Parallel work across sessions and loops was checked by a probe in `audit-2.md`.
- Submodules, nested checkouts, renames and long histories were checked by a probe in `audit-2.md`.
- Another OS, another git version, long paths and a file system that ignores letter case were checked by a probe in `audit-2.md`.
- A run started again or stopped in the middle was checked by a probe in `audit-2.md`.
- Contract points 1, 2, 3, 4, 5 and 6 have mutants in `audit-2.md`; all listed mutants were killed except the started-order mutant in lead-5. Contract point 7 has no mutant because `blt start` and `src/commands.rs` are unchanged. Contract point 8 has no mutant because it is documentation. `load_talk` validation has no mutant because it is configuration and its test passed.
- The full-round probe and mutant evidence in `audit-2.md` covers the Claude, Codex and Antigravity record forms, dialog answers, queued messages, compaction, copied IDs, ordering, time zones, missing transcripts and the output frame. The six reproduced findings above remain open.

## Not verified

- Native macOS and Windows runtime tests for local time and case-insensitive file systems were not run.
- The post-merge interactive trial on the project's real talk was not run.
