# Archive: B227

## Work

Updated `audit_profile` in `src/loop/receive/audit.rs` so `blt-loop receive N` unwraps the first role entry when `audit.lead` or an `audit.extra` item is a list, keeps named-agent lookup from B226, and selects the first string when `agent` is a list. Single entries keep their previous behavior. Added `loop_receive_uses_first_entry_and_agent_from_audit_lists` in `tests/cli.rs` covering object lists, named-entry lists, agent lists on single entries, and unchanged single entries.

## Decisions

- 2026-12-20 (Adam): approved for the release planned that day, starting after B226 closes and resolving agent names from B226 too.

## Rejected points

None.

## Commits

adc4c29 Let receive use audit profile role lists

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/301bc4b0ab/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/301bc4b0ab/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/301bc4b0ab/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/301bc4b0ab/sessions.jsonl'
