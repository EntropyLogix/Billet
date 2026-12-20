# B206: changes for design pass 3 (Adam, 2026-12-20)

Adam accepted the mockup and its first screen. Keep the first screen texts and layout as they are. Change the points below in `mockup.html` and `design.md`, then in the issue description where it says something else.

## Structure

1. Topic menu: `blt-loop` becomes `Loop`. The other labels are capitalized words; this one stands out.
2. Navigator is the most important role and now looks like an afterthought. Move it directly after the loop: 01 Billet, 02 Loop, 03 Navigator, 04 Repositories, 05 How to work, 06 FAQ. Menu in the same order.
3. Billet, Loop, Navigator and Repositories use one pattern: heading, one short sentence, then a short paragraph (2 to 4 sentences) that says which problem this solves and how, in plain words, before any command, card or diagram.

## Loop

4. The table Agent / Invoke / Skill directory has no explanation: a reader does not know what it is for, or if all these agents are needed. Say first: one agent is enough; every role is a fresh session of it; different agents or models for writing and auditing are a choice. Then a folded part "How to call it in your agent" with two columns: agent, what to type. Remove the skill directory column.

## Navigator

5. Write this part new. It must answer:
   - why a long session has value: somebody remembers what was decided and why, what is open and what comes next, while each role session does one task and ends;
   - the problem: an agent session fills up, gets a reset, and the knowledge is lost, or you explain the project again;
   - how it is solved: decisions and open threads go to notes as they happen; `navigate save` stores the state before a reset; `navigate load` starts a new session with the state, the open threads and the index, not with all old text;
   - the tool, not the model, keeps the files, numbers, index and search in order. So the agent spends its tokens on the project, not on bookkeeping.
   Show the cycle as a small diagram or three steps: work and note, save, reset and load, go on.
   Then short: cruise (runs many issues in the background while you talk) and the work contract (what it may decide alone, and what it must ask).
6. Remove the link to the Navigator docs: that text is for agents, hard to read for people. Do not change the docs. Say in its place that you can ask the navigator how it works.

## Repositories

7. After the one sentence, name the problem: outside work comes with its own issues, numbers and code you do not know yet; receive audits it before it reaches main, and sync brings the numbers in order.

## How to work

8. Directly under the heading, easy to see: you do not have to type these commands. `blt init` tells your agent how Billet works, so you can ask in words, for example "add an issue for the login bug" or "run the loop on B12". The commands are there when you want them. Approving and closing stay yours unless you tell the agent. Say the same in one short line at the three first steps in Install (installing and `blt init` come first).

## FAQ and Install

9. `gh`: needed only if you use `receive` or `contribute`. The Install note names only `receive`: correct it.
10. New question: "What happens when two people or branches create the same issue number?" Facts, check them in README.md (Issue numbers) and loop/README.md (Issue numbers in a fork):
    - files have random keys, so the issues never overwrite each other;
    - inside one repository `blt` reports the duplicate (`blt check`, `list`, `ready`) and a person gives one a free number with `blt update KEY --number N`; this is not automatic;
    - between a fork and its upstream, `blt-loop` gives new numbers by itself in `sync`, `contribute` and `receive`.
    Shorten the question about two agents on one issue, so the same fact is not told twice.

## Line breaks

11. Headings and intro texts break too early in every part. Example: "One long session for the whole project. Keeps decisions and open threads across role sessions, explains stops, and runs issue batches." takes four lines, while the cards below are wider. At 1280 px let headings and intro texts use the width of the content below them, at most about 80 characters in a line for running text; use `text-wrap: balance` for headings and `text-wrap: pretty` for texts. No single word alone on the last line of a heading at 1280 px.

## Check

Facts against main. Screenshots at 320, 760 and 1280 px, outside the repository. No horizontal overflow. All texts readable with no JavaScript. The page may get a little longer; do not add more cards than needed.
