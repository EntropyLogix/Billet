# Audit: B101, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff (HEAD e7a5436, diff 680153a1c4ce, untracked a25dc408328d). Other reports: none.

## Findings

None.

## Verified claims

- Devin tokens in the report: `src/loop/report/transcript.rs` `devin()` and `tokens_from` read `transcripts/SESSION.json` and `agent_logs/devin-SESSION.json`. Tests `loop_report_reads_devin_tokens_from_a_real_sample`, `..._cache_tokens_inside_the_supervisor_window`, `..._transcript_states` pass (run).
- Fixtures: `tests/fixtures/devin-sample.json` has the real shape (ATIF-v1.7, `metrics`, `final_metrics` 14651/51), checked by reading.
- README `loop/README.md`: Devin paragraph present, B101 text removed; agrees with the code.
- Gates: `cargo fmt --check` 0, `cargo clippy --locked --all-targets -D warnings` 0, `cargo test --locked` all pass (14+61+651+23, 1 ignored). I did not run the `+1.89` toolchain (not used here, the handoff claim is not checked).
- Contract notes: handoff says none; none are missing.

## Mutants (copy in a temporary directory)

| Mutant | Result |
| --- | --- |
| input keeps cache write (`p - cached`) | caught by cli test |
| cache write fixed to 0 | caught by cli test |
| cache read fixed to 0 | caught by cli test |
| output dropped | caught (2 cli tests) |
| supervisor window ignored | caught by cli test |
| path `devin/cli` changed | caught (3 tests) |
| `transcripts/` dir not read | caught (3 tests) |
| duplicate `step_id` counted twice | not caught by cli tests; caught by the unit test `devin_steps_count_once_and_keep_cache_fields` |

Points about text (README) need no mutant.

## First-round cases

- files missing / invalid / empty: checked by tests `..._transcript_states` (`n/a`, `n/a`, `0`).
- not made by the tool: `steps` not an array gives `None` (unit test).
- tool failing in the middle of a change: not used here, the report only reads files.
- parallel work: not used here, read only; Devin writes its transcript while a session runs, so a read may see a partial file; invalid JSON gives `n/a`.
- repository (submodules, renames, long history): not used here, the code reads files under `XDG_DATA_HOME`, not the repository.
- system (OS, git, case): not used here; `XDG_DATA_HOME` or `~/.local/share` is the only path rule (the same as Devin on Linux; other OS not checked).
- run started again: not used here; the same session file is read again, step ids count once.

## Not verified

- Where blt-loop gets the Devin session id (`sid`) for a real run: in this branch `worker.rs` and `own_agent()` have no `devin`, so no real session has a Devin `sid` yet. B83 (in review) adds Devin sessions; confirm after B83 lands that the `sid` it records is the id in the file names. Tests here give `sid` by hand.
- `prompt_tokens` less than `cached_tokens` plus cache write would give a negative input; real data never did (handoff, 26 steps). Not made by a probe.
- The branch is based on e7a5436; main has moved (B100 changed `transcript.rs`, `tests/cli.rs`, `loop/README.md`). `git rebase main` will likely conflict in these files.
