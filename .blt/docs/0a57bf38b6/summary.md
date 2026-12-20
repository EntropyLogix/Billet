# Archive: B170

## Work

Added the optional `navigator.model` setting to the loop file and a start model check to the navigator role.

- `src/loop/config.rs`: accepts `navigator.model` as non-empty text without control characters, adds `LoopFile::navigator_model`, and prints `Navigator model: MODEL` in `blt-loop config` when set.
- `src/loop/navigate.rs`: prints `Model: MODEL` in start output when set.
- `loop/roles/navigator.md`: adds the model check as step 1 (compare models, warn on the first line on mismatch, wait for yes in words, record it in notes) and renumbers the other steps.
- `loop/roles/config.md` and `loop/README.md` (`## Navigator`): document the setting and the rule.
- `src/loop/config.rs` tests, `tests/cli.rs`, and snapshots cover start with and without the setting, config output, notes next to the model, and invalid values with other loop file problems.

## Decisions

None.

## Rejected points

None.

## Commits

a865a3862831eccaef2d4b92eab3c56ad55a4a44 Check the navigator model at start

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/0a57bf38b6/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/0a57bf38b6/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/0a57bf38b6/review/round-01/handoff.md'
