# Handoff: B21, round 01

## Summary

crew now always uses the main checkout's registry. Started in a linked
worktree, it finds the main checkout and runs every `blt` call there. The
choice was redirect, not refuse, as the person decided in the dev session.
`blt-crew dev` records the worktree and branch it was started in. Status and
the auditors compute the fingerprint in that recorded worktree and show it in
the header. Per the person's added requirement, every `blt` command in the
role instructions and role headers is rendered as `cd <Root> && blt ...`.

The code is on branch `b21-crew-worktrees` in `/config/workspace/Billet-b21`,
created from `main` at 2aa9881 and not committed. The main checkout holds B16's
uncommitted changes to `README.md`, `crew/README.md`, `crew/SKILL.md`,
`crew/install.sh` and `tests/cli.rs`. This branch also changes `README.md`,
`crew/README.md` and `tests/cli.rs`, so whichever of the two is integrated
second needs a rebase.

## Changes

- `crew/bin/crew`
  - `locate` replaces `find_root`. In a linked worktree (git dir differs from
    the common dir), Root is the main checkout from `git worktree list`, at
    the same relative path. Otherwise crew walks up as before. It then `cd`s
    to Root, so `blt show`/`claim` read the main checkout's registry.
  - It refuses for a linked worktree of a bare repository. It also refuses
    when the main checkout has no `.blt`, with `Next: cd <main> && blt init`.
    The branch's copy is never used.
  - `record_code` (dev): writes or replaces the `Worktree:` and `Branch:`
    lines just above `Fingerprint:` in the round's handoff on every
    `blt-crew dev` run. The dev header shows them, with `(was: ...)` when the
    record moved.
  - `code_place` / `code_state`: the audit and lead headers and
    `blt-crew status` print `Worktree: <path> (branch <b>)`. The fingerprint
    is computed in that worktree. A handoff without `Worktree:` falls back to
    Root. A missing worktree gives a WARNING. Status shows `Code:` only in
    `review`.
  - New placeholders `{{BLT}}` (`cd <Root> && blt`, shell-quoted) and
    `{{WORKTREE}}`. Every header `blt` command (`Read:` show/tree,
    update/add/dep add) uses `$BLT`.
- `crew/roles/*.md`: every `` `blt `` command became `` `{{BLT}} ``.
  - `common.md`: new **Registry** rule.
  - `dev.md`: write the code in the recorded worktree and rerun dev there to
    re-record. The fingerprint step is `cd {{WORKTREE}} && blt-crew fingerprint`;
    keep the `Worktree:`/`Branch:` lines.
  - `auditing.md`: read the code in the recorded worktree.
- `crew/templates/handoff.md`: fingerprint hint names the worktree.
- `crew/README.md`: new `## Worktrees` section. It covers the registry
  always being the main checkout's, the `cd ROOT && blt` rendering,
  recording, the fingerprint in the worktree, the `bN-short-slug`
  recommendation (not enforced), and how `.blt` files reach `main` (commit
  them on `main` in the main checkout after rebase + ff-only merge, and keep
  `.blt` out of branch commits). Layout entry updated.
- `README.md`: a paragraph in "Optional: blt-crew" linking to that section.
- `tests/cli.rs`: new `crew_linked_worktree` test. `crew_review_loop` now also
  checks that dev records the checkout it was started in.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Registry is always the main checkout's (crew in a worktree redirects, does not use the branch's copy) | `crew_linked_worktree`: Root line tests/cli.rs:6255, claim in main and branch copy still `open` tests/cli.rs:6281 and :6285, no round files in the worktree tests/cli.rs:6288 and :6352, audit report created in main tests/cli.rs:6343 |
| Documented in crew README and README, incl. how registry files reach `main` | `crew/README.md` section `## Worktrees`; `README.md` "Optional: blt-crew" paragraph. Docs code spans checked by `crew_shows_people_only_the_usage_forms` (passes) |
| `blt-crew dev` records branch and worktree without typing | tests/cli.rs:6259 (header), :6294 (handoff lines), :6307 and :6311 (re-recording from another checkout, single line); `crew_review_loop` tests/cli.rs:6036 (non-worktree checkout recorded) |
| status and auditors compute fingerprint in the recorded worktree and show it; unchanged code matches | tests/cli.rs:6337 (status from main and from the worktree, with uncommitted `other.txt` in main), :6342 (extra auditor), :6346 (lead) |
| Changed code is reported | tests/cli.rs:6356 (status), :6357 (auditor) |
| crew in a linked worktree: choice documented (redirect); no registry in main refuses with `Next:` | tests/cli.rs:6380; `crew/README.md` `## Worktrees` |
| Branch naming `bN-short-slug` recommended, not enforced | docs only; the test uses `b1-worktree`, and nothing in `crew/bin/crew` checks branch names (read) |
| Person's addition: every `blt` command in role instructions rendered as `cd <Root> && blt ...`, tested from a linked worktree | `only_rooted` (tests/cli.rs:6245) asserts every `blt ` in the output is preceded by `cd <main> && `, applied to dev :6280, auditor :6344, lead :6351, designer and architect :6365; explicit review/note/add/unclaim/show :6264, rework :6348, update :6362, fingerprint in the worktree :6277 |

## Checks run

In `/config/workspace/Billet-b21`:

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: finished, no warnings
- `cargo test --locked`: all pass (11 + 44 + doc tests 0), exit 0
- Manual probe (scratch repo, since deleted): crew from a worktree whose path
  contains a space quotes it in the fingerprint command. A linked worktree of
  a bare repo refuses with exit 2.

## Disputed

None.

## Unrelated problems recorded

None. Note only, not a defect: B16's uncommitted changes in the main
checkout overlap this branch's files (see Summary).

Worktree: /config/workspace/Billet-b21
Branch: b21-crew-worktrees
Fingerprint: HEAD 2aa988189875ae2b92138a1964da928898ec6478 diff 6c3ca15fd658 untracked e69de29bb2d1
