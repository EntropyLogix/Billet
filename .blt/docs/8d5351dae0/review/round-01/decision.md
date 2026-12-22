# Decision: B276, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Stop lines show the agents after a later `--profile` or `--role` change

- Change: when a `--profile` or `--role` change of an issue is taken while its preparation stop waits, the `Agents for ...:` lines in the cruise output and in `blt-loop status ID` show the agents that will be tried after that change, not the agents from the time the stop was written. From lead-1.
- Where: `src/loop/engine/driver.rs:1400` and the place that takes the change (`src/loop/cruise.rs:705` path); a new test in `tests/cli.rs`.
- Done when: a test starts `navigate cruise ID --role dev=b`, then `navigate cruise ID --role dev=c` while the stop waits, and checks that the cruise output and `status ID` show `Agents for dev:` with the agent of `c`; the same for a `--profile` change; the dev that starts after the answer is that agent.

### D2 (P2) Each agent shows its model and effort

- Change: each entry on an `Agents for ...:` line shows program, model and effort when set, for example `claude (m-big, high)`; an entry with only some of them shows only what is set; `no agent` stays. From lead-2 and the navigator note of 2026-12-22 21:00:48.
- Where: `src/loop/engine/driver.rs:2564-2587`; tests `tests/cli.rs:67914` and later.
- Done when: the tests check two entries of one program with different models and efforts, and an entry without model or effort; all old assertions are updated.

### D3 (P3) Clear role text

- Change: in `loop/roles/navigator.md` put the stop lines in their own bullet, not in the bullet about answer commands; in `loop/roles/supervisor.md` and `loop/README.md` say the same facts: one `Agents for ROLE:` line for each role, agents in the order the engine tries them with `--profile` and `--role` applied, model and effort (D2), `no agent`, contract audit uses the `lead` entries. Basic English, one meaning. From lead-3.
- Where: `loop/roles/navigator.md:208-213`, `loop/roles/supervisor.md:33-34`, `loop/README.md:210-215`, prompt snapshots in `tests/snapshots/loop/`.
- Done when: the text is updated and `cargo test --locked --quiet --test loop_prompts` passes with updated snapshots.

## Rejected points

| Point | Reason |
| --- | --- |
| Lines for extra auditors (`audit-N`) | The contract lists the seven roles by name; extra auditors are not in it. |
| Show the model "in the form that the `Step:` line uses" (navigator note) | The `Step:` line (`src/loop/engine/driver.rs:2433`) has no model or effort, so there is no such form; D2 gives one. |

## Decided by the person

No question was asked: this session is supervised and no person reads it. All changes stay in the contract text ("its agents ... after `--profile` and `--role`"); an agent entry has a model and an effort. No contract point is changed.

## Sources

- `.blt/docs/8d5351dae0/review/round-01/handoff.md`
- `.blt/docs/8d5351dae0/review/round-01/audit-lead.md` (the only report)
- Navigator note on B276, 2026-12-22 21:00:48 UTC
