# Handoff: B198, round 01

## Summary

Read the agent texts changed since v1.5.2 and rewrote those that had two meanings, said a thing twice or broke the naming. Text changes only; most changed texts were already fine and stay.
Architect not asked: the contract is a clear text sweep with nothing to design.

## Changes

Role texts (`loop/roles/`):

| File | Was -> now | Why |
| --- | --- | --- |
| List of changed texts is in the issue documents | section Changes above |
| No behavior change, only text in tests | `git diff` of tests: cli.rs expected strings, snapshots, usage.json; `cargo test --locked` exit 0 |
| Gates pass | section Checks run |
| Changed texts were found | string literals of `src/` not present in v1.5.2, test modules skipped (throwaway script), and `git diff v1.5.2 -- loop`; not verified by another method |
| auditing.md | "Later rounds:" (2) -> "`later round`:" | a full round is also a later round; now matches the `Round kind:` value |
| gate.md | "# Role: gate" -> "# Role: gate auditor" | same name as help and config text |
| gate.md | "first, on your own, before any lead" -> "You do the first audit of round N of ID, on your own" | said twice |
| gate.md | "can not" -> "cannot" | "can not" reads two ways |
| supervisor.md | "Read the end of wait" -> "Read how wait ended" | unclear |
| supervisor.md | "closer conflict at close" -> "closer conflict" | said twice |
| supervisor.md | "Work already done is done" -> "Answer `done` for finished work" | tautology; names the answer value |
| navigator.md | "without such a decision, this rule stays as now" (3) removed or said directly | "as now" had no clear reference |
| navigator.md | "say other" -> "say otherwise"; "search finds" -> "it finds"; "person's answer" -> "their answer" | wording |
| navigator.md | "the decision" after `changes needed` -> "the round's `decision.md`" | "decision" also means a notes decision |
| navigator.md | "when another role waits" -> "when another of its roles waits" | which role was unclear |
| config.md, invoke.md | "come(s) before" for precedence -> "override(s)" | read as time order |
| config.md | "rounds start with the lead as before" -> "rounds have no gate" | "as before" had no reference |
| config.md | removed "Devin never gets `--effort`." | said twice |
| config.md | "nothing changes" -> "there is no model check"; "seconds ... at most" order; `effort` for devin shorter | unclear or long |

Messages (`src/loop/`):

| Place | Was -> now |
| --- | --- |
| accept.rs, close.rs (3 messages) | dropped "missing Verdict section (" ... ")"; "X has no ## Verdict heading" stays |
| status.rs, engine/driver.rs, text.rs | "can not accept" -> "cannot accept" |
| engine/driver.rs | step result "accepted refused" -> "acceptance refused" (also the value compared at the gate stop) |
| review_role.rs | "the two last decisions" -> "the last two decisions" |
| review_role.rs | header "Role:  gate" -> "Role:  gate auditor" |
| session.rs | "has no gate role; the gate auditor needs a \"gate\" entry." -> "has no \"gate\" role." |
| session.rs | stop of a cruise run: the first line no longer repeats the commands of `Next:` |
| navigate/save.rs | "the state is in the open threads" -> "keep the state in open threads" (contradicted its `Next:`) |
| work.rs | "Stops:" line: "it answers only the preparation and the auditors" -> "but answers preparation and auditors stops itself" |
| receive/take.rs | "could not be left as it was" -> "could not be restored" |

Outside the list of the contract: `loop/README.md` and `README.md` quote the texts above (tests check some quotes), so the same words changed there.
Not changed: SKILL.md (no fault found); `loop/templates/` and `src/instructions.rs` (same as v1.5.2). supervised.md and supervised-role.md share two sentences; kept, because one is the launch prompt and one ends the role output.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |

## Contract notes

## Checks run

On the final tree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (cli 801 passed, 1 ignored; loop_prompts 23 passed).
In one earlier full run `loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream` failed (git showed a rename). 20 single runs on this tree and 20 on main passed; the next full runs passed.
Not run: `cargo +1.89 test`.

## Disputed

None.

## Unrelated problems recorded

The flaky sync test above, added as a proposed issue.

Worktree: /config/workspace/Billet-b198
Branch: b198-check-agent-texts-changed-since-v1-5-2-for-basic-english
Fingerprint: HEAD 9ccdec9f0c70ed4102374ec325cc59e4d33539dc diff d7f0d734bd12 untracked e69de29bb2d1
