# Archive: B218

## Work

Updated `loop/install.sh` so installing from a checkout only accepts a `blt-loop` built from that checkout path. It checks the internal `__source` output of `blt-loop` (`src/loop/main.rs`) against the checkout root, ignores older pairs of the same version, and refuses while naming the found `blt-loop` with a `Next:` line when none matches. Updated `loop/README.md` and `README.md` to match. Added tests for an older pair reporting another `__source` and for a release-style build differing from an existing `target/debug` artifact. In round 02, dropped the round 01 byte comparison against `target/` so the `__source` path is the only proof of origin.

## Decisions

None.

## Rejected points

None.

## Commits

5d72365 Refuse to install an old blt-loop from a checkout

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4518ecce45/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4518ecce45/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4518ecce45/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4518ecce45/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4518ecce45/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4518ecce45/review/round-02/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4518ecce45/sessions.jsonl'
