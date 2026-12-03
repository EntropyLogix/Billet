# Designer questions: B76

## Question

The draft output is in `.blt/docs/9baacd/design.md` (mock-ups for: two
profiles, no loop file, a file with a problem, the `config` header).
Please answer each point; "ok" takes my recommendation.

1. **Goal.** Is the goal only to look at the settings, or also to copy
   them (for example into an issue)? If copying matters, the output must
   stay stable for scripts. Recommendation: only to look; no promise of a
   stable format.

2. **Role rows.** Use the same row form as `work` prints now:
   `  designer   claude, claude-opus-5-5, high`, with `default model` /
   `default effort` when the value is empty (agy may have no effort).
   Role names as `work` uses: `designer`, `architect`, `dev`, `lead`,
   `audit-2`..., `closer`. Recommendation: yes.
   Other option: JSON-like names (`audit.lead`, `audit.extra[0]`).

3. **No loop file, or no `"supervisor"` key.** `work` then runs every role
   in the agent of its own session, with default model and effort, and
   refuses in a plain shell. What to show?
   a) one line: `Profile: none: work runs every role in the agent of its
      own session, with that agent's default model and effort`
      (recommended: same output in a shell and in an agent);
   b) when `config --show` runs inside an agent, a `Profile none` block
      with role rows for that agent; in a plain shell, line a).

4. **File with problems.** `work` refuses it. Recommendation: no profile
   rows, the line `Profile: none: work refuses the file until its problems
   are corrected`, then the problems. Other option: show the profiles
   that can be read, and the problems after them.

5. **What `Problems:` lists.** Recommendation: the problems of the loop
   file, and also the agent problems that `work` checks (agent not on
   PATH, no blt-loop skill), because `work` refuses on them too. Problems
   of the loop section of `.blt/config.json` stay under `Loop mode:` as
   now. Other option: only the problems of the loop file, as the issue
   says now.

6. **Texts to approve** (change any):
   - `Invoke: off (not set)` when the key is missing (the issue says
     `(not set)`; `off` is what `invoke` uses);
   - `Loop file: PATH (does not exist)` when there is no file (today:
     `Loop file: none at PATH`);
   - `Problems: none`, or `Problems:` then one `  - TEXT` line for each;
   - usage line: `blt-loop config [--show]   configurator: ...; with
     --show, only print the settings`.

7. **Order of profiles.** Recommendation: as in the file. Other option:
   the default first.

8. **Exit code.** The issue says 0. Recommendation: 0 also when there are
   problems (it is a view, not a check). Other option: 1 when there are
   problems.

## Answer

wszystko ok
