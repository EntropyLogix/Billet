# Decision: B295, round 04 (lead)

## Verdict

accepted

## Changes

### gate-1 (P2) Queued notices follow turn rules

- **Place**: `src/loop/navigate/talk.rs` and the parser and CLI tests.
- **Exact change**: queued task and channel notices are classified as notices. A notice starts a background turn only when no turn is running. A running person turn remains active until `turn_duration` or a normal person message ends it.
- **Proof**: the queued-notice unit and CLI tests pass, the focused mutant fails, and the real-talk trial kept all 42 answers after queued notices.
- **Contract points**: 8 and 10, plus navigator point N1.

### gate-2 (P2) Refresh old no-header day files without duplicate words

- **Place**: `src/loop/navigate/talk.rs` and the refresh and CLI tests.
- **Exact change**: an old day file without an `Agent:` header is rewritten from the transcript with the new header and line-count heading. Its old split prefix is not copied as a second part when the words are already in the fresh part.
- **Proof**: the unit and CLI exact-text tests pass, including the second-refresh byte comparison and the stale-word test.
- **Contract points**: 6, 7, 8 and 10, plus navigator point N3.

### gate-3 (P2) Leave old numbered state files untouched

- **Place**: `tests/cli.rs` and the navigator load paths.
- **Exact change**: old numbered `.txt` state files remain on disk and no load command reads them.
- **Proof**: the CLI test confirms no marker appears in command output or the load file and both files remain byte for byte. The deletion mutant fails.
- **Contract points**: 5.

### CA1, CA2 and CA3

- **Place**: reduced-form, hook and load-file error paths with their tests.
- **Exact change**: edge runs are summarized, the hook limit counts the escaped JSON line, and load-file write failure refuses on stderr without changing loaded state.
- **Proof**: all three contract-note tests pass and the gate report records the focused mutants as caught.
- **Contract points**: 11, 12, 13 and 15.

## Rejected points

None. The extra auditor report was an empty template because its auditor stopped at a usage limit. The manual live Claude Code check and cross-platform runs remain unverified follow-up checks, not rejected contract points.

## Person decision

The person said not to wait for report 2. No contract text changed in this round.

## Sources

- `.blt/docs/4039a74758/review/round-04/handoff.md`
- `.blt/docs/4039a74758/review/round-04/audit-gate.md`
- `.blt/docs/4039a74758/review/round-04/audit-2.md` (stopped at a usage limit, no findings)
- `.blt/docs/4039a74758/review/round-03/decision.md`
- `.blt/docs/4039a74758/architecture.md`
- `.blt/docs/4039a74758/contract-audit.md`
- `blt show B295`
