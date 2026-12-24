# Contract audit: B295

## Verdict

changes needed

## Findings

### CA1 (P2) Reduced-form runs at the edges are not defined

- Where: `.blt/docs/4039a74758/architecture.md`, Decision 7, and contract point 11.
- Problem: Point 11 requires one summary line in place of every run of reports, work lines and notes. Decision 7 only creates a summary line for a run "between kept parts". A run before the first kept part or after the last kept part therefore has no defined output and may disappear from the load file.
- Reproduce: Make a day file with a `note` before the first `person` part and a `work` line after the last `person` part. Build the reduced form. The stated "between" rule does not say where either run goes, so the required count, time range and day-file path cannot be checked.
- Expected: State that runs at the start and end are summarized too, or define another explicit representation for them. The rule must also cover a day whose kept parts are absent.

### CA2 (P2) The hook size rule does not guarantee the required output limit

- Where: `.blt/docs/4039a74758/architecture.md`, Decision 14, and contract point 15.
- Problem: The contract requires the hook output to stay under 10,000 characters. Decision 14 limits `additionalContext` to 9,000 Unicode characters and says the JSON line stays under 10,000 only for "normal text". JSON serialization adds escapes for quotes, backslashes and control characters, so a 9,000-character context can produce a line over 10,000 characters.
- Reproduce: Use a transcript exchange containing enough `"` or `\\` characters to fill the 9,000-character context. Serialize the required `hookSpecificOutput` JSON and count the output line. Escaping makes it exceed 10,000 characters while satisfying the Decision 14 limit.
- Expected: Define the limit on the serialized output and trim to it without splitting a character, or set a context limit that accounts for JSON escaping. Add the escaping case to the hook size test.

### CA3 (P2) Load-file write failure has conflicting output requirements

- Where: `.blt/docs/4039a74758/architecture.md`, Decision 11 and Decision 13.
- Problem: Decision 11 says every `load` prints `Loaded now`, `Loaded before`, `Not loaded` and `Total`, with one of four final lines. Decision 13 says that a load-file write failure refuses with the error and a `Next:` line. It does not say whether the four list lines are printed, whether the refusal replaces the final line, or which stream receives each line.
- Reproduce: Make the session `load/AGENT-SID.md` path unwritable and run `navigate load` with a day that is not already loaded. Both the always-print rule and the refusal rule apply, but they require different final output.
- Expected: Specify the exact output and stream for a load-file write failure, including whether the day lists and `Total` are emitted and the exact `Next:` line.

## Sources

- `blt show B295` (current contract).
- `.blt/docs/4039a74758/architecture.md`, Decisions 7, 11, 13 and 14.
- `.blt/docs/4039a74758/contract-audit-prev.md` and the architect's answers recorded in the current architecture.
- Existing transcript reader in `src/loop/navigate/talk.rs` and navigator dispatch in `src/loop/navigate.rs`.
- Repository guidelines in `AGENTS.md`.

## Not verified

- B295 has no implementation to run. I did not run B295 tests or gates.
- I did not inspect live Claude Code, Codex or Antigravity transcripts beyond the existing reader formats.
