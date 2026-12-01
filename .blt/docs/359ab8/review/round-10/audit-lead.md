# Audit: B38, round 10 (lead)

## Verdict

no findings

## Code state

`Code:` matches the handoff (HEAD `3e0a77f947fc6c83727359aac275410a0dc51d2c`, diff `30784aec1a73`, untracked `e69de29bb2d1`). Audited `/config/workspace/Billet-b38` on `b38-let-crew-roles-act-on-contract-decisions`.

## Findings

None.

## Verified claims

- Round 09 D1: `tests/cli.rs:7235-7243` checks one string per rendered prompt: "show the exact replacement text for every changed point. Run `<blt> update <id> --body -` only after the person says yes." It runs for the developer at `tests/cli.rs:7614` and for the lead at `tests/cli.rs:7846`. The separate checks for the preview, the yes rule and the lead note were removed; the full lead note stays checked at `tests/cli.rs:8352-8357` and the dev first-role block at `tests/cli.rs:8152`. Both role prompts have no change against round 09 in the steps under test (`crew/roles/dev.md:15-20`, `crew/roles/lead.md:16-20`).
- M10 (developer: update and yes before the text, same word count) fails only `crew_review_loop` at `tests/cli.rs:7236`. M13 (same change in the lead prompt) fails only at `tests/cli.rs:7236`. A first M10 that added the word "Then" failed at the dev word limit (`tests/cli.rs:7336`) instead, so I reran it without extra words.
- Gates, run by me in the worktree: `cargo fmt --all -- --check`, `sh -n crew/bin/crew`, `git diff --check main`, `cargo clippy --locked --all-targets -- -D warnings` exited 0. `cargo test --locked` and `cargo +1.89 test --locked` each passed 11 library and 123 CLI tests. `TMPDIR` was a scratch directory under `/config/workspace/Billet/tmp` with an empty `.git` and `GIT_CEILING_DIRECTORIES`, so fixtures did not find the real registry.

Each mutant ran alone in a scratch copy of the worktree with `cargo test --locked --test cli crew`. The control passed 54 tests. Every mutant failed (exit 101) at the line shown.

| Mutant | Point | Change | Result |
| --- | --- | --- | --- |
| M1 | 1 | Developer: "If a contract change is needed" instead of the person's decision in this session | Fails at `tests/cli.rs:7622` |
| M25 | 1 | Lead: "If new contract text is needed" instead of the person's approval in this session | Fails at `tests/cli.rs:7855` |
| M2 | 2 | Lead: update "when you are sure" instead of after yes | Fails at `tests/cli.rs:7236` |
| M10 | 2, D1 | Developer: update and yes before showing the text | Fails at `tests/cli.rs:7236` |
| M13 | 2, D1 | Lead: update and yes before showing the text | Fails at `tests/cli.rs:7236` |
| M14 | 2 | Developer: show a short summary instead of the exact text | Fails at `tests/cli.rs:7236` |
| M16 | 2 | Developer: drop "Without yes, do not update" | Fails at `tests/cli.rs:7622` |
| M15 | 2 | Lead: drop "Without yes, do not update" | Fails at `tests/cli.rs:7851` |
| M3 | 3 | Developer: note text "contract changed" only | Fails at `tests/cli.rs:7627` |
| M17 | 3 | Lead: note `--by dev` instead of `--by lead` | Fails at `tests/cli.rs:8357` |
| M4 | 4 | Developer: rewrite the other points | Fails at `tests/cli.rs:7622` |
| M18 | 4 | Lead: rewrite the description | Fails at `tests/cli.rs:7847` |
| M5 | 5 | Lead: drop "Name every contract point changed" | Fails at `tests/cli.rs:7842,8352` |
| M19 | 5, 7 | README: drop "The auditors of the next round audit against the description as it is then" | Fails at `tests/cli.rs:7364` |
| M6 | 6 | Developer: revise reason without "<role> first:" | Fails at `tests/cli.rs:8152` |
| M23 | 6 | Developer: drop "then stop" | Fails at `tests/cli.rs:8152` |
| M20 | 6 | crew: no designer-first case | Fails at `tests/cli.rs:8127` |
| M21 | 6 | crew: `Next:` ignores the first role | Fails at `tests/cli.rs:8127` |
| M22 | 6 | `blt revise`: note count one too high | Fails at `tests/cli.rs:8281` |
| M24 | 7 | README: drop "changes only those points" | Fails at `tests/cli.rs:7364` |

## Not verified

The audit checked rendered prompts and commands in test registries. It did not run a live session with a person and an agent. Points 1, 3, 4 and 5 were checked with real `blt update` and `blt note` in round 09; the product code under them has not changed since, so I did not repeat that probe.
