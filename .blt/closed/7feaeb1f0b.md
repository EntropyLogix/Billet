---
id: "7feaeb1f0b"
number: 146
title: "Make the first audit round find the known kinds of problems"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-09T06:00:46Z"
updated_at: "2026-12-09T14:40:45Z"
closed_at: "2026-12-09T06:35:40Z"
release: "1.5.0"
claim_id: null
---

## Closing Summary

> Added the round-01 six-kind check list, round-01 mutant rule, and finding kind field to the audit rules, template, README, and CLI tests

Many review rounds after the first found problems of the same few kinds (B112, B115, B116, B130, B131, B134, B136, B144). The first round did not look for them.

## Change

- `loop/roles/auditing.md`: in round 01, the auditor checks each of these kinds and writes for each, under "Verified claims", `checked by a probe` or `not used here, because ...`:
  - files: missing, unreadable, not made by the tool, empty;
  - a tool or command that fails in the middle of a change: the change is all or nothing;
  - work at the same time: other loops, other issues that change main;
  - the repository: submodules, nested checkouts, renames, long histories;
  - the system: another OS, another git version, long paths, a file system that does not tell upper and lower case apart;
  - a run started again, and a run stopped in the middle.
- In round 01, every contract point about behavior gets a mutant. Points about text, documents or configuration need none. Later rounds keep the rule they have now.
- Each finding says its kind: normal use, forced failure (the auditor made a tool or file fail), or rare system. The kind is information only; the priority rules stay.
- Later rounds and the lead work as now. No new questions to the person.
- Text in Basic English.

## Done when

- `loop/roles/auditing.md` and the report template, if it lists the report parts, have the list, the round 01 mutant rule and the kind of a finding.
- The gates from the README pass.


## History

- 2026-12-09 06:00:46 UTC approved
- 2026-12-09 06:09:40 UTC submitted for review by dev
  summary: round 01: add round 01 audit checklist, mutant rule and finding kind
- 2026-12-09 06:35:40 UTC closed: accepted in round 01

## Notes

- 2026-12-09 06:35:40 UTC closer: code commits: 7c9408f5fc9254bdc1e8dca374bdbf7e910b2c52 1c9e7dd1c982869bc501164feef9ef625a4e2b4a

