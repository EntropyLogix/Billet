# Decision: B159, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Match Git includes on paths with non-ASCII letters

- Finding: `lead-1` accepted.
- Change: For `gitdir/i:`, tell a matching path from a path that does
  not match even when the path has non-ASCII bytes. Do not load an
  include that does not match. Keep the Git-free lookup.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Done when: In the `lead-1` fixture, `remove` deletes only the main
  decision and prints the fixed last line once. The shim records no
  calls; branch notes, registries and indexes stay unchanged. A
  matching path with the same non-ASCII bytes still loads its include.

### D2 (P1) Find the main checkout with valid core settings

- Finding: `lead-2` accepted.
- Change: Do not require `core.bare` to be set in a normal checkout
  or refuse `core.worktree` that names the main checkout. Keep the
  refusal when there is no main checkout or the path is unclear. Never
  fall back to the linked checkout's registry.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Done when: Both `lead-2` cases read and remove the same main
  decision, with no Git shim call. Branch notes, registries and
  indexes stay unchanged. Keep the bare clone and `BLT_DIR` tests
  passing.

### D3 (P3) Show an open decision without a close label

- Finding: `lead-3` accepted.
- Change: Format open decision rows in plain `show` with the number,
  original date and text, without the replacement label. Keep the
  link in the notes and in history when the decision is closed.
- Where: `src/loop/navigate/views.rs`, navigator CLI tests.
- Done when: After the steps in `lead-3`, plain `show` prints
  `- 1 (DATE): Original choice`. After closing 1 again, history
  still names decision 2. Run the README gates after all changes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three findings are in the current contract. |

## Decided by the person

No new contract or scope decision was needed. No contract text changed.

## Sources

- Round 05 `audit-lead.md`: only auditor report, `lead-1` through `lead-3`.
- Round 05 `handoff.md`, round 04 `decision.md`, B159, `design.md` and
  `architecture.md`.
