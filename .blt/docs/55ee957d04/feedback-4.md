# B206: changes for round 2 (Adam, 2026-12-20)

Adam finds the page almost ideal. Build these changes directly in `site/index.html`; keep all the rest.

## 1. Navigator: chapters

Say that the notes have chapters, one for each area of the project (for example release, promotion, web). The start of a session loads only the current chapter's index and open threads, so the other areas cost no context. You can switch at any time, and search covers all of them.

## 2. New part: Cruise, directly after Navigator

Order and menu: Billet, Loop, Navigator, Cruise, Repositories, How to work, FAQ, Install (`#cruise`). Take the Cruise and Work contract cards out of the Navigator part; leave one sentence there with a link to `#cruise`. This part must show how powerful this is. Same pattern as the others: heading, one sentence, the problem and how it is solved.

- Problem: with many issues you become the person who starts sessions, waits, and answers the same questions.
- What it does: you talk a topic through once; the navigator writes the decisions down; then it runs the issues in the background, also several at a time, and answers the stops from those decisions. What the decisions do not cover, it asks you.
- The work contract: you set the limits once: agents, cost, commits, what it may accept, when to tell you. Push and release only when you say so, unless you decide otherwise.
- The engine is plain code, not an agent: starting sessions, usage limits, peak hours, rounds and closes use no tokens.
- Show it in a short flow: talk and decide, work contract, cruise runs the loop on many issues, you get results and the open questions.

## 3. Choose how much you control

A strong, easy to see comparison at the top of the Cruise part or directly before it: three columns (stacked on a phone), the key words in bold.

| | By hand | Work | Navigator and cruise |
| --- | --- | --- | --- |
| Choose it when | **you want full control** | **you want speed and still decide** | **you can define the project and want it supervised for you** |
| You do | start each role and read each result | start one issue and answer its stops | talk, decide, and set the work contract |
| It does | one role at a time | the whole loop for one issue | the loop for many issues, and answers stops within your decisions |
| Command | `/blt-loop dev ID`, `/blt-loop audit ID`, ... | `/blt-loop work ID` | `/blt-loop navigate` |

Say that you can mix them and change at any time: the state is in the issue, not in the session. In How to work, step 3 gets shorter and links to this comparison, so the same thing is not told twice.

Do not promise more than is true: the navigator works within the decisions you made; it does not know what you did not tell it.

## 4. Navigator: how to reset well

Say it in a short, practical block (it can replace the present 3-step cycle, if it keeps the same facts):

1. Say "save the state, I will reset". The navigator runs `blt-loop navigate save` itself and adds what to do next. You type no command for it.
2. Start a clean session (for example `/clear` in Claude Code).
3. Type `/blt-loop navigate load`. The new session gets the saved state, the index and the open threads, not the old talk.

Two ways, and when to choose each:
- `navigate load`: you go on with the same work. It brings the state and the last exchanges.
- `/blt-loop navigate` in a clean session: you start a new topic. It brings only the notes: index and open threads.

Tip: reset at a good moment, for example after a closed issue or a decision, not when the context is already full. Issues in cruise go on in the background during a reset.

Facts: `save` can read the sessions of Claude Code, Codex and Antigravity (`agy`). With another agent the navigator writes the state as an open thread, and you start with `/blt-loop navigate`. `save` does not depend on the `"invoke"` setting.

## Check

Facts against main (loop/README.md: Supervisor, Navigator). Screenshots at 320, 760 and 1280 px outside the repository, no horizontal overflow, the topic menu still usable with 8 entries, readable with no JavaScript. No long dashes in running text.
