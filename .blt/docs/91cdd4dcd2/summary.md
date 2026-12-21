# Archive: B226

## Work

Added named agents under `supervisor.agents` and `--role ROLE=NAME[,NAME...]` in `blt-loop navigate cruise` and `blt-loop work`, plus per-issue `--profile` in cruise. Roles, profiles, `config --show`, `work`, `cruise`, `session one`, and `receive` resolve agent names. Live cruise runs allow changing an issue's choice, use one combined per-issue state file with staged publish and rollback, track `rounds` and `sessions` per issue, and keep ended-run output safe under the run ID and end lock from B228. Updated usage and loop docs in Basic English.

## Decisions

- Preparation (Adam, 2026-12-20): important part; Opus as architect, Sonnet audits the contract, DeepSeek writes, Sonnet leads.
- Round 02 (Adam, 2026-12-20): fix the shared cause with one staged file per issue and rollback, not separate cases; allowed round 3.
- Round 03 (Adam, 2026-12-20): first asked to split D1, D2, D3 and D6 to B231, then decided against the split, closed B231, and kept the full contract in round 4.
- Round 06 (Adam, 2026-12-20): Codex audits from round 06 after Devin hit its rate limit; Gemini Helium finished the round by hand.
- `receive` entry lists were kept out of scope as B227.

## Rejected points

- `lead-4` (round 05): proposal only; the answer command starting a new run's driver after the old run ends is also on `main` and outside D1 to D3.

## Commits

3f09d6b16c07e972f5287764c487cabb1c17e722 Choose agents for each issue in cruise

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/architecture.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/contract-audit-prev.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/contract-audit.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/feedback-4.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/feedback-5.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/feedback-6.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/questions/01-architect.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-02/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-02/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-02/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-03/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-03/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-03/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-04/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-04/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-04/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-05/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-05/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-05/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-06/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-06/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/review/round-06/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/91cdd4dcd2/sessions.jsonl'
