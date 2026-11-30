# blt-crew

An optional review loop for coding agents on top of Billet. A designer
designs what the user sees and an architect turns a proposal into a
contract, a developer implements it, one or more auditors
check it independently, and a lead auditor merges their reports into the
single decision the developer works from. Billet itself is unchanged: crew
uses statuses, the history, notes, and the issue's documents directory.

## The loop

| Step | The person runs | Result |
| --- | --- | --- |
| 0a | optional: `/blt-crew designer ID` on a proposal | `design.md`, criteria for what the user sees |
| 0b | optional: `/blt-crew architect ID` on a proposal, then `blt approve ID` | the contract, `architecture.md`, subtasks |
| 1 | `/blt-crew dev ID` | the issue is claimed, implemented, handed over with `blt review` |
| 2 | optional: `/blt-crew audit ID --extra` (any number, in parallel) | `audit-2.md`, `audit-3.md`, … |
| 3 | `/blt-crew audit ID` (the lead, interactive) | `audit-lead.md`, `decision.md` |
| 4 | the lead runs `blt rework ID` | back to step 1; the developer reads only `decision.md` |
| 5 | the person runs `blt close ID --reason ...` | done |

In Antigravity (`agy`), start a role with `/blt-crew dev ID`. In Codex, use
`$blt-crew dev ID`, and in Devin use `/agents:blt-crew dev ID`. In a
terminal, or when an agent proposes the next step, the same command is
`blt-crew dev ID`.

Start each role in a new session for each round and keep that session for the
round. The person closes an issue after the lead's decision.

`blt-crew status ID` shows every round so far: the developer handoff, and each
audit report and the decision with its verdict and the number of findings or
changes by priority. It ends with a `Next:` line naming the next step and its
command. `blt-crew status ID ROUND` shows one round in full: the paths of its
documents, each whole verdict, and the titles of the findings and changes.
`blt-crew flow` prints this person-facing loop. Every role ends its work with
the same `Next:` line.

## Worktrees

The registry is always the main checkout's: claims, handoffs, audit
reports, and decisions are written there, never in a branch. The code of an
issue may live in a linked worktree on its own branch, for example
`git worktree add -b b21-crew-worktrees ../Billet-b21 main` next to the
main checkout. Naming the branch `bN-short-slug` after the issue number is
recommended, not enforced.

- crew started in a linked worktree uses the main checkout's registry, not
  the branch's copy of `.blt`: its `Root:` line names the main checkout,
  and every `blt` command in the role's instructions is printed as
  `cd ROOT && blt ...`, because `blt` run in the worktree would read the
  branch's copy.
- `blt-crew dev ID` records in the round's handoff the worktree and the
  branch it was started in (`Worktree:` and `Branch:` lines). Start it in
  the worktree that holds the code, or run it there again to correct the
  record; run `blt-crew fingerprint` in that worktree before handing over.
- `blt-crew status ID` and the auditors show the recorded worktree in the
  header and compute the fingerprint there, so the `Code:` line matches
  while the code is unchanged, whatever else changes in the main checkout.
  For a handoff without a `Worktree:` line, the code is read in Root.
- With `BLT_DIR` set and not empty, crew uses the registry it names, as
  `blt` resolves it (see "Registry location" in the main README): `Root:`
  is the directory that holds that `.blt`, the crew documents are created
  and read there, and the printed commands are
  `cd ROOT && BLT_DIR=REGISTRY blt ...`, where REGISTRY is the absolute path
  of that `.blt`, so they read the same registry after `cd ROOT` also when
  the value of `BLT_DIR` is relative. An
  invalid `BLT_DIR` is refused with `blt`'s message; crew never falls back
  to the registry found from the current directory. The worktree, the
  branch, and the fingerprint still come from Git in the current directory.

The branch carries only code. The issue's registry files change in the main
checkout's working tree and reach `main` from there: after the branch is
integrated (`git rebase main` in the worktree, then `git merge --ff-only`
in the main checkout), commit the issue's `.blt` files on `main`. Keep
`.blt` out of the branch's commits, so the merge never meets the main
checkout's uncommitted registry changes.

## Install

Requirements: `blt`, `git`, `jq`, and a POSIX shell. The installer checks
them and says how to get a missing one; it installs nothing else. The skill
uses POSIX shell scripts; on Windows run it from Git Bash or WSL.

```sh
crew/install.sh              # Claude Code, Codex, Devin, and Antigravity (agy)
crew/install.sh --claude     # only Claude Code
crew/install.sh --codex      # only Codex and Devin
crew/install.sh --agy        # only Google Antigravity
crew/install.sh --uninstall  # remove (combine with --claude, --codex, or --agy)
```

