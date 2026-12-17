# Decision: B103, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Supervised prompt contradicts itself on the last message

- Change: in `loop/roles/supervised.md`, change the bullet `"Tell the person" means: write it in your last message.` so it does not ask for a long last message. A result goes in the one-line last message; a question that needs an answer goes in the `questions/` file.
- Where: `loop/roles/supervised.md:17` (finding lead-1); update the snapshots and the test text check that contain this prompt.
- Done when: the prompt has one meaning for the last message; `loop_sessions_run_the_agents` and `loop_prompts` pass; gates pass.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

The navigator, with the leave of Adam, took the lead's advice: lead-1 is fixed in this round. No contract point changed.
