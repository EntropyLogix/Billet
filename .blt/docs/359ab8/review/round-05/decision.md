# Decision: B38, round 05

## Verdict

changes needed

## Changes

### D1 (P2) Move the B38 code to its own branch in ../Billet-b38

- Change: Put the B38 code on branch `b38-let-crew-roles-act-on-contract-decisions` in the linked worktree `/config/workspace/Billet-b38`, based on the current `main` (3e0a77f or later). That branch has no commits of its own; drop its old uncommitted changes (the person said yes to this). Bring there the round 05 code changes from the main checkout: `crew/README.md`, `crew/bin/crew`, `crew/roles/common.md`, `crew/roles/dev.md`, `tests/cli.rs` (`crew/roles/lead.md` has no change against `main`). Then remove these code changes from the main checkout, staged and unstaged, so `git -C /config/workspace/Billet diff HEAD -- crew tests` is empty. Do not touch `.blt/` in the main checkout: the registry stays there. Do not change commit 5e62594. Do not commit unless the person asks.
- Where: `/config/workspace/Billet` and `/config/workspace/Billet-b38`.
- Done when: `git worktree list` shows `../Billet-b38` on the b38 branch at the current `main`; its `git diff main --stat` lists only B38 files; the main checkout has no changes in `crew/` or `tests/`; `blt-crew dev B38` is started in `/config/workspace/Billet-b38`, so the round 06 handoff records `Worktree: /config/workspace/Billet-b38` and that branch; all gates pass there.

### D2 (P2) Test the "Without yes, do not update" rule for dev and lead

- Change: Add assertions that the dev prompt has "Without yes, do not update; record the decision in the handoff" and the lead prompt has "Without yes, do not update; keep the decision in" (contract point 2, second sentence). Fix the handoff evidence for item 2 to name the real lines.
- Where: `tests/cli.rs`, the dev checks near `:7601-7628` and the lead checks near `:7837-7863`.
- Done when: a mutant that deletes the sentence from `crew/roles/dev.md:19` fails `cargo test --test cli crew`, and so does a mutant that deletes it from `crew/roles/lead.md:20`.

### D3 (P3) Test "then stop" after the architect-first status

- Change: Assert that the dev prompt ends the architect or designer first steps with `blt-crew status {id}`, then stop (contract point 6).
- Where: `tests/cli.rs`, dev checks near `:7601-7628` or `:8136-8150`.
- Done when: a mutant that changes "`{{CREW}} status {{ID}}`, then stop. If" to "`{{CREW}} status {{ID}}`. If" in `crew/roles/dev.md` fails `cargo test --test cli crew`.

### D4 (P3) Test the untested README contract sentences

- Change: Add to the README checks: "The auditors of the next round audit against the description as it is then" (contract point 5) and "the developer runs `blt unclaim ID`, then runs `blt revise ID --reason \"<role> first: <one line>\"`" (contract point 6).
- Where: `tests/cli.rs:7342-7356`.
- Done when: a mutant that deletes either sentence part from `crew/README.md` fails `cargo test --test cli crew`.

### D5 (P3) Test the role exception in common.md

- Change: Assert that the common rules say approving, revising, closing, reopening and releasing are for people and that the role names the only exceptions.
- Where: `tests/cli.rs`, in a test that reads a dev or lead prompt.
- Done when: a mutant that changes "people; your role names the only exceptions." to "people." in `crew/roles/common.md` fails `cargo test --test cli crew`.

## Rejected points

| Point | Reason |
| --- | --- |

None.

## Decided by the person

- lead-5: the person chose to move the B38 code to its own branch in `../Billet-b38`, based on current `main`, and to drop the old uncommitted changes there (D1). Commit 5e62594 stays as it is.
- No contract point was changed. The contract in `blt show B38` stays as it is.

## Sources

- Contract: `cd /config/workspace/Billet && blt show B38`.
- `.blt/docs/359ab8/review/round-05/handoff.md`.
- `.blt/docs/359ab8/review/round-05/audit-lead.md` (lead-1 to lead-5, mutants and probe). No other auditor reports in this round.
- Gates run by the lead: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features` (all exit 0).
