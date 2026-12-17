# Handoff: B101, round 01

## Summary

`blt-loop report` now reads Devin token counts for role and supervisor sessions from Devin's ATIF transcripts. A real `devin --export` run in an empty temporary directory produced the sample fixture.

## Changes

- `src/loop/report/transcript.rs`: read Devin transcripts from `${XDG_DATA_HOME:-~/.local/share}/devin/cli/transcripts/SESSION.json` and `.../agent_logs/devin-SESSION.json`. Count each `step_id` once. Map `prompt_tokens` less `cached_tokens` and `extra.cache_creation_input_tokens` to Input, `completion_tokens` to Output, `cached_tokens` to Cache read, `extra.cache_creation_input_tokens` to Cache write, and `model_name` to Model. Supervisor windows filter steps by `timestamp`.
- `loop/README.md`: describe Devin's token files, fields and mapping.
- `tests/cli.rs`: add report tests for the real sample fixture (role and supervisor), cache fields inside a supervisor window (both transcript locations), and missing, invalid and empty transcripts; set a test `XDG_DATA_HOME`.
- `tests/fixtures/devin-sample.json`: trimmed from the real sample run: kept `schema_version`, `session_id`, `agent`, answer and user steps, and `final_metrics`; removed tool definitions and other steps.
- `tests/fixtures/devin-cache.json`: trimmed from real `~/.local/share/devin/cli/transcripts/wheat-planet.json` steps 32, 33 and 34, with exact timestamps, `model_name`, `metrics` and `generation_model`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Where Devin gives token counts, with a real short run in an empty temporary directory | In an empty `/config/workspace/Billet-b101/tmp/devin-export`, ran `devin --respect-workspace-trust false --model swe-2-1-medium --export -p "Reply with exactly the single word: ok"`: exit 0, stdout `ok`, stderr `Conversation exported: ~/.local/share/devin/cli/agent_logs/devin-available-appendix.json`. The export has `steps[].metrics` and `final_metrics`: `total_prompt_tokens` 14651, `total_completion_tokens` 51, `total_cached_tokens` 0, `total_steps` 11; step 11 has `model_name` `swe-2-1-medium`, `metrics` `prompt_tokens` 14651, `completion_tokens` 51. Existing `~/.local/share/devin/cli/transcripts/wheat-planet.json` has 26 answer steps whose sums equal `final_metrics` (2059225 / 15372 / 1939365) and `prompt_tokens - cached_tokens - cache_creation_input_tokens` is 3 on every step, confirming the cache mapping. `--verbosity 3` printed no token counts on stdout or stderr. |
| Tokens in `blt-loop report` for a Devin role and supervisor | `tests/cli.rs:32816` (`loop_report_reads_devin_tokens_from_a_real_sample`) uses `tests/fixtures/devin-sample.json`; asserts role row `dev` and `supervisor` row both show `devin`, model `swe-2-1-medium`, `14.7k`, `51`, `0`, `0`, with supervisor effort `n/a`. `tests/cli.rs:32856` (`loop_report_reads_devin_cache_tokens_inside_the_supervisor_window`) uses `tests/fixtures/devin-cache.json` from both `transcripts/` and `agent_logs/`; asserts role cells `9 293 30.2k 17.0k` and supervisor cells `6 89 14.6k 15.5k` (step after the run window excluded), model `gpt-6-2-sol-high`, effort `n/a`. |
| Transcript failures are `n/a` or `0` | `tests/cli.rs:32929` (`loop_report_shows_devin_transcript_states`): missing file and invalid JSON give `n/a` x4; valid JSON with `steps: []` gives `0` x4. `src/loop/report/transcript.rs:564` unit test checks duplicate `step_id` counted once, cache field mapping and invalid `steps` shape. |
| `loop/README.md` says where Devin keeps them | `loop/README.md:388-395` names both files, fields, four-count mapping, `model_name`, and `XDG_DATA_HOME`. |
| Test with a fixture from the real sample | `tests/cli.rs:32816` uses `tests/fixtures/devin-sample.json`, trimmed from the real export above; `tests/cli.rs:32856` uses the real `wheat-planet` excerpt. |
| Gates from the README | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` all exited 0. |

## Contract notes

None.

## Checks run

In `/config/workspace/Billet-b101`:
- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 61 + 651 + 23 = 749 passed, 0 failed, 1 ignored)
- `cargo +1.89 test --locked --quiet`: exit 0 (14 + 61 + 651 + 23 = 749 passed, 0 failed, 1 ignored)
- `blt-loop fingerprint`: exit 0; `stderr` gave the expected warnings for the two new untracked fixture files
- `tmp/` probes and scratch files deleted.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b101
Branch: b101-count-devin-tokens-in-blt-loop-report
Fingerprint: HEAD e7a54368d5bc0bb0763138cce011f72e278e7a03 diff 680153a1c4ce untracked a25dc408328d
Change: bf37beea87ee1eab51dd4e42f2e34f794ac05a52
Change base: e7a54368d5bc0bb0763138cce011f72e278e7a03
Change tree: 34ca584e15c32ac15c753002a1fab6041ece3427
