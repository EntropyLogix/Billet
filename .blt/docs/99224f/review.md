# Review: text for agents (B74)

Line numbers are of the files before the change (base `2c0769c`).

## Conflicts

| # | Where | Conflict | Choice |
| --- | --- | --- | --- |
| C1 | `loop/roles/auditing.md:5-8` against `loop/roles/lead.md:4-28` | "Read only: change no documents or Billet state", but the lead writes `decision.md` and runs `blt note`, `blt update`, `blt rework`; every auditor writes its report. | The code gives each auditor a `Write:` file and the lead a decision file. Final text: "Change no code, tests, documents, configuration or git state, except the files under `Write:`: other auditors use the working tree at the same time, and the fingerprint must stay the same." The registry rule stays in `common.md` (**Billet**), so this sentence does not name it. |
| C2 | `loop/SKILL.md:41-43` against `loop/roles/common.md:3-4` | SKILL: reply in the language of the issue description, or the person's. common: talk in the person's language. Not the same when the person has not written (a supervised session). | One rule in `SKILL.md`: reply in the person's language; before they write, in the language of the issue description. Loop documents: language of the issue description. |
| C3 | `src/check.rs:816`, `src/check.rs:470` against `src/instructions.rs:17,20` | `blt check` told the reader to run `blt dep rm`; the workflow says: use `blt dep rm` only to undo your own mistake, and do not remove dependencies to unblock work. | `blt check` does not remove links. The hints now say "a person restores ... or runs `blt dep rm`" and "a person removes one link". |
| C4 | `loop/roles/supervisor.md:12-14` | It quotes a rule "never start a role yourself" that no text has in these words. | The exception stays only in `SKILL.md:30-32`, which every role reads. |

## Rules said twice

| # | Places | Kept in | Removed from |
| --- | --- | --- | --- |
| R1 | Language, "keep code, commands, names, paths ... as printed" and "add no sections": `SKILL.md:37-43`, `common.md:3-6`, `supervisor.md:7-9`, `archivist.md:10-11`, `archive-audit.md:7-8`, `config.md:11-12` | `SKILL.md` (**Language**), with every item of the old keep lists (code, commands, names, paths, IDs, report numbers, verdicts, quoted output, template headings) and "add no sections"; nothing dropped | all others |
| R2 | Order of rules: `common.md:11-12`, `supervisor.md:9-10`, `config.md:12-13` | `SKILL.md` (**Order of rules**) | all others |
| R3 | Refusal of blt-loop: `SKILL.md:23-24`, `common.md:33-34`, `invoke.md:20-21`, `archivist.md:31-32` (other refusals) | `SKILL.md` (**Refusal**) | all others; `archivist.md` keeps its own rule for a refused summary |
| R4 | Supervisor may start the roles of one issue: `SKILL.md:30-32`, `supervisor.md:12-14` | `SKILL.md` | `supervisor.md` |
| R5 | Archivist may write the summaries and run `Finish:`: `SKILL.md:33-34`, `archivist.md:5-7` | `archivist.md` | `SKILL.md` |
| R6 | Run `status` at the end: `common.md:37-39`, `dev.md:22-23`, `dev.md:38` | `common.md` (**Next step**) | `dev.md` |
| R7 | "Translate the explanation; keep the command": `common.md:39` | `SKILL.md` (R1): reply in the person's language, keep commands as printed; nothing dropped | `common.md` |
| R8 | Only the developer changes code: `common.md:14-15`, `lead.md:3`, `designer.md:6-7`, `architect.md:5-6`, `closer.md:16` | `common.md` | the others; `closer.md` keeps "if code, tests or documents need a change, stop" |
| R9 | Approving and closing are for people: `common.md:25-26`, `designer.md:7`, `architect.md:6`, `lead.md:28` ("Never run `blt close`"), `dev.md:9` | `common.md` | the others; `dev.md` keeps that a person tags and publishes |
| R10 | Write only the report: `contract-audit.md:4`, `contract-audit.md:25-26`, `common.md:13` | `common.md` (`Write:`) | `contract-audit.md` |
| R11 | Auditors change no status: `audit.md:10-11`, `auditing.md:5-6` | `common.md` (Billet) | `audit.md`, `auditing.md` |
| R12 | Temporary directory, delete at the end: `common.md:15-16`, `auditing.md:21-22,32-33` | `common.md` | `auditing.md` |
| R13 | Large work in one issue, proposals, blockers: `instructions.rs:17`, `architect.md:28-35` | `instructions.rs` (every session) | `architect.md` keeps only the `## Steps` rule |
| R14 | Closer steps that are done are left out, numbers stay: `closer-main.md:5-7`, `closer-branch.md:3-5`, the `Start:` header | `closer.md` (**Stop rule**) and the `Start:` header | both step files |
| R15 | No rebase, merge or removal in the main checkout: `closer-main.md:3-4` and the `Mode:` header | the `Mode:` header | `closer-main.md` |
| R16 | Report at the end of the closer: `closer-main.md:20-22`, `closer-branch.md:32-34` | `closer.md` (**At the end**) | both step files |

