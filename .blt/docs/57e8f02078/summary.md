# Archive: B169

## Work

Updated the `untracked` part of the handoff fingerprint to hash the target of each untracked symlink as Git stores it.

- `src/loop/fingerprint.rs`: Git still lists untracked paths with `git ls-files -z --others --exclude-standard`. When an entry is a symlink, it reads the target with `fs::read_link` and hashes the target bytes with `git hash-object --stdin`. Removed the old empty-blob fallback. The fingerprint line form and tracked file path are unchanged.
- `tests/cli.rs`: updated `fp_expected` to hash symlink targets, added a target-change check in `loop_fingerprint_warns_about_untracked_code`, and added the accept, refused `close`, restore, and completed `close` case to `loop_closer_main_rejects_changed_code_despite_a_forward_move`.

## Decisions

None.

## Rejected points

- Old handoffs with untracked symlinks change their fingerprint after upgrade: not a finding; it shows as a `Code:` change, not a wrong accept.

## Commits

fcf46474dc455747fe830d56edd7f0b81723ae5d Count the target of untracked symlinks in the fingerprint

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/57e8f02078/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/57e8f02078/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/57e8f02078/review/round-01/handoff.md'