The skill is copied to `${CLAUDE_CONFIG_DIR:-~/.claude}/skills/blt-crew`
and `~/.agents/skills/blt-crew`, and to
`~/.gemini/antigravity-cli/skills/blt-crew` and
`~/.gemini/config/skills/blt-crew` for Google Antigravity. The
`blt-crew` command is linked into `~/.local/bin` (`--bin=DIR` picks another
directory on PATH); rerun the installer after updating the checkout. It
touches no settings or hooks. Devin reads the `~/.agents` copy, the same as
Codex, and also lists the Claude Code copy as `/claude:blt-crew`. Antigravity
can also load a project copy from `.agents/skills/blt-crew`.

An agent may pick the skill on its own when the person talks about a
review or the next step of an issue. It then runs only `status` or `flow`
and proposes the command; a role starts only when the person invokes the
skill explicitly, as shown in [The loop](#the-loop).

## Layout

- `SKILL.md`: entry point for every client.
- `bin/crew`: finds the registry (the one `BLT_DIR` names, or the main
  checkout's in a linked worktree), checks the issue's status, computes the round,
  creates the round's files from `templates/`, verifies the code
  fingerprint, and prints the instructions of exactly one role, the status
  of the rounds, or the person's part of the loop (`blt-crew flow` prints
  [The loop](#the-loop)).
- `roles/`: `common.md` for every role, `auditing.md` for auditors and the
  lead, and one file per role.
- `templates/`: `design.md`, `architecture.md`, `handoff.md`, `audit.md`,
  `decision.md`.

`bin/crew` is what the `blt-crew` command runs, for example
`blt-crew status ID` or `blt-crew fingerprint`. When `blt-crew` on PATH is
not this script, its messages give the script's full path instead, so every
printed command runs as shown.

## Role details

Every refusal also ends with a `Next:` line. A report or decision counts as
finished once its `## Verdict` section starts with `changes needed`,
`accepted`, or `no findings`; until it is filled in `status` shows it as in
progress, and any other text shows as an unrecognized verdict. Running the
lead again reopens its report and decision and prints their verdicts. An
extra auditor prints a `Continue:` line with its number;
`/blt-crew audit ID --extra N` reopens report N.

The designer and the architect work only on `proposed` issues and write no
code. The designer settles with the person what the user sees (views and
their states, exact texts, interactions, accessibility) against the
project's guidelines, keeps it in `.blt/docs/KEY/design.md`, adds criteria
for the visible behaviour to the description, and leaves a
`blt note --by designer`. The architect rewrites the description as the
contract, keeps the analysis in `.blt/docs/KEY/architecture.md`, may split
the work into subtasks, and leaves a `blt note --by architect`. Both are
optional; when both run, the designer goes first and the architect builds
on the design. The developer, auditors, and lead see the issue's and its
ancestors' `design.md` and `architecture.md` under `Read:`. The developer
also sees whether each role reviewed the issue, and asks the person whether
to hand the work over first when it is large and unanalysed or changes
what the user sees without a design.

The designer, architect, developer, and lead share one splitting guideline
(`roles/splitting.md`): splitting is good practice where a part has its own
acceptance criteria and can be reviewed and integrated on its own, not an
obligation. The developer considers it before writing code and proposes a
split to the person; the lead may propose one instead of another fix round
and checks that subtasks stay within the parent's contract. Subtasks follow
their parent's approval, so splitting approved work does not wait for
another approval.

A round is one `blt review`; its number is the count of review submissions
in the issue's history. Documents live in
`.blt/docs/KEY/review/round-NN/`. While an issue is in `review` its code is
frozen: the developer records a fingerprint of the working tree in the
handoff, and auditors and the lead are warned when the code no longer
matches it.

Roles carry no names. The developer claims with `--by dev`, and any
session continues a claimed issue, so work resumes after rework wherever
the person starts it. A round has one lead, `audit ID` without a flag;
extra auditors are numbered from 2 in the order they start. Invoking the
lead for an issue is the person's permission for that one `blt rework`.

The history lives in the contract, the decision, and the handoff; when a
fresh session lacks something, complete the document. A developer may
continue a small session whose context is still current; an auditor or the
lead never carries a session into the next round.

Instructions are in English. Agents talk to the person, and write their
documents, in the language of the issue description; if the person writes
to them in another language, they use the person's language. The English
instructions do not change that.
