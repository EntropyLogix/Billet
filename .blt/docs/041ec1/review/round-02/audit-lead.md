# Audit: B26, round 02 (lead)

## Verdict

changes needed: one P3 (a surviving mutant: keyword case is tested only
for `changes needed`) and one point for the person (the round view hides
the headings of a report that is still in progress). D1–D3 of round 01 are
done, the gates pass, and of 36 mutants only M3 survives (M14 alone is
equivalent to the current template and is killed with the template
changed).

## Code state

crew's `Code:` line, computed in Root `/config/workspace/Billet`, reports
`WARNING: CHANGED since the handoff` (now `HEAD 85142e9… diff 1420436c0c42`).
The handoff has no `Worktree:` line, so crew compares Root, while the
handoff's summary says the code is in the linked worktree
`/config/workspace/Billet-b26` (branch `b26-crew-status-results`, no
commits). `blt-crew fingerprint` run there prints
`HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff 5adba3926465 untracked e69de29bb2d1`,
equal to the handoff. I audited the code in that worktree. The handoff was
not written by `blt-crew dev B26` run from the worktree, which would have
recorded `Worktree:` and `Branch:` (`crew/bin/crew` lines 506–515).

## Findings

### lead-1 (P3) Keyword case is tested only for `changes needed`

- Where: `crew/bin/crew` `verdict()` (`accepted | accepted[!A-Za-z]*)`),
  `tests/cli.rs` verdict tables of `crew_review_loop` (report 3 and
  decision).
- Problem: contract point 1 shows a verdict that starts with none of the
  keywords as `unrecognized verdict`. The tests check this for
  `Changes needed` only. A `verdict()` that also accepts `Accepted…`
  (mutant M3: `accepted | accepted[!A-Za-z]* | Accepted*)`) passes every
  test, so `Accepted` and `No findings` are not protected.
- Reproduce: in a copy of the worktree, apply M3 to `crew/bin/crew` and run
  `cargo test --locked --test cli -- crew`: it passes.
- Expected: `Accepted` and `No findings` written as the verdict are shown as
  `unrecognized verdict`, and a test asserts it, so M3 and its `No findings`
  counterpart fail.

### lead-2 (P?) The round view hides the headings of a report in progress

- Where: `crew/bin/crew` `detail()` (returns after `in progress`),
  `tests/cli.rs` `crew_review_loop` (round view expects `report 3 … in
  progress` with no headings).
- Problem: contract point 2 says that the round view shows, "for each report
  and the decision", the whole verdict section and the `###` headings; it
  does not limit the headings to finished reports (point 1 does, for the
  counts). For a report whose verdict is still empty, the round view prints
  only `in progress`, even when real findings are already written.
- Reproduce: probe in a temporary registry: `blt review`, `blt-crew audit B1
  --extra`, add `### 2-2 (P1) Real finding written before the verdict` under
  `## Findings`, run `crew status B1 1`: `report 2: …/audit-2.md` then only
  `in progress`. With verdict `no findings` the heading is listed.
- Expected: for the person to decide: either the round view lists the
  headings of a report in progress under `in progress`, or the contract says
  that headings are listed for finished reports and decisions only (the
  current behavior, tested by mutant M30).
- Decided by the person (2026-11-30): headings are shown only for reports
  and decisions that are not in progress; contract point 2 was rewritten,
  no code change.

## Verified claims

Gates, run in the worktree: `cargo fmt --check` OK;
`cargo clippy --all-targets --locked -- -D warnings` OK; `cargo test
--locked`: 11 unit and 47 `tests/cli.rs` tests passed, 0 failed.

Previous decision (round 01):
- D1 done: `tests/cli.rs:6705` `assert_eq!` of the whole `status ID 1` with
  the decision path, its two-line verdict, only `D1`/`D2` under `## Changes`
  (not `### not a change`), and report 3's whole unrecognized verdict
  `Changes needed: wrong case` / `second line`. Mutants M20 (`detail
  decision … Findings`), M31 (decision shown as `none`), M18 (verdict cut to
  its first line), M1/M10 and M30: KILLED.
- D2 done: `items()` drops headings equal to `placeholders()`, which renders
  `crew/templates/audit.md` (with `AUDITOR` from the file name) or
  `crew/templates/decision.md`. Tests `tests/cli.rs:6523–6552`, `6670`,
  `6700`, `6705`. Mutants: placeholder counted (M11), every `(P?)` skipped
  (M12), any auditor's `X-1 (P?) Title` skipped (M13), placeholder always
  `lead` (M32), decision placeholder not skipped (M33), round view uses
  unfiltered headings (M19): KILLED. Hard-coded placeholder (M14) survives
  alone, as it is equal to the current template; with
  `crew/templates/audit.md` changed to `{{AUDITOR}}-1 (P?) Finding title`
  (M14a) or `crew/templates/decision.md` changed to `D1 (P?) Change title`
  (M14b) it is KILLED, because `template_heading()` (`tests/cli.rs:6177`)
  reads the template.
- D3 done: `crew_status_reads_rounds_past_07` (`tests/cli.rs:6766–6779`) runs
  10 rounds and checks `08`, `09`, `010`, `10`, and the refusal of `011`.
  Mutant M22 (`round_detail "$2"`): KILLED.

Contract points, with mutants in a copy of the worktree (outside the
repository, deleted afterwards), each run with `cargo test --locked --test
cli -- crew`:
- Point 1: M2 template text not `in progress`, M4 `accepted*` without a word
  boundary, M5/M6 keyword with explanation unrecognized, M7 no priority
  breakdown, M8 no singular, M9 priorities in reverse order, M15 headings
  taken from the whole document, M16 decision counted from `## Findings`,
  M17 times printed again: all KILLED. M3: SURVIVED (lead-1).
- Point 2: M21 handoff path not printed, M23 round past the last allowed,
  M24 wrong round count in the refusal, M25 three arguments allowed, M26
  non-numeric round allowed, M34 no length guard: all KILLED.
- Point 3: M27 unrecognized decision gives `blt rework`, M28 `accepted`
  with an explanation does not give `blt close`, M29 lead/extra auditor
  print the raw first line instead of the keyword: all KILLED.
- Point 4: read in the diff: usage in `crew/bin/crew:42–43`, `crew/SKILL.md`
  description and `argument-hint`, `crew/README.md`, and `README.md`
  describe `status ID [ROUND]`.
- Real data, run with the worktree's `crew/bin/crew` in Root: `status B23`
  gives counts matching the documents' `###` headings (for example round 02
  decision `3 changes (P3: 2)`, one heading `D3 Remove the comments …`
  without priority); `status B26 1` shows both documents in full without
  placeholders; `status B26 02` shows both in progress; `status B26 3` is
  refused with `review rounds: 2`; `status B26 1 x` gives the usage.

## Not verified

- Documents with CRLF line ends: a heading would keep its `\r`, so the
  placeholder would be counted. Not seen in real data and not in the
  contract; a probe with a CRLF report would confirm it.