Kept on purpose:
- `closer-main.md` and `closer-branch.md` both have a **Finish** step. Only one of them is in an output, and each step list needs it with its number.
- `templates/handoff.md:20` (the `Fingerprint:` line) and `dev.md` step 4. The template line is a field that the developer replaces.
- `blt help add` and the workflow both say when to use `--proposed`. Help is also for people who do not read the workflow.
- `archivist.md` and `archive-audit.md` both say "run `blt` commands as printed". They do not get `common.md`.

## More than one meaning

| Where | Before | After |
| --- | --- | --- |
| `contract-audit.md:14` | "A new finding in text that did not change must be P1." (P1 by force, or only P1?) | "In text that did not change, report only P1 findings." (B73 contract) |
| `lead.md:11` | "Give every point a verdict." | "Give every finding of every report a verdict." |
| `lead.md:17` | "No handoff in `Code:`: add ..." | "If `Code:` says the handoff is missing, add ..." (the `Code:` text of `code_state`) |
| `dev.md:3-4` | "For fixes, read `DECISION` and contract" | "In rework, also read `DECISION`." |
| `supervisor.md:38` | "Work done by hand, from the header lines" | "Work already done (`done by hand` in the note below), from the header lines" |
| `supervisor.md:87-88` | "line of wait" | "line that wait printed" |
| `instructions.rs:17` | "Work that must be done before your issue, and that already has an issue or is outside your issue, is a separate issue and a blocker." | "Work that must be done before your issue is a blocker when it has its own issue or is outside your issue." |
| `instructions.rs:26` | "A person's refusal is final. Do not retry it in a shell." | "If a person refuses a call, do not retry it in a shell." |

## Length

Words that change nothing were removed: "The person already wants this issue, so" (`designer.md`, `architect.md`), "Developers take this note as a sign that the issue was looked at" (`architect.md`), "and do not link it as a part" (`architect.md`, no parts exist), "Write only REPORT" (`contract-audit.md`).

## Help and messages

`blt help` and `blt help CMD` for every command, the `blt-loop` usage, the `Next:` lines of `loop/bin/loop` and the hints in `src/*.rs` that tell the reader to run a command were read for conflicts with the rules above. Only C3 was found. `loop/bin/loop` did not change. The length (order 4) of the refusal messages of `loop/bin/loop` and of the error messages in `src/*.rs` is out of scope by the contract ("Change": "The length (order 4) of the refusal messages of `loop/bin/loop` and of the error messages in `src/*.rs` is out of scope.").

## Size in bytes

| File | Before | After |
| --- | ---: | ---: |
| `src/instructions.rs` | 5561 | 5502 |
| `loop/SKILL.md` | 2979 | 3207 |
| `loop/roles/common.md` | 2350 | 1755 |
| `loop/roles/dev.md` | 2163 | 2103 |
| `loop/roles/audit.md` | 451 | 414 |
| `loop/roles/auditing.md` | 2528 | 2500 |
| `loop/roles/lead.md` | 1576 | 1570 |
| `loop/roles/contract-audit.md` | 1515 | 1394 |
| `loop/roles/closer.md` | 1567 | 1761 |
| `loop/roles/closer-main.md` | 1120 | 802 |
| `loop/roles/closer-branch.md` | 1920 | 1603 |
| `loop/roles/designer.md` | 2042 | 1911 |
| `loop/roles/architect.md` | 2524 | 1938 |
| `loop/roles/supervisor.md` | 6044 | 5649 |
| `loop/roles/supervised.md` | 577 | 577 |
| `loop/roles/invoke.md` | 1881 | 1795 |
| `loop/roles/invoke-off.md` | 415 | 415 |
| `loop/roles/archivist.md` | 1911 | 1752 |
| `loop/roles/archive-audit.md` | 1284 | 1186 |
| `loop/roles/config.md` | 4284 | 4131 |
| `loop/templates/*.md` (7 files) | 1322 | 1322 |
| `src/check.rs` | 28562 | 28583 |
| `loop/bin/loop` | 145742 | 145742 |
| other `src/*.rs` | not changed | not changed |

Roles and `SKILL.md` together: 39131 before, 36463 after. `SKILL.md` grew because R1, R2 and R3 moved into it, out of six role files.
