# Audit: B129, round 10 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD eede75e65b64dbcabde1b82334be1052400b1da8 diff 23ab876d5c79 untracked 5e4c6c723b89)`.
`blt-loop status B129` at the end printed the same line. Probes and
mutants ran in a scratch folder outside the repository (a
`git clone --shared` at `eede75e` with the worktree files copied in);
the worktree was not changed. This is a fix round of stage 2 (`status`,
`report`): a later-round audit of D1-D5 of round 09.

## Findings

### lead-1 (P3) A note line with a CR is read in another way than 1.5.0

- Kind: rare system
- Where: `str::lines` on `issue.notes`, for example
  `contract_audit_limit`, `contract_audit_decision`,
  `contract_audit_count` (`src/loop/session_state.rs:227`, `:254`,
  `:300`), `pending_first`, `last_step`, `preparation_note`
  (`src/loop/status.rs:62`, `:81`, `:109`), `role_note`
  (`src/loop/issue.rs:274`)
- Problem: `str::lines` removes a `\r` before `\n`. 1.5.0 reads the
  notes with `grep` and `awk`, which keep the `\r`; so
  `one more audit\r` does not match `one more audit([: ]|$)` in 1.5.0,
  but matches in Rust. This is the class of round 09 D2 (split on `\n`
  only), for the notes text of `blt show --json`. The limit feeds the
  `audits:` line and the start check of P5.
- Reproduce: probe (1.5.0 shell from `git archive v1.5.0 loop` against
  `target/debug/blt-loop`, same stub `blt`), open issue B1,
  `contract-audit.md` with verdict `changes needed`, notes
  `- 2026-01-01 10:00:00 UTC contract-auditor: contract audit: changes needed\n- 2026-01-02 10:00:00 UTC supervisor: contract audit: one more audit\r\n`.
  `status B1`: 1.5.0 prints `  audits: 1 of 3`; Rust prints
  `  audits: 1 of 4`.
- Expected: notes are split on `\n` only, as 1.5.0 does; a recorded
  golden with a CR in a note line passes against the shell and the
  hand-off.

### lead-2 (P3) report keeps a session at 1969-12-31T23:59:59Z

- Kind: forced failure
- Where: `epoch` (`src/loop/report.rs:25`)
- Problem: jq 1.7 `fromdateiso8601` fails with
  `invalid gmtime representation` when `timegm` gives `-1`, so 1.5.0
  drops a session row with that time (`good` is false), and a Claude or
  Codex transcript line with that `timestamp` stops the jq program.
  Rust returns `-1` as a good time. D3 of round 09 asks for the jq 1.7
  rule on Linux.
- Reproduce: `jq -rn '"1969-12-31T23:59:59Z" | try fromdateiso8601 catch .'`
  prints `invalid gmtime representation`. Probe, review issue B1,
  `sessions.jsonl` with a `dev` row (2026-01-01 10:00-10:05) and a
  `lead` row `started` `1969-12-31T23:59:59Z`, `ended`
  `1970-01-01T00:00:05Z`: 1.5.0 prints `1 session, wall time 5m00s` and
  no `lead` row; Rust prints `2 sessions, wall time 490906h05m` and a
  `lead` row of `6s`.
- Expected: a time whose epoch is `-1` is not a good time, as in jq 1.7;
  a test shows it. The transcript case: the 1.5.0 result, or an allowed
  difference named by the person.

### lead-3 (P2) No CI run for this round

- Kind: normal use
- Where: `review/round-10/handoff.md` "Contract notes"; navigator note
  of 2026-12-10 12:10:58 on B129
- Problem: the person's note asks, from round 10, for a push of the
  worktree state to `b129-ci` and a CI run named in the handoff; the
  lead checks it, and red CI is a finding. The handoff gives no run: it
  reads "No commit, push or install from the branch" in the round 09
  decision as a stop. `git ls-remote origin 'refs/heads/b129*'` shows
  no `b129-ci`; `gh run list --branch b129-ci` shows no run. The last CI
  run (48519116923, `eede75e`) failed on Windows, and its fix
  (`tests/loop_golden.rs:1386`) was only built for Windows, not run.
  Done when 4 for stage 2 is not shown on macOS and Windows.
