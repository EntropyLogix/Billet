# Audit: B182, round 01 (lead)

## Verdict

changes needed

## Code state

Code matches the handoff (HEAD c478f220f563, diff 018894cd6bfd, untracked 59fdcdff80e6). No other auditor reports; only the lead audit.

## Findings

### lead-1 (P2) Archive-time collection has no test

- Kind: normal use
- Where: `src/loop/archive.rs:724` (`crate::stats::sync_issue(&issue)` in `finish_apply`)
- Problem: the call is the only thing that keeps the records of rounds that no session worker and no `stats` run has seen (rounds started by hand, closed, then archived). No test needs it.
- Reproduce: mutant in a copy: delete that line, run `cargo test --locked --test cli loop_stats_keep`. Result: `1 passed`. The mutant lives, because the cruise test already wrote the records through the session worker.
- Expected: a test with a role started by hand (no `stats` call, no session), then `archive` and `archive --finish`; the record must be in `.blt/stats.jsonl` and `stats --by agent` must show `by hand`. It fails with the line removed.

### lead-2 (P3) A rewrite of `.blt/stats.jsonl` drops lines it cannot parse and unknown fields

- Kind: forced failure
- Where: `src/loop/stats.rs:356` (`read_records`), `src/loop/stats.rs:377` (`write_records`)
- Problem: the file is read into records and written again whole. Any line that is not a JSON record, and any extra field, is lost at the next change of a record. The file is committed and shared by merges, so a merge mark or a record made by a newer blt-loop is silently deleted.
- Reproduce: in a temp repo: `blt-loop dev B1`, `blt-loop stats`; append `garbage line` and `{"issue":"B9","round":1,"role":"dev","agent":"x","extra":1}` to `.blt/stats.jsonl`; `blt-loop stats` (file kept as it was, no change); add issue B2, `blt-loop dev B2`, `blt-loop stats`. Result: the `garbage line` is gone, and the `B9` line has no `extra` field.
- Expected: lines that are not read are kept as they are, or the command refuses and says why.

### lead-3 (P3) `blt-loop stats` changes the repository

- Kind: normal use
- Where: `src/loop/stats.rs:1026` (`sync_all` before the read)
- Problem: a read command writes `.blt/stats.jsonl`. After `blt-loop stats` in a clean checkout, `git status` shows the new file. It is in the README, but the contract (point 3) names `stats` as a sum command. By-hand rounds only become records when someone runs `stats` or `archive`.
- Reproduce: temp repo, `blt-loop dev B1`, `blt-loop stats`, `git status --short` shows `?? .blt/stats.jsonl`.
- Expected: the person decides: keep (then say in the contract that `stats` collects) or make `stats` read only.

## Verified claims

- Gates: `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked`: 14 + 60 + 606 (1 ignored) + 23 passed, 0 failed. Run by the lead.
- Point 1 (record fields, agent and model from sessions): read `collect_records`/`collect_record`; test `tests/cli.rs:13049` (two agents, codex and claude, models and `changes` asserted). Mutant: not made for model fields; evidence is the test assert lines 13096-13106, read.
- Point 2 (file kept by archive, committed): `archive.rs` keeps only `summary.md`; the archive commit adds `stats.jsonl` (`archive.rs:1679`), the closer commit adds it (`close.rs:1088`). Mutant for the archive collection: lived (lead-1).
- Point 3 (`stats --by`, `--json`): ran `blt-loop stats` in a temp repo; plain and JSON are covered by `tests/cli.rs:13049` and `:13130`. Wrong `--by`, repeated `--json`: refused with usage in code (`stats.rs:998-1013`), no test; read only.
- Point 4 (setting off): mutant: `stats_on` made to never return off (`!= Some("never")`) in a copy; `loop_stats_off_writes_no_record_and_says_off` failed at `tests/cli.rs:13169`. Caught.
- Point 5 (role texts): read `loop/roles/navigator.md:110` and `loop/roles/config.md:71,98`; test at `tests/cli.rs:13187`. Basic English: read, no problem found; no mutant (text).
- Test "role started by hand shows `by hand`": ran by `cargo test`, assert lines 13148-13152 read. Note: this test uses `stats` itself to write the record (see lead-3).

First-round cases:
- files missing / not made by the tool / empty: checked by a probe (empty registry: `stats` prints the Total row only; no file made). Garbage lines: checked by a probe, lead-2.
- tool failing in the middle: `write_records` uses `billet::store::atomic_write` under `billet::store::lock` (code read); a forced kill was not used here, because the write is one atomic rename.
- parallel work: lock held around read-merge-write (`stats.rs:677`, `:750`); no concurrent probe made, see Not verified.
- the repository (submodules, renames, long histories): not used here, because the stats file is one flat file in the registry and the code reads no git history.
- the system (OS, git version, case-insensitive file system, long paths): not used here, because the code uses only file times and no path names beyond the registry; it was run on Linux only.
- a run started again or stopped in the middle: checked by a probe: running `stats` again changes nothing (file bytes equal, `merge_records` returns false); `session stop` calls the sync (`session.rs:1449`, read).

## Not verified

- Two blt-loop sessions ending together on two issues: the lock is in the code, but no run with parallel sessions was made. A parallel run with two `blt-loop stats` commands would confirm.
- `BLT_DIR` set to a registry outside the project: `sync_all` reads documents from `root/.blt/docs` (`stats.rs:736`), while `sync_loaded` uses `docs` from the issue. A run with `BLT_DIR` outside the root would confirm that both agree.
- Time values of by-hand records come from file times and history lines (`round_times`); a file copied or restored with new times gives wrong times. A run after a `git checkout` of the documents would confirm.
