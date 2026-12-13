# Decision: B129, round 44

## Verdict

changes needed

## Changes

Stage 13 (`work`, `session`) is not accepted yet. The port itself holds:
gates pass on Linux (fmt, Clippy, Windows Clippy, `cargo test --locked`
577, `cargo +1.89 test --locked` 577), and seven mutants of the stage
behavior are caught (`audit-lead.md`, "Verified claims"). The changes are
the red goldens on macOS and Windows, missing required cases, and one
byte difference. This is a fix round of stage 13 (Q3): no stage 13a
work, no commit, push, CI run or install from the branch.

### D1 (P1) macOS: the three shell `-e1` cases must not hold GNU text

- Change: make `session/one-e1`, `session/start-status-e1` and
  `work/refusals-e1` pass on macOS. Their recorded stderr is `dash` and
  GNU `mkdir` text; on macOS the 1.5.0 script prints BSD and `bash` text.
  Mark these shell cases as Linux only with the recipe means that other
  cases use (`linux_only` or `skip_shell_macos`, G5), and keep their
  `-e1-rust` cases running on every system. Do not change the recorded
  bytes.
- Where: `tests/golden/loop/session/one-e1/recipe.json`,
  `tests/golden/loop/session/start-status-e1/recipe.json`,
  `tests/golden/loop/work/refusals-e1/recipe.json` (or a rename with the
  `linux-` prefix).
- Done when: the goldens are green on `billet-mac` in the navigator's
  runs after the handoff; all goldens still pass on Linux. (lead-1, 2-2)

### D2 (P1) Windows: recipes set `APPDATA` and the old-name call has an entry

- Change: (a) every stage 13 recipe that uses the case loop file sets
  `"APPDATA": "${CASE}/xdg/config"`, as `config/*` and `navigate/*` do
  (E5), at least `session/one`, `session/one-e1-rust`, `work/profile`,
  `work/refusals`, `work/run`; check every other `session/` and `work/`
  recipe too. (b) `session/start-status` call 32 (`session start B1
  designer`) gets the same program name on every system: give the case an
  `entry` (as `renamed/actions`), or move that call to a case with one.
  If an expected file changes, record it again from `v1.5.0`. No change of
  product code: A4 prints the real path of the program, and the recipe
  decides that path.
- Where: `tests/golden/loop/session/*/recipe.json`,
  `tests/golden/loop/work/*/recipe.json`.
- Done when: the goldens are green on `billet-win` in the navigator's
  run after the handoff; all goldens still pass on Linux. (lead-2, 2-3)

### D3 (P2) Add the missing failure and refusal cases

- Change: record from `v1.5.0` (written only where recording is not
  possible, with the reason in the handoff):
  - an empty run file, and a run file not made by the tool (for example
    `garbage\nstate=running\n` with a roles file), each with `work`,
    `status` and one `session` form;
  - a `git` failure after a successful `session start` (a failing `git`
    stub call after the start), as 1.5.0;
  - `session start ID dev` on an issue in review or closed; `session
    start ID audit` on an issue claimed by the developer; `session start
    ID audit` on a closed issue.
  Each refusal of `work` and of each `session` form either has a case or
  is named in the handoff with its reason (round 43 D1).
- Where: `tests/golden/loop/session/**`, `tests/golden/loop/work/**`.
- Done when: the new cases pass against the shell and the hand-off; the
  handoff lists them. (lead-3, 2-1)

### D4 (P3) A run file with no `base` line keeps the 1.5.0 `Run:` bytes

- Change: when the run file has no `base` value, `work` (and every
  other output that shows review rounds of the run) prints the 1.5.0
  bytes: `review rounds:  of ` (empty count) where today Rust prints `0`.
  E1 may leave out the shell's error line. Exit codes as in 1.5.0.
- Where: `src/loop/session_state.rs` (`run_rounds`) and its callers.
- Done when: the "run file not made by the tool" case of D3 passes
  against the shell and the hand-off; a mutant that gives `0` again fails
  it. (lead-4)

For every change: the README gates, `cargo +1.89 test --locked`, Windows
Clippy, and `tests/cli.rs` with no `blt` on `PATH` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2, 2-3 (b), "the renamed `Next:` line uses `loop` on Windows (A4)" | Taken as a point, but not as a product change: A4 says the line prints the real path of the program; "`bin/loop.exe` counts as `bin/loop`" is only the rule for the short name `blt-loop`. The fault is the recipe's default entry name on Windows (`blt-loop.exe`), so the fix is in the recipe (D2 b). |

## Decided by the person

- No question in this round. No contract point changed.

## Sources

- `blt show B129` (Change, Done when 2, 3, 4, 5, Q3, QA, QC; notes
  2026-12-13 12:07:59, 15:17:58, 16:09:25); `architecture.md` (A4, E1,
  E5, G5, P5, stage 13).
- `review/round-43/decision.md` (D1); `review/round-44/handoff.md`;
  reports `review/round-44/audit-2.md` and `review/round-44/audit-lead.md`.
- `tmp/remote/billet-mac-20261213-161758.log`, `-163512.log`,
  `-165217.log`; `tmp/remote/billet-win-20261213-161758.log`.
- `git show v1.5.0:loop/bin/loop` (lines 7464-7560, 7870-7910,
  8166-8225).
- My runs: all gates and `cargo +1.89 test --locked`; shell-against-Rust
  probes; mutants M1-M7 in a temp clone.
