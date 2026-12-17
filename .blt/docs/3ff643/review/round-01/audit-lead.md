# Audit lead: B100, round 01

Code: matches the handoff (HEAD e7a54368d5bc, diff fda2190e40b3, untracked 66b598d807cb).
Other reports: none. No finding.

## Contract points

- Agy tokens read in `blt-loop report`, role and supervisor, same columns: done. `src/loop/report/transcript.rs` (`files` "agy" arm, `agy()`, `tokens_from`). Test `loop_report_reads_agy_tokens` passes.
- Real sample and fixture: `tests/fixtures/agy/transcript.jsonl` has two lines, the same shape as the handoff's real sample (input 10423, output 78, cache read 0). I did not run agy myself (see Not verified).
- `loop/README.md` names the path, the fallback and the fields: done (diff read).
- Gates: `cargo fmt --check` exit 0, `cargo clippy --locked --all-targets -D warnings` exit 0, `cargo test --locked -q --test cli loop_report` 20 passed. I did not run the full suite or `cargo +1.89` (the handoff claims them).

## Verified claims

- Mutants (in a copy under `tmp/audit-b100-lead`), each run on `loop_report_`; all caught (2 tests fail):
  cache read dropped; type filter dropped; `transcript_full.jsonl` fallback removed; output dropped; `ANTIGRAVITY_APP_DATA_DIR` ignored; model dropped.
- Probes (temporary test in the copy):
  - empty file: `n/a` in all four cells. Checked by a probe.
  - garbage first line: `n/a`. Checked by a probe.
  - bad `created_at`: `n/a` (same rule as codex). Checked by a probe.
  - no `created_at`: counted (role, no window). Checked by a probe.
  - no `PLANNER_RESPONSE` line: zeros. Checked by a probe.
  - file missing: not used here as a probe; the path is shared with claude and codex (`files` returns empty, `n/a`).
  - tool failing in the middle, parallel work, submodules, other OS, case-insensitive file system, long path, run restarted: not used here, because the change only reads a file; it writes nothing.

## Not verified

- I did not run `agy`. A transcript of a run with tool calls (many `PLANNER_RESPONSE` lines) may count `input_tokens` in another way (each line may repeat the context). Confirm with a run that uses a tool. The README text says only what the one sample shows.
- If `transcript.jsonl` exists but has no tokens while `transcript_full.jsonl` has them, only the first is read. Not reproduced with a real agy.

## Left behind

`tmp/audit-b100-lead` (copy with mutants, ignored by git): the delete was refused; a person may remove it.
