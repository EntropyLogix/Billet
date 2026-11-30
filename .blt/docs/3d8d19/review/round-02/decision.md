# Decision: B29, round 02

## Verdict

changes needed

## Changes

### D1 (P3) State the client invocation forms once in crew/README.md

- Change: "The loop" (`crew/README.md:22-25`) is the only place that lists
  how each client starts a role. In the last paragraph of "Install"
  (`crew/README.md:88-92`), replace the parenthesis "(`/blt-crew` in Claude
  Code or Antigravity (`agy`), `$blt-crew` in Codex, `/agents:blt-crew` in
  Devin)" with a reference to [The loop](#the-loop). Keep the rest of that
  paragraph (an agent that picks the skill on its own runs only `status` or
  `flow` and proposes the command). Keep the sentence "In Antigravity
  (`agy`), start a role with `/blt-crew dev ID`." in "The loop"
  (`tests/cli.rs:6967-6970` requires it). Do not change "The loop".
- Where: `crew/README.md`.
- Done when: `grep -c 'agents:blt-crew' crew/README.md` prints 1; the link
  to `#the-loop` resolves; `crew/bin/crew flow` output is unchanged; the
  full test suite passes.

### D2 (P3) Move crew's Windows note into crew/README.md

- Change: remove "The crew skill uses POSIX shell scripts; on Windows run it
  from Git Bash or WSL." from `README.md` "Installation details"
  (`README.md:106-107`) and state it once in `crew/README.md` "Install",
  next to the requirements (`crew/README.md:67-68`). `README.md` "Optional:
  blt-crew" stays as it is.
- Where: `README.md`, `crew/README.md`.
- Done when: `grep -n -i 'git bash' README.md` prints nothing;
  `grep -c -i 'git bash' crew/README.md` prints 1, in "Install";
  `crew/bin/crew flow` output is unchanged.

### D3 (P3) Say in the README basics what project memory is

- Change: the pitch calls Billet "issue tracker and project memory", but
  the README basics no longer show it. Add one or two sentences to the basics
  (for example at the end of "Everyday workflow") saying that
  `blt remember TOPIC TEXT` records a durable project fact and
  `blt recall [TOPIC]` reads one fact or, without a topic, lists the topic
  names. Use only command forms from "Command reference"; do not repeat the
  `SPEC.md` text beyond that, and do not add memory to the Quick start.
- Where: `README.md`, "Everyday workflow" (now lines 54-69).
- Done when: the basics (before `## Reference`) name `blt remember` and
  `blt recall` with what each does; `README.md` mentions each command form in
  prose at most once outside "Command reference"; every command shown is a
  real form (the full test suite passes); "Everyday workflow" still fits on a
  screen.

### D4 (P3) Handoff from the worktree

- Change: hand the round over with `blt-crew dev B29` and `blt-crew
  fingerprint` in `/config/workspace/Billet-b29`, and run the gates there
  after the last edit.
- Where: the round 03 handoff.
- Done when: the handoff has `Worktree:` and `Branch:` lines and a
  fingerprint that `blt-crew status B29` reports as matching; the counts in
  the handoff are the ones `cargo test --locked` and
  `cargo +1.89 test --locked` print.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-3 (mutants M3e, M3f: an internals paragraph moved into "The loop" passes the `flow` test) | The person decided: no stronger test. D4 of round 01 is met (M3a, M3b and M3d are killed); a stronger check would pin README prose in the test. |
| Mutants M1, M2 (section order, a duplicated fact) | The person's round-01 decision: no tests for README structure. |
| Mutants M4b, M4c, M4f (link anchor, a reference flag, a Quick start flag) | The person's round-01 decision: no tests for command forms or links. Links and the Quick start were checked by the audit. |
| "In Google Antigravity (`agy`), start a role with `/blt-crew dev ID`" in `README.md` as well as `crew/README.md` | Allowed by round-01 D3; `readme_documents_antigravity_integration_contract` requires it. |

## Decided by the person

- lead-3: rejected; the `flow` test stays as it is.
- lead-4: in scope; one or two sentences about `remember` and `recall` in
  the README basics (D3).

## Sources

- `.blt/docs/3d8d19/review/round-02/audit-lead.md` (findings lead-1 to
  lead-4, mutants M1, M2, M3a-M3f, M4a-M4f).
- No other auditor reports existed in round 02.
