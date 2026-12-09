# Decision: B142, round 01

## Verdict

changes needed

## Changes

### D1 (P2) SKILL.md: escape only the path (lead-1)

- Change: the escape sentence says again that `\` goes before `\`, `"`,
  `$` or backtick in the path of the skill only, then `~/` becomes
  `$HOME/`.
- Where: loop/SKILL.md:16
- Done when: the sentence names the path; the file has no more tokens
  than at HEAD.

### D2 (P2) config.md: navigator and receive keys stay as they are (lead-2)

- Change: both places say again that the keys do not change ("as it is" /
  "as they are" or the same meaning).
- Where: loop/roles/config.md:74-75 and 84
- Done when: both sentences keep the values, not only the keys.

### D3 (P3) navigator.md: the navigator makes a topic itself (lead-3)

- Change: say again that the navigator makes the topic without asking.
- Where: loop/roles/navigator.md:54
- Done when: the sentence has "yourself" or the same meaning.

### D4 (P3) navigator.md: one meaning for recording (lead-4)

- Change: "record without being asked, and say it in one line" with one
  meaning.
- Where: loop/roles/navigator.md:68
- Done when: "without being asked" goes with "record" only.

### D5 (P3) navigator.md: name the person who says yes (lead-5)

- Change: "Never pass an answer the person did not agree to" (or the same
  meaning, Basic English) and "With the person's yes".
- Where: loop/roles/navigator.md:29 and 49
- Done when: both sentences name the person; no "unapproved".

### D6 (P3) the repository's AGENTS.md (lead-6)

- Change: say the repository's AGENTS.md again in the order of rules and
  in the navigator's start step.
- Where: loop/SKILL.md:61; loop/roles/navigator.md:13
- Done when: both places name the repository.

### D7 (P3) small wording (lead-7)

- Change: SKILL.md:25 "the skill's command"; SKILL.md:58 "write that" (not
  "note"); closer.md:28 "the output of the step that failed";
  receive-audit.md:6 the old claim (they do not prove the work was done).
- Where: loop/SKILL.md:25, 58; loop/roles/closer.md:28;
  loop/roles/receive-audit.md:6
- Done when: each sentence has its old meaning.

### D8 (P3) SKILL.md line width (lead-8)

- Change: wrap SKILL.md text lines under 80 characters, as before.
- Where: loop/SKILL.md body (not the frontmatter or the code line)
- Done when: the awk check in lead-8 prints only line 11.

For all: update the tests in tests/cli.rs that compare a changed
sentence, update the token table in `.blt/docs/183d071f5d/report.md`, keep
every file at or under its HEAD token count, and pass the gates.

## Rejected points

| Point | Reason |
| --- | --- |
| Count tokens with a model tokenizer | No tokenizer on this machine; the contract does not name one; the report gives its count command and words and bytes also fell. |
| Read all 383 new message lines of loop/bin/loop again | A sample found no problem; no finding to fix. |

## Decided by the person

No contract or scope point needs the person's decision; no contract
point changed.

## Sources

- audit-lead.md (round 01); no other auditor reports.
