# Decision: B129, round 23

## Verdict

changes needed

## Changes

Stage 6 is not accepted yet. The next round has only these fixes; do not
start stage 7 (Q3).

### D1 (P2) Keep the 1.5.0 result when `blt show` gives no JSON

- Change: when `blt show ID --json` exits 0 but its output is not JSON
  (`--help` or `-h` as ID), go on as 1.5.0 does: empty fields, no rounds.
  Exit code, stdout and the `blt-loop:` and `Next:` lines are those of
  1.5.0; only the `jq:` lines are left out (E1). (lead-1)
- Where: `src/loop/issue.rs:342` (`load_at`), and its callers `dev`,
  `audit`, `audit ID --extra`, `status`, `design`, `arch`; goldens of
  these commands.
- Done when: golden cases for `dev --help`, `audit --help`,
  `audit --help --extra`, `design --help`, `arch --help` and
  `status --help` pass for the Rust binary and the hand-off. Their
  exit code, stdout and `blt-loop:` / `Next:` lines are those of
  `v1.5.0`. If the `jq:` lines stop a recorded case, the case is
  `written`, with its reason (E1) in the handoff. A mutant that brings
  back the silent exit 2 fails.

### D2 (P2) `status` prints the error line for a folder with no Git

- Change: `status ID` prints `blt-loop: not inside a git repository` on
  stderr when the recorded worktree is not in a Git repository, as 1.5.0
  and `audit ID` do. Remove the argument `report_git_error`. (lead-2)
- Where: `src/loop/status.rs:598-640`, `:930`;
  `src/loop/review_role.rs` (call of `code_state`);
  `tests/golden/loop/status/**`.
- Done when: a golden recorded from `v1.5.0` for `status ID` with such a
  handoff passes against the shell and the Rust hand-off, and fails with
  the code of this round.

### D3 (P2) Tests for four points of stage 6

- Change: add recorded goldens for: (a) `dev ID` after a rework and a
  later reopen (`Mode:  new work`); (b) `accepted with notes` with P1 or
  P2 and P3 findings (only P3 in `Contract notes:`); (c) `audit ID` in
  round 2 with no `decision.md` in round 1 (no previous decision);
  (d) `dev ID` on a claim of the contract auditor with a `go to dev` note
  and a verdict that is not `changes needed` (refusal). Change no product
  code for this. (lead-3)
- Where: `tests/golden/loop/dev/**`, `tests/golden/loop/audit/**`.
- Done when: the goldens are recorded from `v1.5.0` and pass, and each of
  the four mutants of lead-3 fails a golden.

For all changes: the README gates, `cargo +1.89 test --locked` and the
Windows Clippy command pass; all goldens pass against the shell and the
hand-off. No push, no CI run and no install from the branch (note of
2026-12-11 05:08:03).

## Rejected points

| Point | Reason |
| --- | --- |
| 1.5.0 leaves an empty `handoff.md.loop-tmp` when `awk` cannot read `handoff.md` (a folder, or no permission); Rust leaves no file. | Left junk of a failed system tool in a forced failure. Exit code and stdout are the same, and no command reads the file. A port of the junk helps nobody. |
| A handoff with a NUL byte or bytes that are not UTF-8: GNU `grep` says "binary file matches" and 1.5.0 loses the `Worktree:` or `Branch:` value; Rust keeps it. | A guess of one system tool that depends on its version and the locale, not a rule of blt-loop. The `status` port reads these lines in the same way since stage 2. |
| macOS and Windows runs | Not a finding: by the note of 2026-12-11 05:08:03 the lead checks no CI. |

## Decided by the person

No contract point changed. The person was not asked: the contract
(same bytes, E1-E6) decides D1-D3. The two differences in the first two
rows of "Rejected points" are not named in E1-E6; the person can ask for
them in the next round.

## Sources

- `blt show B129` (Change, Done when 2-4, Q3, QA, QB, notes of
  2026-12-11); `architecture.md` (G2-G5, E1-E6, stage 6).
- `review/round-22/decision.md`; `review/round-23/handoff.md`;
  `review/round-23/audit-lead.md`, the only report of this round.
