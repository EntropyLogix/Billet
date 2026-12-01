# Audit: B38, round 05 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-crew audit B38`: matches the handoff (HEAD 3e0a77f, diff 1c6291ed626e, untracked e69de29bb2d1). The code is in the main checkout `/config/workspace/Billet` on `main`, not committed; see lead-5.

Gates, run by me in the main checkout:

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets --all-features -- -D warnings`: exit 0.
- `cargo test --all-targets --all-features`: exit 0, 123 + 11 tests passed.

## Findings

### lead-1 (P2) No test protects "Without yes, do not update"

- Where: `crew/roles/dev.md:19` ("Without yes, do not update; record the decision in the handoff."), `crew/roles/lead.md:20` ("Without yes, do not update; keep the decision in `{{DECISION}}`."), `tests/cli.rs:7601-7628` and `tests/cli.rs:7837-7863`.
- Problem: Contract point 2, second sentence: without the person's yes the role does not change the description and records the decision in its document. No assertion checks this sentence in the dev or the lead prompt. The handoff (Evidence, item 2) says `tests/cli.rs:7601-7616` checks "Without yes, do not update"; no line in that range has it.
- Reproduce: in a copy of the repository, delete the sentence from `crew/roles/dev.md:19`, run `cargo test --test cli crew`: 54 passed. Same for the sentence in `crew/roles/lead.md:20`: 54 passed.
- Expected: removing either sentence makes a crew test fail.

### lead-2 (P3) No test protects "then stop" after the architect-first status

- Where: `crew/roles/dev.md:25-26`, `tests/cli.rs:7601-7628`, `tests/cli.rs:8136-8150`.
- Problem: Contract point 6: the developer ends with `blt-crew status ID`. The prompt says "`{{CREW}} status {{ID}}`, then stop", but no assertion checks "then stop".
- Reproduce: in a copy, change "`{{CREW}} status {{ID}}`, then stop. If" to "`{{CREW}} status {{ID}}`. If" in `crew/roles/dev.md`, run `cargo test --test cli crew`: 54 passed.
- Expected: the change makes a crew test fail.

### lead-3 (P3) README contract sentences without a test

- Where: `crew/README.md:306-308` and `crew/README.md:310-317`; README checks at `tests/cli.rs:7342-7356`.
- Problem: Contract points 5 and 7. These README sentences have no assertion: "The auditors of the next round audit against the description as it is then." and "the developer runs `blt unclaim ID`, then runs". The other sentences of the two paragraphs are checked.
- Reproduce: in a copy, delete the first sentence: `cargo test --test cli crew` 54 passed. Separately, change "the developer runs `blt unclaim ID`, then runs" to "the developer runs": 54 passed.
- Expected: each change makes a crew test fail.

### lead-4 (P3) No test protects the role exception in common.md

- Where: `crew/roles/common.md:27`.
- Problem: The new text "your role names the only exceptions" makes the dev rule to run `blt revise` and the dev and lead rules to run `blt update` agree with "Approving, revising ... are for people". Without it the common rules and the role text disagree. No assertion checks it.
- Reproduce: in a copy, change "people; your role names the only exceptions." to "people.", run `cargo test --test cli crew`: 54 passed.
- Expected: the change makes a crew test fail.

### lead-5 (P2) The work is not on its own branch in a linked worktree

- Where: `git worktree list`; `git log -S"contract changed with the person's approval"`.
- Problem: AGENTS.md: every issue is worked on its own branch in a linked worktree `../Billet-bN`, created from current `main`, and a commit contains only the current task. Round 05 is uncommitted in the main checkout on `main`, staged and unstaged parts mixed (`MM` on `crew/README.md`, `crew/roles/dev.md`, `crew/roles/lead.md`, `tests/cli.rs`). The linked worktree `../Billet-b38` on `b38-let-crew-roles-act-on-contract-decisions` (based on f49d7ff, behind `main`) still has older uncommitted B38 changes in 6 files. Part of B38 (the lead rule, the lead test checks) is already on `main` inside commit 5e62594 "Add optional contract audit", which is another issue's commit. `.blt/config.json` has no `crew` section, so crew uses `checkout` mode; crew did not stop this.
- Reproduce: `git status --short`, `git worktree list`, `git -C ../Billet-b38 diff --stat`, `git log --oneline -S"contract changed with the person's approval" -- crew/roles/lead.md`.
- Expected: the B38 code is on its own branch in `../Billet-b38`, created from current `main`, and the main checkout has no B38 code changes. How to get there changes git state outside the code, so the person decides it.

## Verified claims

Mutants: each run in a copy of the repository in `tmp/b38r05-lead/` with `cargo test --test cli crew` (54 tests); the copy is deleted.

| Contract point | Mutant | Result |
| --- | --- | --- |
| 1 | dev: "If the person decides a contract change in this session," to "If the contract must change," | killed (`crew_review_loop`) |
| 1 | lead: "If the person approves new contract text in this session," to "If the contract must change," | killed (`crew_review_loop`) |
| 1 | lead: drop "Run `{{BLT}} update {{ID}} --body -`" | killed (`crew_roles_act_on_the_person_s_contract_decisions`) |
| 2 | dev: "only after the person says yes" to "now" | killed (both tests) |
| 2 | dev / lead: drop "Without yes, do not update ..." | survived: lead-1 |
| 3 | lead: `--by lead` to `--by dev` | killed (`crew_review_loop`) |
| 4 | lead: drop "Change only those points," | killed (`crew_review_loop`) |
| 4 | dev: drop "keep the other points and the history" | killed (`crew_review_loop`) |
| 5 | lead: drop "Name every contract point changed by the person's decision." | killed (both tests) |
| 5 | README: drop "A lead's decision names every changed contract point." | killed (`crew_review_loop`) |
| 5 | README: drop "The auditors of the next round audit ..." | survived: lead-3 |
| 6 | crew: `first_role` prints nothing | killed (`crew_roles_act_on_the_person_s_contract_decisions`) |
| 6 | crew: ignore the ready note (`if false && [`) | killed (same) |
| 6 | crew: first `revised:` entry instead of the last (`head -n 1`) | killed (same) |
| 6 | crew: any ready note counts, also one before the revise | killed (same) |
| 6 | crew: designer waits for `contract ready:` | killed (same) |
| 6 | dev: drop `blt unclaim` | killed (both tests) |
| 6 | dev: drop the `--by dev "<role> first: ..."` note | killed (`crew_review_loop`) |
| 6 | dev: drop "then stop" | survived: lead-2 |
| 6, 7 | README: drop `blt unclaim ID` | survived: lead-3 |
| 1, 6 | common.md: drop "your role names the only exceptions" | survived: lead-4 |

Probe (temporary repository, real `blt` from this tree): approve, `blt-crew dev B1` claims; `blt revise` on the claimed issue fails with "blt: issue B1 is claimed and cannot revise", so `blt unclaim` first is needed. After unclaim, revise "architect first: big", and the dev note, `blt-crew status B1` ends with `Next: blt-crew architect B1 (the last blt revise sends it to the architect first)`, and `blt-crew architect B1` starts the architect role. `blt update --body -` keeps the history.

Handoff claims checked by reading: test start `tests/cli.rs:8114`, architect `Next:` at `:8161` and `:8167`, no-prefix reason at `:8212`, lead checks `:8222-8232`, README checks `:7342-7356`, word limits `:7320-7330`. Word counts: `crew/roles/dev.md` 349 (< 350), `crew/roles/lead.md` 246 (< 250). The `crew_status_names_the_agent_of_each_document` change only reflows the assertion to prose; the HEAD text "Do not ask the person about it, in any round." matches it.

## Not verified

- Whether the round 04 rework reason "close properly" asks for more than this round did. There is no round 04 decision. The person can confirm.
