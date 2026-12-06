# Audit: B98, round 04 (2)

## Verdict

no findings

## Code state

`blt-loop audit B98 --extra 2` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 9559cdf43aad untracked e69de29bb2d1)`, at the start and again at the end of this audit. Code read in `/config/workspace/Billet-b98`. Mutants and probes ran in a copy in the main checkout's `tmp/` (ignored), now deleted.

## Findings

None.

## Verified claims

Gates (run in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: exit 0.
- `cargo test`: 13 and 240 passed, 0 failed.

Previous decision (`round-03/decision.md`):

- D1: done. `tests/cli.rs:21830-21836` checks that no line has `dev` then `02` as its first two words. Mutant (copy with its own `target/`): drop the running-session filter at `loop/bin/loop:4038` (`select((rkey) as $k ...) | not`). The test failed at `tests/cli.rs:21824` (header). With the header assertion also turned off, it failed at `tests/cli.rs:21832`, and the output had the line `dev    02            1  claude  claude-sonnet-5-5  high      30s ...`. So the row assertion alone catches the row.
- D2: done. `loop/bin/loop:4164` is `grep -h -m 1 '^{'`. `tests/cli.rs:21800-21801` (`"preamble\n{...}\n"`, no spaces) gives `1 2 3 4`; `tests/cli.rs:21802-21803` (`"  {...}\n"`) gives `n/a` x4. Mutant `'^[[:space:]]*{'`: test failed at `tests/cli.rs:21803`. `git diff` shows that `loop/README.md` `### Report` still has "first line that starts with `{`", which the code now follows.
- D3: done. `tests/cli.rs:21804-21809` (`reportsubfirstbrace`, `"{broken\n{...}\n"`) gives `n/a` x4. Mutant with `-m 1` removed: test failed at `tests/cli.rs:21809`.
- CA1: no change in this round; it was checked in round 01.

Past the handoff (probes):

- Real run: from the main checkout, the branch's `loop/bin/loop report B98` ran on the real `sessions.jsonl` and `~/.claude` transcripts. Exit 0, in 0.5 s. `git status` of the main checkout did not change. Its output: 13 role rows and `Total`; `waiting n/a, other n/a` (old lines with no `part_started`, as the contract says); `1 session still running` (this audit); no supervisor row (the run started before the change); `questions to the person: 4` (the same as `grep -c '^## Question'` on the three question files: 1+2+1); `sessions failed or started again: 2 (dev 01 failed, dev 01 started again)` (the same as the dev 01 lines: exit `1`, then exit `0`); `round 04: no decision`; `commit: none`.
- Real Claude tokens: an independent jq sum of `usage` once per `message.id` for `dev 04` (`ba03e19f…`) gave 32 / 6426 / 373893 / 32945, and for `lead 03` (`ba5b5289…`) gave 38 / 10422 / 589284 / 38467. The report printed `32  6.4k  373.9k  32.9k` and `38  10.4k  589.3k  38.5k`. In the real transcripts I checked, one message ID always had the same `output_tokens`.
- Real Codex rollout: `report_cells` with `report_codex_program` (lines 4075-4124, taken from the script) ran on the newest file in `~/.codex/sessions`, with 203 `token_usage_record` lines. It gave `693960 52920 59735040 0 gpt-6.2-sol xhigh`. The last `token_count` total of the same file is input 60429000 less cached 59735040 = 693960, output 52920, cached 59735040, write 0. The values are the same.
- The first-line rule on real files: none of the 560 `*.jsonl` files under `~/.claude/projects` is empty or has a first character other than `{`. So the `'^{'` check gives no false `n/a` on them.
- Text: `git diff` adds no comments in `loop/bin/loop` or `tests/cli.rs`. The `usage()` line is at `loop/bin/loop:58`.

Mutants: D1, D2 and D3 (all three caught, see above). There are no other changes in round 04 (`report_tokens` grep, tests). README is not changed, so it needs no mutant.

## Not verified

- A supervisor row from a real `work` run with this branch: no real run has recorded a `supervisor` line yet (the real B98 run started before the change). A real `blt-loop work` run made with this branch, then `blt-loop report`, would confirm it.
- A real Codex session through the full `report` command: no `sessions.jsonl` in the registry has a `codex` session. I checked only the token program on a real rollout, not the file lookup under `CODEX_HOME`. The fixture tests cover the lookup.
