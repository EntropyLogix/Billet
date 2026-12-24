# Contract audit: B295

## Verdict

changes needed

## Findings

### CA1 (P1) Block joining rules contradict the byte-for-byte requirement

- Owner: architect
- Where: `.blt/docs/4039a74758/architecture.md`, Decision 18, Claude and Codex source text rules.
- Problem: The decision says that each text block is its own part and that blocks are not joined. The Claude rule then says that queued `prompt` blocks are joined with `\\n`, and the Codex rule says that blocks are "joined now". These rules produce different day files for the same transcript and leave the required exact-byte test without one expected result.
- Reproduce: Use a Claude queued command or a Codex `response_item` message with two text blocks. One implementation writes two headings and two parts, while another writes one part containing a newline. Both follow part of Decision 18.
- Expected: State one rule for each agent and record whether queued prompt and Codex blocks are separate parts or one joined part. Make the word test assert that rule and remove the contradictory parentheticals.

### CA2 (P1) `load --list` cannot both read nothing and refresh and size day files

- Owner: architect
- Where: What must change point 4 and point 6, and architecture Decisions 8 and 12.
- Problem: `navigate load --list` is required to read nothing. The same contract says that `load` first writes day files from all transcripts, and that a listed size is the rounded size of the reduced day part in a load file. Refreshing needs transcript reads, and computing that size needs day-file contents and reduction. The contract does not say which work `--list` skips or where its size comes from when no load file is written.
- Reproduce: Register a session, change its transcript after its day file was written, and run `navigate load --list`. Refreshing changes the day file and its reduced size. A no-read implementation leaves the old file and cannot derive the specified reduced size from the command output alone.
- Expected: Define whether `--list` refreshes transcripts and reads day contents. If it must read nothing, define a cached or raw-file size and say that it does not refresh. If it refreshes, change the "reads nothing" requirement to say what is not read or printed.

### CA3 (P2) The required output sections conflict with special-case outputs

- Owner: architect
- Where: What must change points 3, 4 and 13, and architecture Decisions 11 and 12.
- Problem: Point 13 says the output always names loaded days, not-loaded days with sizes, and a total. Other rules require a single no-talk line for `--today` or `--day`, no load file when all selected days were already loaded, and a separate `--list` listing without a load file. It is unclear whether those outputs must also contain the three sections and a total, and whether not-loaded days means all project days or only the selected set.
- Reproduce: Run `navigate load --day YYYY-MM-DD` for a day with no talk, run `navigate load --list`, and run a second `navigate load` after all chosen days were loaded. The required special output and the required always-present sections cannot both be literal.
- Expected: Specify the exact output for each special case and the scope of `Loaded now`, `Loaded before`, `Not loaded`, and `Total`. Keep the `load the rest` rule consistent with that scope.

## Sources

- `blt show B295` (contract hash `fc1947958674be83`).
- `.blt/docs/4039a74758/architecture.md`, Decisions 8, 11, 12 and 18.
- Existing transcript reader in `src/loop/navigate/talk.rs`, especially `person_blocks` and the Claude and Codex message readers.
- Repository guidelines in `AGENTS.md`.

## Not verified

- B295 has no implementation to run. I did not run B295 tests or gates.
- I did not inspect live Claude Code, Codex or Antigravity transcripts beyond the existing reader formats.
