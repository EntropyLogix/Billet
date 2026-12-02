# Handoff: B68, round 01

## Summary

The supervisor now decides on the contract audit in its preparation note and
runs it after the designer and the architect, before the developer.
`blt-loop session start ID audit` starts the contract auditor on an open
issue (or one claimed by the designer, the architect or the contract
auditor) with the `audit.lead` entry of the profile, and the lead in review,
as before. `status` and `dev` show the contract audit decision of the
preparation note; `status` shows the agent, model and effort next to
`contract-audit.md`.

## Changes

- `loop/roles/supervisor.md`: the preparation note gets
  `contract audit <needed|not needed>` and the rule when it is needed; new
  step 2 **Contract audit** (after designer and architect, before the
  developer; `no findings` → developer; `changes needed` → the role that
  `Next:` names, then the contract audit again; the second `changes needed`
  in a row → show findings and ask the person; contract audits do not count
  toward `--rounds`). Later steps are renumbered (developer 3, auditors 4,
  rework 5 now goes to step 3, closer 6).
- `loop/bin/loop`, `session_start` (`loop/bin/loop:2694`):
  - `audit` without `--extra` on `proposed`, `open`, or `claimed` by
    designer / architect / contract-auditor goes through `contract_gate
    "contract auditor"` (same refusals as `blt-loop audit ID` by hand) and
    starts the session key `contract-audit` with the call `audit ID`, round
    `ROUNDS` (`00` before the first review). Claimed by another holder:
    refusal "is claimed: complete the developer handoff before audit."
    (same text as `role_lead`). `--extra N` outside review: refusal "an
    extra auditor works on an issue in review." In `review`: lead or extra
    auditor, unchanged.
  - The contract auditor takes its agent, model and effort from the `lead`
    row of the roles file (the `audit.lead` profile entry); no new loop-file
    key.
  - Repeat rule: a session `ROUND-KEY` that already exists is still refused,
    except for `designer`, `architect` and `contract-audit` when the last
    session of that round is of another role. This lets the contract audit
    run again after the designer or architect (and those run again after a
    `changes needed`), but still blocks starting the same role twice in a
    row (for example after the supervisor reattaches).
- `loop/bin/loop`: new `prepared_audit` (`loop/bin/loop:847`) reads the
  decision part of the preparation note (text before the reason):
  `needed`, `not needed`, or `not decided` (older notes).
  - `blt-loop dev ID` prints `Contract audit: <decision> (supervisor NOTE)`
    when there is a preparation note (`loop/bin/loop:802`).
  - `blt-loop status ID` prints `Contract audit: <decision>` after the
    `Preparation:` line (`loop/bin/loop:2250`), and the
    `Contract audit: DOCS/contract-audit.md` line now ends with
    `[agent, model, effort]` or `[by hand]` (`loop/bin/loop:2276`).
  - `made_by` matches any round when no round is given (`loop/bin/loop:3145`).
- `sessions.jsonl`: no code change was needed; `record_session` writes the
  line with `role: contract-audit` for the new session.
- `loop/README.md`: the `all` row of the loop table (printed by `flow`) says
  the supervisor runs step 0d when the designer or architect writes the
  contract of large or risky work; the Supervisor section describes the
  decision, the contract audit, its repeat and stop rule, the new
  `session start ID audit` cases and the `contract-audit.md` status mark.
- `tests/cli.rs`: two new tests; two existing assertions changed for the new
  texts (`tests/cli.rs:7721` flow row, `tests/cli.rs:8004` `[by hand]` mark).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Preparation note has `contract audit <needed\|not needed>` and the rule | `tests/cli.rs:11178` `loop_session_starts_the_contract_auditor`: supervisor prose contains `contract audit <needed\|not needed>: <reason>"`. |
| Contract audit runs after designer/architect, before developer; developer only after `no findings` | Supervisor text, step 2 (`loop/roles/supervisor.md:41`); prose checked at `tests/cli.rs:11187` (`session start ID audit`). Code: `role_dev` still refuses while the contract auditor holds the claim (kept after `changes needed`), unchanged and covered by `loop_review_loop`. The supervisor's own behavior in a real `work` run: not verified (needs a live agent run). |
| `changes needed`: run the named role, then the contract audit again; ask after the second in a row | Text in `loop/roles/supervisor.md` step 2; prose assertion `tests/cli.rs:11188`. Script support: `tests/cli.rs:11235`–`11240` (contract audit starts again after a designer session). Live supervisor behavior: not verified. |
| Contract audits do not count toward `--rounds` | Text `tests/cli.rs:11190`. Code: the limit uses `ROUNDS - base` (`run_rounds`); the contract audit session does not change `ROUNDS`. |
| `session start ID audit` starts the contract auditor on an open issue | `tests/cli.rs:11201`: `Started: 00-contract-audit (claude, opus, max), process group `; `tests/cli.rs:11210`: agent call ends with `/blt-loop audit ID`. |
| … and on an issue claimed by the contract auditor (and after the designer) | `tests/cli.rs:11221` assignee `contract-auditor`, then designer session (`11235`), then `tests/cli.rs:11238` `Started: 00-contract-audit`. |
| … and the lead in review | `tests/cli.rs:11259`: `Started: 01-lead (claude, opus, max)`. |
| Refusals: `--extra` outside review, claimed by dev, proposed, repeat | `tests/cli.rs:11197`, `11254`, `11271`, `11217` and `11246`. |
| Contract auditor uses `audit.lead` | `tests/cli.rs:11201`: profile `lone` has lead `claude, opus, max`, and no `contract-audit` row exists in the roles file. |
| Line in `sessions.jsonl` | `tests/cli.rs:11231`: `role` = `contract-audit`, `round` = `00`, `model` = `opus`. |
| `status` shows agent, model, effort next to `contract-audit.md` | `tests/cli.rs:11225`: `Contract audit: DOCS/contract-audit.md [claude, opus, max]`; by hand: `tests/cli.rs:8004` `[by hand]`. |
| `dev` and `status` show the contract audit decision | `tests/cli.rs:11277` `loop_shows_the_contract_audit_decision`: `needed`, `not needed` (with "contract audit needed" in the reason), `not decided` (old note) in both `status` (`11297`) and `dev` (`11302`). |
| Docs: Supervisor part and `flow` text | `loop/README.md` diff; `flow` row asserted at `tests/cli.rs:7721`. |
| Gates | See Checks run. |

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --lib --test cli`: exit 0 (lib 11 passed, cli 166 passed).
- `cargo +1.89 test --locked`: exit 0 (11 and 166 passed).

## Disputed

- The contract says to run "what the `Next:` line names (the designer or
  the architect)". With the contract auditor holding the claim after
  `changes needed`, `Next:` names both (`blt-loop designer ID, blt-loop
  architect ID, or change the contract by hand ...`), and this is unchanged.
  The supervisor text says: if it names both, run again the ones that ran,
  designer first. I did not change `next_step`, as the contract does not
  ask for it.
- To run the designer, architect and contract audit again in the same
  round, `session start` now allows a second session of these roles when
  the last session of the round is of another role. The contract does not
  name this rule; without it the second contract audit is refused
  ("already exists").

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b68
Branch: b68-let-the-supervisor-run-the-contract-audit
Fingerprint: HEAD 8d654dc2919d3bc49ba72813ac3263c24c5f9c7e diff ea3fdb188a19 untracked e69de29bb2d1
