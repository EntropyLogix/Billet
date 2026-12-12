# Decision: B129, round 33

## Verdict

changes needed

## Changes

Stage 9 (sync) is not accepted yet. This is a fix round of stage 9 (Q3):
do not start stage 10. The Windows fault of the stage 8 commit is a change
of this decision (navigator note of 2026-12-12 05:18:36).

### D1 (P1) Goldens pass on Windows (lead-3)

- Change: fix the two Windows causes of CI run 48934295163 at their root,
  for every ported command, sync included: (1) no path that blt-loop gives
  to Git (argument, `-C`, `GIT_INDEX_FILE`, `GIT_*` paths) or prints is in
  verbatim form (`\\?\C:\...`); (2) a long and a short (8.3) name of one
  folder are the same folder in the registry and main-checkout checks.
  `expected.json` files stay as recorded from `v1.5.0`.
- Where: `src/loop/archive.rs` (`fs::canonicalize` at 1414 and the paths
  it gives to Git), `src/loop/close*.rs` (the `GIT_INDEX_FILE` at
  `close.rs:1058` and the registry check of the main closer),
  `src/loop/sync.rs:1610-1648`, `src/loop/issue.rs` and the other
  `fs::canonicalize` uses whose result goes to Git or to output.
- Done when: the handoff names each cause with its code line and the fix;
  a `#[cfg(windows)]` unit test shows that the path helper gives no
  verbatim prefix and treats the 8.3 and long names of one folder as one;
  Windows Clippy passes; all local gates pass. The next CI run of the
  navigator, after the stage 9 commit, is the proof: the 13 cases of
  lead-3 and the `sync/*` cases pass on Windows. A red OS there is a
  change of the next lead decision.

### D2 (P2) No number commit after a failed `git add` (lead-1)

- Change: in `renumber`, run `git commit -- PATHS` only when `git add --
  PATHS` succeeded, as `v1.5.0` does (`add && commit || fork_stop`).
  Output, refusal and exit code do not change.
- Where: `src/loop/sync.rs:966-992`; a test in `tests/cli.rs` (G7).
- Done when: a test with a `git` that fails only `add -- PATHS` runs
  shell and hand-off and checks for both: stdout, the refusal `the commit
  of the new numbers failed.` with its `Next:`, exit 2, HEAD is the
  rebased main (no `Renumber local issues after sync` commit), and `git
  status` shows the changed issue file. The mutant "always run the
  commit" fails this test; the handoff lists it.

### D3 (P3) Number text as in the file (lead-2)

- Change: use the `number:` text of the file as 1.5.0 does: compare it as
  text with the new number, keep the `used` list as text, and print it as
  is in the `B<old> (KEY) -> B<new>` and `Dropped:` lines. The upstream
  maximum stays a numeric compare, as `[ -gt ]` in 1.5.0.
- Where: `src/loop/sync.rs` (`number_of` and its users at 806-808, 866,
  889, 1418-1433).
- Done when: a golden recorded from `v1.5.0` (or a CLI test that runs
  shell and hand-off) with a local issue file `number: 02` gives the 1.5.0
  result (`blt update KEY --number 2 failed.` refusal, exit 2) for both.

### D4 (P2) Test that the replay map keeps earlier lines (lead-5)

- Change: no product change. Add a test of two syncs that each replay the
  same local commit (upstream moves twice).
- Where: `tests/golden/loop/sync/**` (recorded from `v1.5.0`) or
  `tests/cli.rs` for shell and hand-off.
- Done when: the test checks the full `blt-loop-fork-replay` after the
  second run (the line of the first run, then the line of the second, as
  1.5.0 writes them) and that shell `contribute` finds the pick through
  both lines. Mutant M7 of `audit-lead.md` (drop the earlier lines in
  `save_map`) fails it; the handoff lists it.

### D5 (P3) Test a conflict on an issue file not open upstream (lead-4)

- Change: no product change. Add a case where the fork changes a closed
  issue file and upstream removes that file.
- Where: `tests/golden/loop/sync/**` (recorded from `v1.5.0`) or
  `tests/cli.rs` for shell and hand-off.
- Done when: the case checks the refusal `the rebase of main on
  upstream/main stopped at a conflict in: .blt/closed/KEY.md. Main is
  unchanged.` with its `Next:`, exit 2, and main unchanged. Mutant M5 of
  `audit-lead.md` (every issue key goes to the issue merge) fails it; the
  handoff lists it.

All changes: the local gates of the README, `cargo +1.89 test --locked`
and Windows Clippy pass; all goldens pass against the shell and the
hand-off. No push, no CI run and no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| 1.5.0 prints `cat: ...: Permission denied` before the map refusal; the port does not | Error text of a failed system tool (E1). Exit code, stdout and refusal are the same (probe). |
| The handoff's refusals with no own case (missing `blt`/`git`, filtered-index failure, failure to read the replayed HEAD, symlinks in the upstream archive) | Reasons are in the handoff and match the code read in this audit; the missing-tool refusals use the common `need` check of earlier stages. |
| macOS and Windows runs of the sync goldens in this round | No push and no CI in a dev round (note of 2026-12-11 05:08:03); D1 names the proof run. |

## Decided by the person

None in this round. No contract point changed, and no point of contract or
scope is open.

## Sources

- `blt show B129` (Change, Done when 2, 4, 10, Q3, QA, QB; notes of
  2026-12-11 05:08:03, 2026-12-12 05:08:36 and 05:18:36);
  `architecture.md` (G2-G7, E1-E7, stage 9).
- `review/round-32/decision.md`; `review/round-33/handoff.md`;
  `review/round-33/audit-lead.md`, the only report of this round.
- CI run 48934295163 (`gh run view --log-failed`).
