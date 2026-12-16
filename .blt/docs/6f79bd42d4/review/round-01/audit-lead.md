# Audit: B173, round 01 (lead)

## Verdict

changes needed (one P2, two P3)

## Code state

Matches the handoff (HEAD 4f99d41, diff b76b21199056). No other auditor reports; the lead's audit only.

## Findings

### lead-1 (P2) Save takes another session's transcript when the session ID is not found

- Kind: normal use (parallel sessions)
- Where: `src/loop/navigate/save.rs:759-798` (`find_claude`), same shape in `find_codex` (`:800`).
- Problem: when `CLAUDE_CODE_SESSION_ID` is set but no file matches, the code does not refuse. It takes the only file, or a file naming the folder, or the newest file of all projects. The saved text then holds the talk of a different session, with that session's folder, and the wrong ID (the env ID).
- Reproduce: a Claude config dir with one transcript `other.jsonl` (cwd `/elsewhere`, text `OTHER SESSION TEXT`). Run `CLAUDECODE=1 CLAUDE_CODE_SESSION_ID=nope CLAUDE_CONFIG_DIR=... blt-loop navigate save`. It prints `Saved navigator state 1`; `load 1` shows `Session ID: nope`, `Working folder: /elsewhere`, and the other session's talk.
- Expected: when the agent gives a session ID and no transcript matches it, refuse with the existing "transcript was not found" message and a `Next:` line. Guessing (newest file, folder match) is only for when the agent gives no ID. No test covers the case.

### lead-2 (P3) Save of an empty transcript succeeds with no warning

- Kind: forced failure
- Where: `src/loop/navigate/save.rs:1810-1920` (`save_state`).
- Problem: an empty or unreadable-lines transcript gives a saved state with `none` everywhere and no exchanges. The person is told to start a new session with it.
- Reproduce: empty `s9.jsonl`, run `save`: `Saved navigator state 2`.
- Expected: refuse (or warn) when no exchange was read, since the saved text has no use.

## Verified claims

- Gates: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --locked`: all pass (run by me).
- Save/load Claude, Codex, refusal for other agent, list with none, `load` bad number: tests at `tests/cli.rs:42485, 42649, 42744, 42862` pass; probe agrees (`load 2` refused with `Next:`).
- State outside repository and notes: the test compares the tree before and after; probe wrote under `XDG_STATE_HOME/blt-loop/...`.
- Background tasks: probe with three tasks, one ended by a notification: only the two running ones listed. A task whose output text had the words `done-or-failed` stayed listed (correct).
- Issue IDs, task list, slash command: probes and tests agree.
- Mutants (copy in `tmp/`, then deleted), each caught by the `loop_navigator_save*` tests: ended background never ends; issue scan returns nothing; task list ignored; slash command ignored. Load of wrong number, refusal text and tool-output absence: covered by direct assertions, no mutant made.
- First-round cases:
  - files missing/empty/not made by the tool: checked by a probe (empty transcript: lead-2; missing config dir: refused as "not found"; last line cut in the middle: ignored, save works).
  - failure in the middle: checked by a probe; the state file is made with `create_new`, and removed when the write fails; no other file changes.
  - parallel work: checked by a probe (four saves at once gave six distinct numbers, no overwrite); wrong-session case is lead-1.
  - repository (submodules, renames, long histories): not used here, because save reads no repository state except `git rev-parse` for the branch when the transcript has none.
  - system (other OS, case-blind file system, long paths): not used here, because tests are `cfg(unix)` and the code has no path logic beyond file names `N.txt`.
  - run started again or stopped: checked by a probe (repeated saves give new numbers).

## Not verified

- Codex transcripts from a real Codex version: only the small test file was used. A real file would confirm the readers.
- Speed on a very large transcript (`file_mentions` reads whole files while it guesses): not measured.
