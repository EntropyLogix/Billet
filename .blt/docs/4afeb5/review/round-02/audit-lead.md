# Audit: B65, round 02 (lead)

## Verdict

accepted (no findings; D1-D4 of round 01 done)

## Code state

`Code: matches the handoff (HEAD 94482ce... diff 936c823c5df6 untracked
8b40aa611879)` from `blt-loop audit B65` and again from `blt-loop status
B65` at the end of the audit. Read in `/config/workspace/Billet-b65` as
`git diff` against `main` (94482ce) plus the new files
`loop/roles/invoke.md` and `loop/roles/invoke-off.md`.

## Findings

None.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b65`: `cargo fmt --all --
--check` exit 0; `cargo clippy --locked --all-targets -- -D warnings`
exit 0; `cargo test --locked` exit 0 (lib 11, cli 186).

Round 01 decision, item by item:

- D1: `tests/cli.rs:11996-12030`
  `loop_session_one_reads_a_failure_only_in_its_round`. `audit-2` fails in
  round 01 (`FAKE_ACT=fail`, `exit code 1` asserted at 12009-12011), rework
  and a new review, a hand-made round-02 `audit-2.md`; `--extra 2` refused
  with the exact `already exists` text (12018-12022); `--extra` without N
  refused with `has no extra auditor 3` (12023-12027), so it did not take
  2; `run_snapshot` and the report unchanged (12028-12029). Mutant below.
- D2: `tests/cli.rs:12034-12058`
  `loop_session_one_ends_its_run_when_the_start_fails`. A file at
  `questions`; exit 2, `kind=one`, `state=ended`, no agent call
  (12043-12052); after the file is removed, `01-dev` starts and ends with
  exit 0 (12053-12057). Mutant below.
- D3: read in the files and in the rendered output of `blt-loop invoke`
  (probe with `XDG_CONFIG_HOME` in a temporary directory, values
  `"session"` and `"off"`, both exit 0, `{{LOOP}}` replaced):
  `loop/roles/invoke-off.md:10-11` names the person, no "they";
  `loop/roles/invoke.md:4-6` full sentence; `loop/roles/invoke.md:34-35`
  "It waits up to about 9 minutes. If it prints `running`, run it again.";
  `loop/roles/config.md` step 4 "make one only when the person wants one;
  a file with only `"invoke"` is valid".
- D4: `grep -n "A new session is better" -r loop README.md`: only
  `loop/README.md:254` ("A new session is better for audits: ..."); the
  paragraph is not in `loop/roles/invoke.md`.
- Existing tests unchanged: `git diff -U0 tests/cli.rs` has removed lines
  only in `loop_config_shows_the_loop_file_and_probes_agents` and
  `loop_shows_people_only_the_usage_forms`, the two tests the contract
  names (same as round 01). The rule guards and `invoke` tests pass in the
  full run.

Mutants (copy of the worktree in a temporary directory, own
`CARGO_TARGET_DIR`; base run of `cargo test --locked -q --test cli
loop_session_one_`: 4 passed; copy deleted at the end):

| Point | Mutant | Result |
| --- | --- | --- |
| Decision 23: round in the failure read (D1) | `select(.role == $role and .round == $round)` → `select(.role == $role)` in `recorded_failure` | caught: `loop_session_one_reads_a_failure_only_in_its_round` fails |
| Decision 22: failed start ends the run (D2) | `(session_launch) \|\| { set_value "$RUN_FILE" state ended; exit 2; }` → `session_launch` | caught: `loop_session_one_ends_its_run_when_the_start_fails` fails at `tests/cli.rs:12051` |

No mutants for D3 and D4: they are text, checked by reading and by the
probe. The other contract points kept the mutants of round 01
(`round-01/audit-lead.md`); the handoff says no product code changed in
this round.

Handoff "Disputed": `architecture.md` (Approach, `roles/invoke.md`, "What
a new session is good for (one line)") is now out of date after D4. The
round 01 decision already records this; no point of the contract changes
(the contract asks for the reason only in `loop/README.md`). Not a
finding.

## Not verified

- That `loop/bin/loop` did not change in round 02: the work is not
  committed, and the fingerprint covers all files together. Its mtime
  (10:22:12) is after the round 01 decision (10:20:29), which fits the
  developer's mutants with restore (handoff: "file restored (`cmp`
  equal)"). The gates and all round 02 mutants pass on the current code.
  A diff against a saved round 01 copy would confirm it.
- As in round 01: whether a real agent reads a request in words as the
  person meant it, and the Windows path of the loop file.
