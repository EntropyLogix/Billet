# Audit: B197, round 03 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 2aa0e89bd0301ca1fcc51b82c1b3384abcf0f0f0 diff 4cf070a10d6a untracked e69de29bb2d1). I changed no file of the worktree. The handoff has `Contract notes: None`, so no contract note ID is missing. No other auditor reports exist in this round; I used my own audit report only.

## Findings

### lead-1 (P3) `status ID ROUND` still refuses an accepted gate report on a claimed issue with a Next that cannot work

- Kind: normal use
- Where: `src/loop/status.rs:1402` (the round-detail path runs `gate_accepted` for every issue state), `src/loop/status.rs:1410` (status main runs it only in review), `tests/cli.rs:10369` (the new claimed-state test calls `status ID` main only).
- Problem: Round 02 D2 made `blt-loop status ID` main check an accepted gate report only while the issue is in review, because a claimed issue cannot run `audit ID --gate`. The round-detail path `blt-loop status ID ROUND` still runs the same check for every issue state. With a claimed issue whose last review round has `audit-gate.md` verdict `accepted` (`issue.rounds == 1`), `blt-loop status ID 1` exits 2 and names `Next: blt-loop audit ID --gate (the gate repairs .../round-01/audit-gate.md)`; that command refuses `ID is claimed: complete the developer handoff before audit.` The case group fixed for status main still exists on the round-detail path.
- Reproduce: Probe project: `blt claim B1 --by dev`, `blt review B1 --summary "round 01"`, write `.blt/docs/<key>/review/round-01/audit-gate.md` with `## Verdict` -> `accepted`, run `blt rework B1 --reason manual`. `blt-loop status B1` succeeds with `Issue: B1 (claimed, dev)`, `report gate: accepted [by hand]` and `Next: blt-loop dev B1`. `blt-loop status B1 1` exits 2 with `blt-loop: the gate report .blt/docs/<key>/review/round-01/audit-gate.md has the verdict "accepted"; the gate can not accept.` and `Next: blt-loop audit B1 --gate (the gate repairs .blt/docs/<key>/review/round-01/audit-gate.md)`. Running that Next exits 2 with `blt-loop: B1 is claimed: complete the developer handoff before audit.`
- Expected: `blt-loop status ID ROUND` agrees with status main for the issue state: on a claimed issue `blt-loop status ID 1` succeeds and shows the gate report (or refuses with a Next that works), and in review the refusal stays. Add a claimed-state assertion for `status ID 1` next to the `status ID` assertion in `loop_gate_audit_and_status`.

## Verified claims

- Gates in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0: 14 + 64 + 763 + 23 = 864 passed, 1 ignored. Matches the handoff.
- Previous decision D1 (role lists name the gate): `src/loop/session.rs:674` prints `use design, arch, dev, audit, gate, or close`; `tests/cli.rs:17139-17141` (`loop_session_one_runs_one_role`) checks `session one ID bogus` gives that message; `tests/cli.rs:16861` checks `session start ID lead` gives the same list. `loop/roles/invoke-off.md:7` includes `gate`; assertions at `tests/cli.rs:16956` and `tests/cli.rs:25172`. `tests/snapshots/loop/invoke/files/expected.json` updates all 15 cases (9 invoke-off texts and 6 invoke here/session role lists); all include `gate` and the snapshot tests pass. `loop/README.md:422-423` Stats lists `extra auditors, gate and lead`; assertion at `tests/cli.rs:10436`. Searches for the old role-list texts found no remaining stale copy.
- Previous decision D2 (status main current round only in review): `src/loop/status.rs:1410-1411` guards the status main accepted gate check with `issue.status == "review"`. The claimed-state case in `loop_gate_audit_and_status` (`tests/cli.rs:10362-10384`) passes: after `blt rework`, a round-01 accepted gate report lets `blt-loop status ID` main succeed and start with `Issue: ID (claimed`, shows `report gate: accepted [by hand]`, ends with `Next: blt-loop dev ID`, and `audit ID --gate` refuses `ID is claimed: complete the developer handoff before audit.`. My probe confirmed the same output. The review-state checks in the same test still pass: an old round's accepted report lets status main succeed, `status ID 1` refuses it, and a current round-02 accepted report makes status main refuse. The claimed-state round-detail case is finding lead-1.
- Handoff claims checked: `loop/roles/invoke-off.md:7` and snapshot occurrences; `src/loop/session.rs:674` and the `session one ID bogus` refusal test; `loop/README.md:423` and its assertion; `src/loop/status.rs:1410` and the claimed-state test in `loop_gate_audit_and_status` (`tests/cli.rs:10106`); all round-01 and round-02 gate contract tests still pass in the full suite (`loop_gate_audit_and_status`, `loop_gate_and_lead_round_kind_matches`, `loop_engine_gate_profile_runs_each_round_before_lead`, `loop_engine_gate_counts_round_once_at_limit`, `loop_engine_gate_refuses_accepted_report`, `loop_engine_cruise_uses_gate_agent_from_profile`, `loop_session_one_runs_one_role`, `gate_profile_key_is_an_optional_role_entry`).
- `loop/roles/gate.md` is word for word: I extracted the fenced block after `loop/roles/gate.md` is this text, word for word from `.blt/open/11a9f1496a.md` and compared it with the worktree file: both 1003 bytes, equal. The gate role text has no `accepted` verdict.
- Mutants made in a temporary copy of the repository outside the worktree (`/config/workspace/Billet/tmp/b197-mutant`); each ran only `cargo test --locked --quiet --test cli loop_gate_audit_and_status -- --exact`: m1 drop the `issue.status == "review"` guard in status main (`src/loop/status.rs:1410`) -> test failed on the claimed-state `status ID` assertion (exit 101); m2 make the status main guard never run (`issue.status == "never"`) -> test failed on the review-state accepted refusal assertion (exit 101). Both caught. Points without mutants: D1 role lists, README text and snapshot texts are text/document points and need none; the new `session one ID bogus` assertion pins text. D2's behavior point has m1 and m2.
- New texts checked for Basic English: no issue found.

## Not verified

- I did not separately probe the engine with an accepted gate report in an old round; code reads only `issue.rounds` (`src/loop/engine/driver.rs:938`, `:1515`), and the full suite passes.
- I did not separately probe cruise `changes needed` with no decision; the work test and the common engine path cover it.
