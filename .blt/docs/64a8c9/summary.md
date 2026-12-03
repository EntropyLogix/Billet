# Archive: B4

## Work

Issues got a short handle `<prefix><number>` (for example `B494`) for people and agents, and a random six-digit hex key for files, links and documents directories. `add` gives the next number under the lock; subtasks use the handle of their root plus a dotted part. The prefix is set in `.jig/config.json` (default `B`, set by `jig init --prefix`) and checked by `check`. All output shows handles; JSON `id` is the handle and JSON adds `key`. Commands take a handle in any case, a bare number, or a key; an ambiguous handle is refused. A duplicate number is warned by `list`, `ready` and `tree`, reported by `check`, and fixed with `jig update HANDLE --number N`. The old `B440` and `B-xxxxxx` forms were removed; the migrator gives keys and keeps old numbers.

## Decisions

- Default prefix `B`: the person confirmed it, as in EntropyFX.
- No old ID formats: registries are made again or fixed by hand, to keep one form.
- Tag `v1.0.0` was removed and set again on the commit that finished this issue.
- The person accepted the work after a full check of their own.

## Rejected points

None.

## Commits

e5675ca Number issues with a configurable prefix

## Full documents

Full documents commit: aaf6df33d10f1bfab651f2a9736ae06dce84a7a3
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/64a8c9/architecture.md'
