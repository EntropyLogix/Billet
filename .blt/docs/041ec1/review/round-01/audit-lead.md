# Audit: B26, round 01 (lead)

## Verdict

changes needed: one P2 (the round view of a round with a decision is not
tested) and one P3 (round numbers with leading zeros are tested only as
`01`). The contract points of the overview, the refusals, `Next:`, and the
documents hold, and the gates pass. One point goes to the person: template
placeholder headings count as findings or changes.

## Code state

`Code:` from `blt-crew audit B26` reports WARNING: CHANGED since the
handoff (handoff HEAD 1b271b3 diff b0428cfd3859, now HEAD 85142e9 diff
4565e1a4e722). The installed crew predates B21, so the handoff has no
`Worktree:` line, and crew computed the fingerprint in Root
(`/config/workspace/Billet`, `main`, which moved on to 85142e9 and has
other sessions' uncommitted work). The handoff says the code is in
`/config/workspace/Billet-b26`. There, `blt-crew fingerprint` (crew itself)
prints `HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff b0428cfd3859
untracked e69de29bb2d1`, the handoff's fingerprint. I audited the code in
`/config/workspace/Billet-b26`. `git status` there shows the five files
named in the handoff and no commits on top of 1b271b3.

## Findings

### lead-1 (P2) The round view of a round with a decision is not tested

- Where: `tests/cli.rs:6516` (the `one` string expected for `status ID 1`
  and `01`), product code `crew/bin/crew` `round_detail()`/`detail()`.
- Problem: contract 2 requires the round view to show the decision's path,
  its whole `## Verdict` section and the `###` headings under `## Changes`.
  The only round-view assertion runs while the round has no decision
  (`decision: none`) and no report with an unrecognized verdict. Four
  mutants of `crew/bin/crew` survive `cargo test --locked --test cli crew`:
  - M16: `detail decision "$dir/decision.md" Findings` (decision headings
    taken from `## Findings`, so none are listed);
  - M31: `if false; then detail decision ...` (an existing decision shown as
    `decision: none`);
  - M32: the decision's `## Verdict` section not printed;
  - M33: a report with an unrecognized verdict shown as `in progress` in
    the round view.
- Reproduce: in a copy of the worktree, apply one of these mutants and run
  `cargo test --locked --test cli crew`: 4 passed.
- Expected: a test compares the whole round-view output of a round that has
  a decision with a multi-line verdict and `###` headings under
  `## Changes` (and a `###` heading outside `## Changes` that is not
  listed), and a report whose verdict is unrecognized. All four mutants
  fail it.

### lead-2 (P3) Leading zeros in ROUND are tested only with `01`

- Where: `crew/bin/crew` `role_status` (`wanted=${2#"${2%%[!0]*}"}`),
  `tests/cli.rs:6534-6535`.
- Problem: the code strips leading zeros before `round_name`, which runs
  `printf '%02d'`. `/bin/sh` here is dash, whose `printf` reads `08`, `09`
  as invalid octal numbers and `010` as 8. Mutant M34 (keep `$2` as given and
  refuse only a numeric 0) survives, because the only round tested is round
  1, and `01` is the same in octal and decimal.
- Reproduce: apply M34 in a copy and run `cargo test --locked --test cli
  crew`: 4 passed.
- Expected: a test with at least 10 rounds shows that `status ID 08`, `09`
  and `010` show rounds 08, 09 and 10, so that M34 fails.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b26`: `cargo fmt --check`
exit 0; `cargo clippy --all-targets --locked -- -D warnings` exit 0;
`cargo test --locked` exit 0 (11 unit tests, 46 in `tests/cli.rs`).

Contract 1 (overview), read in `role_status`, `verdict()`, `tally()`,
`summary()`, and asserted in `tests/cli.rs:6499-6529`, `6642-6648`.
Mutants, each killed by `cargo test --locked --test cli crew`:
- M1 `changes needed` followed by text not recognized; M11 the same for
  `no findings`; M12 the same for `accepted`; M13 `accepted*` (letters after
  the keyword accepted); M2 the decision template text not `in progress`;
  M8 an unrecognized verdict printed as the raw line;
- M3 no priority breakdown; M4 priorities in order of appearance; M7 always
  the plural noun; M5 a count shown for `in progress`/`unrecognized verdict`;
  M35 no count for `no findings`; M6 `###` headings of the whole document
  instead of the section; M9 decision counted from `## Findings`;
- M10 a time added to the decision line (`status shows no times`).

Real data: `crew/bin/crew status` of the worktree run in the main checkout
for B6, B16, B18–B21, B23, B25–B27, B29 shows only the keywords, counts with
`(Pn: k)` in ascending order, and no times. Every `###` heading without
`(Pn)` in those documents (D2–D5 of two issues) indeed has no priority.
`status B23 1` shows the whole three-line verdict that used to be cut at
"writes the,", lead-1…lead-5 and D1…D5.

Contract 2 (round view and refusals), read in `role_status`,
`round_detail()`, `detail()`. Killed mutants: M14 only the first verdict
line; M15 no finding headings; M21 no handoff path; M22 no report path;
M30 template headings shown for a report in progress; M17 the refusal
without the number of rounds; M18 rounds above the count accepted; M20
round 0 accepted; M19 three arguments accepted. Refusals checked by hand:
`status B23 010` → `blt-crew: B23 has no round 010 (review rounds: 5).`,
exit 2. The surviving mutants are lead-1 and lead-2.

Contract 3 (`Next:` and roles). `next_step` and `described()` both call
`verdict()`. Killed: M24 an unrecognized decision gives rework; M26 `Next:`
reads the raw first line (`accepted —` multi-line does not close); M25 the
role's `existing, verdict:` reads the raw first line. M23 (`accepted*` in
`next_step`) survives but is equivalent: `verdict()` only ever returns
`accepted` for that branch. No other code in `crew/bin/crew` reads a
verdict (`grep -n verdict`). The role texts name the keywords
(`crew/roles/audit.md:8-9`, `crew/roles/lead.md:50`).

Contract 4: the usage text (`crew/bin/crew:42-43`), `crew/SKILL.md`
`description` and `argument-hint`, `crew/README.md:27-37` and `README.md:465-467`
describe `status ID [ROUND]`. Killed: M27 the usage line reverted, M28 the
`argument-hint` reverted. M29 (the round-form sentence removed from
`crew/README.md`) survives. Contract 5 asks for tests of 1–3 only, so this
is not a finding. `crew/agents/openai.yaml` has no syntax to update.

Handoff "Disputed": I agree with both. An unrecognized decision verdict
must be fixed by the lead, so "the lead continues the round" is the right
`Next:`. "Shows that round only" allows the round view without `Issue:`
and `Next:`.

Handoff line references drifted by a few lines (for example
`tests/cli.rs:6644` is a closing `);`, and the assertion is at 6642-6643).
The assertions themselves exist as claimed.

Mutants were run in a copy of the worktree in the session scratchpad, with
its own `target`. The copy is deleted.

## Not verified

- Behavior of `### ` lines inside fenced code blocks under `## Findings`
  (they would be counted). No real document has one. A report quoting
  Markdown headings in a code fence would confirm whether the counts mislead.
