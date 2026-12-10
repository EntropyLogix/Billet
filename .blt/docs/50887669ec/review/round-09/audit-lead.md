# Audit: B129, round 09 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD eede75e65b64dbcabde1b82334be1052400b1da8 diff 9f6fd0ce0564 untracked cd4be7ad1752)`.
After the probes, `blt-loop fingerprint` in the worktree printed the same
line, and `git status --short` shows the same 7 changed and 7 new paths
as before. Probes were in the ignored `tmp/probe.FSJVEi/` of the worktree
(the person's rule in this session). Stage 2 is audited as a first-round
audit (QA), on the diff since `eede75e`.

## Findings

### lead-1 (P2) B138 goldens do not test "outside a supervisor run, Next: is as in 1.5.0"

- Kind: normal use
- Where: `tests/golden/loop/status/supervisor-next/recipe.json`;
  `src/loop/status.rs:635-643`, `src/loop/session_state.rs:211-213`
- Problem: the cases with no run (B1), a stopped run (B2) and a `kind=one`
  run (B3) have no sessions, so no role would be refused. A port that
  leaves out refused roles also outside an active supervisor run is not
  caught. Done when 3 and the handoff row "B138 / P5" say this shape is
  covered.
- Reproduce: in a copy of the worktree, mutant M1 (drop `sup &&` in
  `open_optional_next`) and mutant M6 (drop `&& self.run_kind() != "one"`
  in `active_supervisor_run`). `cargo build --bin blt-loop`, then
  `cargo test --locked --test loop_golden --bin blt-loop` and
  `cargo test --locked --test cli -- status report`: all pass for both.
- Expected: goldens recorded from `v1.5.0` where a role that
  `session start` would refuse (for example a done `designer` session,
  or the contract audit limit) is still listed in `Next:` with no run,
  with a stopped run, and with a running `kind=one` run. M1 and M6 fail.

### lead-2 (P2) Lines are read in another way than 1.5.0 (CR, last line, non-UTF-8)

- Kind: rare system
- Where: `str::lines` and `fs::read_to_string` on documents, for example
  `verdict`, `section`, `items` and `recorded` (`src/loop/issue.rs`,
  `src/loop/status.rs:54`), and `report_questions`
  (`src/loop/report.rs:764`)
- Problem: `str::lines` removes a `\r` before `\n`, counts a last line
  with no `\n`, and a file that is not UTF-8 is skipped. The 1.5.0 tools
  (`grep`, `awk`, `sed`, `cat`) keep the `\r`, read bytes, and `cat`
  joins a last line with no `\n` to the next file. Results differ from
  1.5.0, also the `Next:` line.
- Reproduce (shell `v1.5.0` against `target/debug/blt-loop`, same
  registry and stubs):
  - `decision.md` and `audit-x.md` with CRLF line ends, round 01 in
    review: 1.5.0 prints `report x: unrecognized verdict`,
    `decision: unrecognized verdict` and
    `Next: … audit B1 (the lead continues the round)`; Rust prints
    `accepted`, `changes needed, 1 change (P2: 1)` and
    `(the lead returns it with blt rework)`. `status B1 1` also differs.
  - `handoff.md` with CRLF and `Worktree: <existing dir>`: 1.5.0 prints
    `the recorded worktree … does not exist.`; Rust prints
    `CHANGED since the handoff`.
  - `report B1`, `questions/a.md` = `## Question\r\n`: 1.5.0 `0`, Rust `1`.
    `## Question\n` plus bytes `\377\376`: 1.5.0 `1`, Rust `0`.
    `a.md` = `x\n## Question` (no last `\n`) and `b.md` =
    `## Question\n`: 1.5.0 `0`, Rust `2`.
- Expected: the same bytes as 1.5.0 for these files (split on `\n`
  only, read bytes, the question count of `cat questions/*.md`), with a
  golden for CRLF documents and the question cases.

### lead-3 (P3) report drops session times that 1.5.0 accepts

- Kind: forced failure
- Where: `valid_stamp`, `epoch` (`src/loop/report.rs:25`, `src/loop/report.rs:74`)
- Problem: 1.5.0 reads a time with `fromdateiso8601` (glibc
  `strptime`, jq 1.7): it accepts `2026-02-31T10:00:00Z` (as 3 March),
  second `60`, and a leading space with a one-digit last field. Rust
  checks the calendar strictly and drops the row.
- Reproduce: `sessions.jsonl` with a `dev` row (10:00-10:10) and a
  `lead` row with `started`/`part_started` `2026-02-31T10:00:00Z`,
  `ended` `2026-02-31T10:05:00Z`: 1.5.0 prints
  `2 sessions, wall time 1464h05m` and a `lead` row; Rust prints
  `1 session, wall time 10m00s` and no `lead` row. Same with `ended`
  `2026-01-01T23:59:60Z`.
- Expected: the 1.5.0 result on Linux for these times, with a golden.

### lead-4 (P3) A non-string session id hides all contract-audit sessions

- Kind: forced failure
- Where: `contract_audit_count` (`src/loop/session_state.rs:250`, `src/loop/session_state.rs:270`)
- Problem: when a `contract-audit` row has a number or `true` in
  `session`, `started` or `question`, Rust returns only the note count.
  1.5.0 (`jq` string interpolation) counts the rows.
- Reproduce: open issue, `contract-audit.md` with verdict `no findings`,
  no notes, `sessions.jsonl` =
  `{"role":"contract-audit","session":1,"started":"a","exit":0}` and
  `{"role":"contract-audit","session":2,"started":"b","exit":"0"}`.
  1.5.0 `status B1` prints `  audits: 2 of 3`; Rust prints no `audits`
  line. The same count feeds `start_block`.
- Expected: the 1.5.0 key and count for any JSON value, with a test.

### lead-5 (P2) No golden for the missing-tool refusal of status and report

- Kind: forced failure
- Where: `tests/golden/loop/status/refusals`, `tests/golden/loop/report/refusals`
- Problem: Done when 2 asks for each kind of refusal per command. The
  refusals `blt is required but not installed` and
  `git is required but not installed` (`issue::need`) have no case for
  `status` or `report`.
- Reproduce: the call lists of both refusal cases (11 and 9 calls) have
  no `PATH` without `blt` or `git`. A probe with only `git` on `PATH`
  gives `blt-loop: blt is required but not installed`, exit 2, for both
  1.5.0 and Rust.
- Expected: recorded cases for both tools and both commands.

## Verified claims

- Gates (run by me): `cargo fmt --all -- --check` 0;
  `cargo clippy --quiet --locked --all-targets -- -D warnings` 0;
  `cargo test --quiet --locked` 0 (430 CLI, 17 golden harness, unit
  tests); `cargo +1.89 test --quiet --locked` 0;
  `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings` 0.
- Round 08 D1: `loop/bin/loop` hands off `status` and `report` (diff:
  both left the shell list); a probe with `BLT_LOOP_RUST=/bin/echo`
  printed `status B1` and `report B1`. Goldens run in `shell` and
  `handoff` mode for all 12 stage 2 cases (traced by a print in a copy).
  `handoff_execs_ported_but_not_unported_commands` passes.
- Handoff test lines: `tests/cli.rs:14182`, `25905`, `26343`,
  `src/loop/session_state.rs:446`, `src/loop/issue.rs:687`,
  `src/loop/report.rs:919`, `src/loop/report/transcript.rs:336`,
  `src/loop/report/proof.rs:537` exist and pass.
- B147: probe, folders `w` and `w\n`, each with `.blt`, cwd `w\n`:
  1.5.0 ran `blt show` in `w`, Rust in `w\n` (the written case
  `status/unix-cwd-line-break` is right).
- Differential probes, 1.5.0 shell against Rust, same stubs: `status`
  forms (`0`, `00002`, `00000`, `99999`, `x`, extra args, empty), round
  detail with reports `Zed`, `_u`, `lead`, `é`; `report` refusals;
  Claude transcripts (duplicate ids, `<synthetic>`, bad first line,
  subagents, `n/a` cells, `+` marks, `k`/`M` rounding); Codex
  transcripts (`token_usage_record` with and without `response_id`,
  context change, `token_count` windows for a supervisor), wait and
  other times with `stopped` parts; times with `+01:00`; a number
  `round` and `exit`; the B138 case B4 with an active run. All the same.
- Files: missing handoff and decision (goldens); unreadable
  `decision.md`: same stdout, only the 1.5.0 `awk` error lines differ
  (E1); empty `audit-e.md` and `handoff.md`: same; not made by the tool:
  lead-2, lead-3, lead-4.
- All or nothing: not used here, because `status` and `report` change
  no files; the scratch index of the moved-tree check is removed on drop
  (`proof.rs:133`, test `proof.rs:537`).
- Parallel work: not used here, because both commands only read; a
  change during the read gives the state of that moment, as in 1.5.0.
- Repository: linked worktrees, bare repository and `BLT_DIR` (goldens
  `status/linked`, refusal cases); a submodule without `.blt` (probe:
  same output); a deleted main checkout cannot be reached (git then
  fails in the linked worktree, both fall back to the registry above).
- System: CRLF files (lead-2). Another OS, case-insensitive file system,
  long paths: see "Not verified".
- A run started again or stopped: `report` with `stopped` and failed
  sessions (probes and goldens); status with failed and repeat sessions
  (golden `supervisor-next`).
- Mutants (copy in `tmp/probe.FSJVEi/mut`; bin built, then goldens,
  bin unit tests and `cli -- status report`):
  - M1 filter outside a supervisor run: survived (lead-1).
  - M2 no filter in an active run: caught (goldens).
  - M3 a failed last session no longer allows a retry: caught (unit).
  - M4 contract audit limit `>=` to `>`: caught (goldens).
  - M5 review hint without the roles file check: caught (goldens).
  - M6 a `kind=one` run counts as a supervisor run: survived (lead-1).
  - M7 B147, the cwd loses its last line breaks: caught (goldens).
  - M8 merge of touching time spans `<=` to `<`: survived; equivalent
    (touching spans give the same sums).
  - M9 waiting time without the active overlap: caught (CLI).
  - M10 `stopped` no longer counts as started again: caught (CLI).
  - M11 running sessions counted in the table: caught (goldens, CLI).
  - M12 closed issue with no issue files is a new case: caught (goldens).
  - No mutant for the Windows normalizer fix: test code, not product
    behavior; it runs only on Windows.

## Not verified

- Native Windows and macOS: the normalizer fix for run 48519116923
  (`tests/loop_golden.rs:1375`), `pid_running` on Windows, and the state
  folder under `HOME` on Windows. A green CI run on this commit confirms
  them.
- `no .blt registry found above $PWD` with a `PWD` that is not the
  working directory (Rust prints the `PWD` value as given): needs a
  folder with no `.blt` above it, outside the project; the probes stay in
  `tmp/` of the worktree, which has `.blt` above it.
- Order of `audit-*.md` reports under a `/bin/sh` that sorts globs by
  locale (macOS): needs a macOS run with a UTF-8 locale.
- Case-insensitive file systems, long paths, other git versions.
