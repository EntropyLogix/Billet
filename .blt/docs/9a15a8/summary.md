# Archive: B50

## Work

blt-crew was renamed to blt-loop, because "crew" made people think of agents that talk to each other, while one role runs at a time. The directory is `loop/`, the script `loop/bin/loop`, and the skill and command `blt-loop` (with its install paths for Claude Code, Codex, Devin and both Antigravity variants). The `"crew"` key in `.blt/config.json` became `"loop"`, and the user file `blt/crew.json` became `blt/loop.json`. All texts, refusals, `Next:` lines, docs and tests use the new name. Subcommand names did not change.

## Decisions

- No aliases, no migration and no backward compatibility: old installs and an old `"crew"` key are removed by hand.

## Rejected points

None.

## Commits

1651e85 Rename blt-crew to blt-loop

## Full documents

Full documents commit: 0bcef13bae29e70a3f4623d110d9d805542014c4
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/9a15a8/review/round-01/audit-lead.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/9a15a8/review/round-01/decision.md'
git show '0bcef13bae29e70a3f4623d110d9d805542014c4:.blt/docs/9a15a8/review/round-01/handoff.md'
