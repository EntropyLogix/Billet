# Archive: B276

## Work

The preparation stop shows one `Agents for ROLE:` line for each role (designer, architect, contract audit, dev, gate, lead, closer). Agents are in the order they are tried, after `--profile` and `--role`, each with program, model and effort when set. A role with no agent says `no agent`. A later `--profile` or `--role` change refreshes the lines while the stop waits; other stops stay as they are. Role texts, README and snapshots are updated.

## Decisions

- Closer hit a rebase conflict in two snapshot files (main changed the shared-notes text). The person approved the conflict key and the fix: keep both sides, change only those snapshots, then run the full gates. Rerun a full gate at most two more times for the two known race tests (B278); stop on any other failure.

## Rejected points

- Lines for extra auditors: the contract names seven roles.
- Show model "in the `Step:` form": that line has no model, so a new form was made.
- Test for a new stop occurrence after a refresh: not in the contract.
- One failure of `loop_navigator_refuses_a_busy_interrupted_place`: outside this diff, passed 6 times after.

## Commits

32cc26f Show the agents of every role at the preparation stop

## Full documents

Full documents commit: b1f64208f915c4c003c951044454fb3959af68d4
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/questions/01-closer.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-01/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-01/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-02/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-03/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-03/conflict-fix.diff'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-03/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/review/round-03/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8d5351dae0/sessions.jsonl'
