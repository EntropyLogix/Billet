# Decision: B129, round 18

## Verdict

changes needed

## Changes

Stage 4 (`config [--show]`, `invoke`, loop file and profiles) is not yet
accepted. The only report used is `audit-lead.md` of this round (no
other auditor reports; `blt-loop status B129` has none in progress).
Each finding of it is accepted. This is a fix round of stage 4 (Q3): no
stage 5 work in it.

### D1 (P2) Read loop file and project config as 1.5.0 does

- Change: address lead-1. For `.blt/config.json` and the loop file,
  bytes that are not UTF-8 and a lone low surrogate escape (`"\udc00"`)
  give the 1.5.0 (`jq`) result: U+FFFD in their place, not "not valid
  JSON". A lone high surrogate stays refused, as in 1.5.0.
- Where: `src/loop/json.rs:37` (`stream`) or the readers in
  `src/loop/config.rs:108` and `:450`; goldens in
  `tests/golden/loop/config/**` and `tests/golden/loop/invoke/**`.
- Done when: goldens recorded from `v1.5.0` cover the four reproduce
  cases of lead-1 (loop file `{"x":"\xff"}` with `invoke`; a valid
  profile with a not-UTF-8 model and one with `"\udc00"` with
  `config --show`; `.blt/config.json` with a not-UTF-8 value with
  `config --show`) and the lone high surrogate; they pass against the
  shell and the hand-off; a mutant that keeps the strict check fails
  them.

### D2 (P2) Unset HOME: same stdout as 1.5.0

- Change: address lead-2. With `HOME` unset, `config`, `config --show`
  and `invoke` print the 1.5.0 stdout and exit code: the skill path in
  each "has no blt-loop skill (... is missing)" line is empty, and with
  `XDG_CONFIG_HOME` also unset the loop file path is empty everywhere
  1.5.0 prints it (`Invoke: off (no loop file at )`, `Loop file:  (does
  not exist)`, `Read:`, `Write:`, `{{LOOP_FILE}}`). No shell error lines
  (E1).
- Where: `src/loop/config.rs` (`skill_file`, loop file path of
  `read_loop_file`); goldens.
- Done when: goldens for `config --show` with `HOME` unset and
  `XDG_CONFIG_HOME` set (profiles of all three agents), and for
  `invoke` and `config` with both unset. As 1.5.0 prints shell error
  lines here, these may be `written` cases (G3) with their reason in the
  handoff; their stdout and exit code are the 1.5.0 bytes. They pass
  against the hand-off; a mutant that builds paths from an empty `HOME`
  fails them.

### D3 (P2) Test the LOOP text with a line break

- Change: address lead-3. Add a recorded golden (Linux and macOS, name
  says so, G5) of `config` and `invoke` where `BLT_DIR` (or the program
  path) ends in a line break, so `{{LOOP}}` is the `sh -c '...' sh` form.
- Where: `tests/golden/loop/config/**`, `tests/golden/loop/invoke/**`.
- Done when: the case is recorded from `v1.5.0` and passes against the
  shell and the hand-off; mutant M17 of the audit
  (`src/loop/text.rs` `render_loop_name`: `if !newline` made `if true`)
  fails it.

For all changes: README gates, `cargo +1.89 test --locked` and
`cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop
--test loop_golden -- -D warnings` pass; all goldens and all CLI tests
pass with the hand-off on. While night mode lasts, no push and no CI
run. No install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| macOS and Windows runs of the stage 4 goldens | Not a finding: night mode (note of 2026-12-10 21:13:50) has no CI run; the CI check by hand covers them. |
| Other `jq` versions for D1 | Not reproduced; the recorder uses `jq` of the Linux recording machine (G2). |

## Decided by the person

No contract point changed. The person was not asked: each change keeps
the 1.5.0 bytes the contract asks for. If the person prefers that an
unset `HOME` may give the Rust paths (D2), that needs a new allowed
difference in the contract (E1 or E4) with their yes.

## Sources

- `blt show B129` (Change, Done when 2-4, Q3, QA, QB, night mode note);
  `architecture.md` (G2-G5, E1-E6, stage 4);
  `review/round-17/decision.md`; `review/round-18/handoff.md`;
  `review/round-18/audit-lead.md`.
