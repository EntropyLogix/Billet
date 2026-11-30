# Audit: B26, round 03 (lead)

## Verdict

changes needed: one P2. D1 of round 02 is done, the gates pass on stable and
on 1.89, the diff applies cleanly to the current `main` (85142e9) and its
`cli` tests pass there. One contract rule has no test: in the round view, a
report or decision in progress shows only `in progress` (mutant R3 survives).

## Code state

The `Code:` line printed by the installed `blt-crew audit B26` in the main
checkout says `WARNING: CHANGED since the handoff` (now `HEAD 85142e9…
diff 0e0424d46c11`). That run reads the main checkout, not the worktree the
handoff names (`Worktree: /config/workspace/Billet-b26`, branch
`b26-crew-status-results`). In that worktree, `blt-crew fingerprint` prints
`HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff 525cf32193d7 untracked
e69de29bb2d1`, identical to the handoff, and the branch's own
`crew/bin/crew status B26`, run from the main checkout, prints
`Code:  matches the handoff`. I audited the code in the worktree.

## Findings

### lead-1 (P2) The round view rule for a document in progress has no test

- Where: `tests/cli.rs`, `crew_review_loop`, round view assertions
  (`tests/cli.rs:6575` and `tests/cli.rs:6705–6711`); product code
  `crew/bin/crew`, `detail()` (the `return` after `printf '    in progress\n'`).
- Problem: contract point 2 says a report or decision in progress shows only
  `in progress`. The only round view with a document in progress
  (`tests/cli.rs:6575`) has report 3 holding nothing but the template
  placeholder heading and an empty verdict, and no round view in the tests
  has a decision in progress. Mutant R3 (removing that `return`, so a
  document in progress also prints its verdict section and its headings)
  passes `cargo test --locked --test cli -- crew` (exit 0).
- Reproduce: in a copy of the worktree, delete the `return` line after
  `printf '    in progress\n'` in `detail()`, run
  `cargo test --locked --test cli -- crew` → exit 0. With that mutant, a
  probe registry (copy of `.blt` in a scratch git repo) whose round-03
  `audit-lead.md` has an empty verdict and a real heading
  `### lead-3 (P3) Another` under `## Findings`, and whose `decision.md` is
  the untouched template, gives for `crew status B26 3`:
  `report lead: …\n    in progress\n    - lead-3 (P3) Another` and
  `decision: …\n    in progress\n    changes needed | accepted`. The product
  code prints only `in progress` in both places.
- Expected: a case in the round view test where a report in progress has a
  real finding heading and a decision in progress has the template verdict,
  with the whole output compared, so that mutant R3 fails the test.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b26` after the handoff:

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test --locked` → exit 0 (lib 11 passed, cli 47 passed)
- `cargo +1.89 test --locked` → exit 0 (11 passed, 47 passed)
- The worktree diff applied with `git apply --3way` to a clone at `main`
  85142e9: clean; `cargo test --locked --test cli` there → 48 passed.

Handoff claims (round 02 D1):

- Report rows `("Accepted", "unrecognized verdict")` and
  `("No findings.", "unrecognized verdict")` exist at
  `tests/cli.rs:6526–6527`; the decision row `"Accepted"` → `unrecognized
  verdict` and `Next: … (the lead continues the round)` at
  `tests/cli.rs:6663–6667`. Read.
- Mutant M1 `accepted | accepted[!A-Za-z]* | Accepted*)` → exit 101 at
  `tests/cli.rs:6533`. With the report rows `Accepted` and `No findings.`
  removed from the test, M1 still fails at `tests/cli.rs:6674` (the decision
  row kills it on its own), as claimed.
- Mutant M2 `'no findings' | 'no findings'[!A-Za-z]* | 'No findings'*)` →
  exit 101 at `tests/cli.rs:6533`. D1 is done.

Mutants, each run in a copy of the worktree with
`cargo test --locked --test cli -- crew` (exit 101 = killed):

| Point | Mutant | Result |
| --- | --- | --- |
| 1 | M3 `accepted*)` without word boundary | killed, 6533 |
| 1 | M5 unrecognized verdict printed as raw text | killed, 6533 |
| 1 | M6 template text `changes needed \| accepted` not in progress | killed, 6533 |
| 1 | M7 `no findings` case removed | killed, 6533 |
| 1 | M8 counts added to `unrecognized verdict` | killed, 6705 |
| 1 | M9 placeholder heading not skipped | killed, 6533 |
| 1 | M16 placeholder hard-coded in `placeholders()` with both template headings changed (control: product code with the changed templates passes) | killed, 6533 |
| 1 | M10 priority breakdown dropped | killed, 6567 |
| 1 | M11 total always 1 | killed, 6554 |
| 1 | M12 plural always `s` | killed, 6554 |
| 1 | M13 `section()` does not stop at the next `##` | killed, 6483 |
| 1 | M15 unranked heading not counted | killed, 6554 |
| 1 | T1 time added back to the `handoff:` line | killed, 6733 |
| 2 | R1 only the first verdict line shown | killed, 6575 |
| 2 | R2 trailing blank lines of the verdict kept | killed, 6575 |
| 2 | R4 placeholder heading listed | killed, 6711 |
| 2 | R10 handoff path not shown | killed, 6575 |
| 2 | R11 decision not shown | killed, 6711 |
| 2 | R5 missing round accepted | killed, 6160 |
| 2 | R6 round `0` accepted | killed, 6160 |
| 2 | R7 refusal without the number of rounds | killed, 6162 |
| 2 | R8 more than two arguments accepted | killed, 6160 |
| 2 | R9 non-numeric round accepted | killed, 6160 |
| 2 | R12 leading zeros not stripped | killed, 6775 |
| 2 | R3 `return` after `in progress` removed | **survives** → lead-1 |
| 3 | N1 decision with `unrecognized verdict` → lead returns it with rework | killed, 6676 |
| 3 | N3 lead's `existing, verdict:` reads the raw first line | killed, 6483 |

Surviving mutants that do not violate the contract:

- M4 `'changes needed'*)` (no word boundary): `changes neededx` would show as
  `changes needed`. The contract says "starts with" the keyword, which that
  text does; the word boundary is a stricter choice of the code, tested only
  for `accepted` (`acceptedly`). Not a finding.
- M14 breakdown restricted to P1–P3: crew priorities are P1–P3 only.
- N2 `accepted*)` in `next_step()`: equivalent, `verdict()` already returns
  the bare keyword.

Points 4 and 5, read:

- Usage in `crew/bin/crew:42–43`, `crew/SKILL.md` description and
  `argument-hint`, `crew/README.md` and `README.md` describe
  `status ID [ROUND]`.
- Real data, branch `crew/bin/crew` run from the main checkout:
  `status B26` shows verdicts and counts per round without times;
  `status B26 02` shows the whole verdicts and the headings, including
  `lead-2 (P?) …`; `status B26 4` → `blt-crew: B26 has no round 4 (review
  rounds: 3).`, exit 2; `status B23` shows `report 2: changes needed,
  1 finding (P2: 1)` and `report lead: accepted` for round 04.

## Not verified

- macOS (`date`, `awk`, `sed` variants): `TESTING.md` requires Linux and
  macOS; I ran Linux only. Running `cargo test --locked` on macOS would
  confirm it.
