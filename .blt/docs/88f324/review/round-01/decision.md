# Decision: B45, round 01

## Verdict

changes needed

## Changes

### D0 (P2) Rebase the work on the current main first

- Change: in the worktree, run `git rebase --autostash main` before the other changes, so the work sits on `main` with B47. Resolve conflicts and keep the B47 texts (`add ... --proposed`, `blt add` creates `open`). After B47, `blt add --approved` is refused: change every new B45 test that uses it to plain `blt add`, and use `--proposed` only where a test needs a proposal.
- Where: `/config/workspace/Billet-b45`; `tests/cli.rs`.
- Done when: `git merge-base HEAD main` prints the current `main` HEAD; `git grep -n -- "--approved" -- tests` finds only the B47 refusal tests; the gates pass.

### D1 (P2) Archive and archive audit need at least one ID

- Change: `blt-crew archive` with no ID and `blt-crew audit` with no ID are refused with their usage. Remove the no-ID branches. Update usage, `crew/SKILL.md`, `crew/README.md` (table rows 6 and 7 and the archive text), `README.md`, every `Next:` and refusal text that prints `archive` or `audit` with no ID, and the tests.
- Where: `crew/bin/crew` (`role_archive` no-ID branch at 2113-2131, `role_archive_audit` no-ID branch at 1942-1966, `audit` dispatch at 3123-3124, usage at 37-47); docs as named; `tests/cli.rs`.
- Done when: a test shows `blt-crew archive` and `blt-crew audit` with no ID exit 2 with their usage and change no file; `git grep -n "archive\` with no ID\|audit\` with no ID"` in docs says only that they are refused; the gates pass.

### D2 (P3) Make three agent texts clear and short

- Change: write short, simple Basic English with one meaning.
  - `crew/roles/archivist.md:4-5`: say that Git keeps the old documents in the commit on the `Full documents commit:` line.
  - `crew/bin/crew:2046`: when the documents directory holds only `summary.md`, do not list it under `Read:` as the documents of the issue; the old documents are the `git show` lines.
  - `crew/roles/archive-audit.md:12`: replace `.blt/docs/KEY/summary.md` with the summary under `Read:`.
- Where: as named.
- Done when: the three texts read as above; tests that check these texts are updated; the gates pass.

### D3 (P3) Write the handoff in English

- Change: write the round 02 handoff, and every later one, in English. Do not change the round 01 handoff.
- Where: `.blt/docs/88f324/review/round-02/handoff.md`.
- Done when: the round 02 handoff is in English.

## Rejected points

| Point | Reason |
| --- | --- |
| `close ID` on an issue whose archive is committed says "the last decision (round 00) is not accepted: missing" | Old behaviour for closed issues without rounds; not in this contract. |

## Decided by the person

- D0: the developer rebases on `main` in this round.
- D1: archive and archive audit always take IDs; for many issues the person names them. Contract changed with the person's approval (intro flow, item 1, item 3).
- D2: fix.
- D3: handoffs in English from round 02; the round 01 handoff stays as it is.
- Rule for every change: write text for agents in simple Basic English, with as few tokens as possible, clear and with one meaning.

## Sources

- `.blt/docs/88f324/review/round-01/audit-lead.md` (lead, findings lead-1 and lead-2).