- Reproduce: the two commands above.
- Expected: a CI run of the handoff tree on `b129-ci`, green on all
  OS, named in the handoff with its run ID and commit.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --all -- --check` 0;
  `cargo clippy --quiet --locked --all-targets -- -D warnings` 0;
  `cargo test --quiet --locked` 0 (13 library, 13 binary, 430 CLI,
  17 golden harness); `cargo +1.89 test --quiet --locked` 0 (same
  counts); `cargo clippy --quiet --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings` 0.
- D1: `status/supervisor-next` B1 (no run), B2 (`state=stopped`), B3
  (`state=running`, `kind=one`) each have a done `designer` session;
  the expected `Next:` of all three lists `design`; B4 and B5 (active
  `kind=work` run) leave it out. Recorded (`"source": "recorded"`).
- D2: `status/document-bytes` (CRLF `decision.md`, `audit-x.md`,
  `handoff.md`; `audit-y.md` with byte `0xff`) expects
  `report x: unrecognized verdict`, `decision: unrecognized verdict`,
  `the recorded worktree tree\r does not exist` and
  `Next: … (the lead continues the round)`, and `status B1 1` keeps
  CR and `0xff`. `report/question-bytes` expects `0`, `1`, `0`. Both
  recorded.
- D3: `report/stamp-rollover` (recorded) expects `2 sessions`,
  `1450h05m`, `5m02s`. jq 1.7 probe: a leading space, `:61` and
  `: 5` are taken; `2026-1-1T1:1:1`, month 13 and hour 24 are refused;
  the Rust field rules give the same for each (code read,
  `src/loop/report.rs:25-55`). One case differs: lead-2.
- D4: `status/audit-count-json` (recorded) expects `  audits: 2 of 3`
  for B1 (number `session`, string `exit`) and B2 (objects with other
  key order, `true`, `[false]`, a later exit for the same key). The
  1.5.0 jq program (`contract_audit_count`) was read; the `line:N`
  form and the `//` rule match `or_empty` and `tostring`.
- D5: `status/unix-missing-tools` (recorded) has the four exit-2
  refusals (`blt` and `git`, `status` and `report`).
- Stage 2 hand-off: `loop/bin/loop` diff hands off `status` and
  `report`; the golden harness test passes (gates above).
- Written cases: no new one; the handoff names the four earlier ones
  with their reasons.
- `Contract notes:` IDs: the header of `blt-loop audit B129` gives
  none, so no finding for missing IDs.
- Mutants (scratch copy; `cargo build --bin blt-loop`, then
  `cargo test --test loop_golden` and `cargo test --bin blt-loop`):
  - M1 (D1) drop `sup &&` in `open_optional_next`: caught
    (`status/supervisor-next`).
  - M6 (D1) drop `&& self.run_kind() != "one"` in
    `active_supervisor_run`: caught (`status/supervisor-next`).
  - M13 (D2) `text::lines` removes a last `\r`: caught
    (`status/document-bytes`, `report/question-bytes`).
  - M17 (D2) each question file gets a `\n` before the next one:
    caught (`report/question-bytes`).
  - M14 (D3) day up to 28: caught (`report/stamp-rollover`).
  - M15 (D3) second up to 59: caught (`report/stamp-rollover`, unit
    `epoch_keeps_glibc_seconds_and_short_fields`).
  - M16 (D4) object keys sorted and not merged: caught
    (`status/audit-count-json`, unit
    `tostring_keeps_object_order_and_compacts`).
  - M18 (D5) `need` checks only `blt`: caught
    (`status/unix-missing-tools`).
- Not used here (later round): the first-round case list was checked in
  round 09; `status` and `report` change no files.

## Not verified

- Native macOS and Windows for stage 2 and the round 09 Windows path
  fix: lead-3.
- A transcript `timestamp` of `1969-12-31T23:59:59Z` (lead-2): the
  1.5.0 jq program fails; the Rust result was not probed.
