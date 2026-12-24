# Contract audit: B296

## Verdict

changes needed

## Findings

### CA1 (P2) Proposal defaults have no classification rule

- Owner: architect
- Where: Issue `What must change` point 2, exact form [4], architecture decision 14
- Problem: The default proposals depend on "private talk" and "project work that is in the notes", but the contract never defines how a part or message is classified. A message may contain both kinds of text, and a project part may be absent from the notes. The role and its tests therefore cannot determine the required `Proposal:` value or when to use `mixed`.
- Reproduce: Use a day whose navigator message contains a private answer and a project update, with neither part separately marked in the day file. Run `navigate compact DAY` and apply the stated defaults.
- Expected: Define the classification inputs and the deterministic rule for `whole`, `pointer`, and `mixed`, or state that these defaults are only a navigator proposal and are not an acceptance criterion.

### CA2 (P2) `--full` grammar and loaded-state transitions are undefined

- Owner: architect
- Where: Exact form [12], architecture decision 12
- Problem: The contract says `--full` may go with one selector but does not say whether bare `navigate load --full` is valid or whether the selector may appear before `--full`. It also does not define whether a day loaded through a compact file is considered loaded after `--full`, or whether a later normal load must reload it in compact form.
- Reproduce: Load a day with a compact file, then run `navigate load --full`, `navigate load`, and `navigate load --full --today` in separate fresh and existing sessions.
- Expected: Specify the accepted argument forms and the loaded-state transition for full versus compact loads, including the output lists and `Total` in each sequence.

### CA3 (P2) Draft text has no escape for quote-marker lines

- Owner: architect
- Where: Architecture decision 5 and decision 6, exact form [5] and [6]
- Problem: Every `Quote:`, `From:` and `To:` line inside `Text:` is syntax. The contract gives no way to represent a literal navigator sentence that starts with one of those prefixes. Such text is either parsed as a quote, rejected, or silently changed, so the draft cannot preserve all valid navigator text.
- Reproduce: Submit a draft whose short text contains the literal line `Quote: this is ordinary text`, followed by another line, and no quote marker intended by the navigator.
- Expected: Define an escaping or length-delimited representation for literal text, and require round-trip preservation of it in the draft and compact file.

### CA4 (P2) Section validity checks are not specified

- Owner: architect
- Where: Architecture decision 3 and decision 6, exact form [3] and [6]
- Problem: Sections are required to be ordered, non-overlapping ranges from one day file, but the draft contract only enumerates line-form and quote checks. It does not say which errors are refused for reversed ranges, overlapping or duplicate ranges, IDs from different day files, or a section that leaves an already covered part assigned twice. The coverage requirement cannot be verified without these rules.
- Reproduce: Submit a draft with two sections whose ranges overlap, or with `FROM-ID` from one day file and `TO-ID` from another. Then run `navigate compact DAY --draft` and `--write`.
- Expected: Define each invalid-range check, its refusal text, and the guarantee that the old draft remains unchanged and no compact file is written.

### CA5 (P2) Quote byte extent is ambiguous

- Owner: architect
- Where: Architecture decision 2 and decision 5, exact form [2] and [5]
- Problem: Part IDs include a part's raw heading and text, while a quote takes the "whole text of a kept part" or a piece "in the part". The contract does not state whether the heading, the separator newline, and the final newline belong to the quoted bytes, or whether `From` and `To` may match heading bytes. The required leading-space, trailing-space, multibyte, and heading-line tests therefore have more than one valid result.
- Reproduce: Quote a part with leading and trailing spaces and a body line that looks like a day-file heading. Compare the bytes copied to the compact file and to the load output.
- Expected: Define the exact byte interval for a whole part and a piece, including newline ownership and the searchable region for `From` and `To`, then use that definition for ID validation and load fallback.

### CA6 (P2) Refreshing day files conflicts with the no-change rule

- Owner: architect
- Where: Issue `What must change` point 7 and exact form [8], compared with exact form [10]
- Problem: Point 7 says day files are never changed by compact, but [10] says every `navigate compact` command writes the day files again as `load` does. A transcript changed since the last load can therefore alter a day file during `--draft`, `--write`, or `--drop`, even when compact itself writes no day-file content.
- Reproduce: Change the registered transcript after a day file was written, then run `navigate compact DAY --write` with a valid draft. Observe that the command refreshes the day file before writing the compact file.
- Expected: State whether refresh is an allowed exception to the no-change rule, or make compact commands read existing day files without rewriting them. Define which snapshot supplies the IDs used by the draft.

### CA7 (P2) Re-drafting an old compact has incomplete coverage rules

- Owner: architect
- Where: Architecture decision 9, exact form [9]
- Problem: When an existing compact has a missing part ID, the contract says to leave that section out and name it, then says to propose sections for parts after the last covered part. It does not define what happens to parts before or between invalid sections, how their topics and proposals are chosen, or how a changed quote in an otherwise valid section is handled. A new draft can therefore omit parts or discard prior choices without a deterministic rule.
- Reproduce: Make a compact with three sections, remove the middle part from its day file, and add a new part before the last section. Run `navigate compact DAY` with no draft.
- Expected: Define the draft sections and default proposals for every uncovered run, and state whether invalid sections are copied, dropped, or reconstructed after quote validation, while preserving the no-part-disappears rule.

## Sources

- `blt show B296`
- `.blt/docs/4fa74a6e23/architecture.md`
- `.blt/docs/4039a74758/architecture.md`
- `src/loop/navigate/talk.rs`
- `src/loop/navigate/load.rs`
- `src/loop/navigate.rs`
- `loop/roles/navigator.md`
- `AGENTS.md`

## Not verified

- No B296 implementation exists yet, so runtime behavior and tests for the proposed command are not available.
