# Decision: B160, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Use one setup for every test repository

- Change: Use one shared helper to turn off auto maintenance for all real temporary test repositories. Cover direct init, init with Git options, separate Git dirs, bare repos, clones, and submodules. Use the shared helper in `closer_git` in place of its separate writes. Leave the checks of Billet as they are.
- Where: `tests/cli.rs` (see `lead-1`), `tests/loop_prompts.rs`, and any other test fixture that makes a temporary Git repository.
- Done when: A check reads the local settings after setup in each creation path. In particular, the plain loop repo, linked worktree parents and bare clone, fork clones, and submodule from `lead-1` have auto maintenance off before they are used.

### D2 (P2) Catch a setting that turns maintenance on

- Change: Add a repeatable fixture check that fails when auto maintenance stays on. Do not change what the two named tests check about Billet.
- Where: The shared test setup and its checks (`lead-2`).
- Done when: The check passes with maintenance off, and the `true` mutant in `lead-2` makes it fail.

### D3 (P2) Give macOS proof for both tests

- Change: Find and record the cause of each reported failure on billet-mac. If either still fails with maintenance off, fix its own cause. Do not change the product unless the cause is in Billet.
- Where: `handoff.md` in the next round, for Done when 1 and 2 (`lead-3`).
- Done when: The handoff names the helper and shows proof of each cause. On billet-mac, the revised code passes `cargo test --locked` five times in a row and each named test alone twenty times.

### D4 (P2) Run Windows gates

- Change: Run and record the README gates on Windows for the revised code. Keep Linux gate proof for that same code.
- Where: `handoff.md` in the next round, for Done when 3 (`lead-4`).
- Done when: The handoff shows passing README gates on Linux and Windows.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All four lead findings need work. |

## Decided by the person

No change to the contract or scope was requested or approved.

## Sources

- `blt show B160`
- `handoff.md`
- `audit-lead.md`: `lead-1` through `lead-4`; no other reports were present.
