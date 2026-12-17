# Contract audit: B190

## Verdict

changes needed

## Findings

### CA1 (P2) No auditors choice for an issue past preparation with no full preparation note

- Owner: designer
- Where: design V2 rows `preparation` and `auditors` (changed "When"),
  decision 10; architecture decision 15; issue "Visible behaviour" (the
  preparation note point).
- Problem: the engine needs `auditors lead` or `auditors extra` for every
  review round (decision 9). V2 gives the `preparation` stop only for an
  open issue or one claimed by the designer, architect or contract
  auditor, and the `auditors` stop only when the note names all three
  choices. An issue already at the dev, lead or close step (status
  `review`, or claimed by `dev`; `status::next_step_kind`,
  `src/loop/status.rs:696-727`) with no preparation note, or with an
  older note such as `preparation: the issue was already claimed`
  (written today for issues claimed by another name,
  `loop/roles/supervisor.md` step 1), gets neither stop. So the auditors
  of `work ID` or `navigate cruise ID` on a loop started by hand are not
  defined. Architecture decision 15 says the opposite of V2: any last
  note with fewer choices "gives the stop `preparation`", with no status
  condition; and a `prepare` answer there must give designer, architect
  and contract audit choices that no longer matter.
- Reproduce: take an issue in `review` whose last preparation note is
  `preparation: the issue was already claimed` (or no note); run
  `blt-loop work ID`; look up the stop in V2 (none) and in architecture
  decision 15 (`preparation`).
- Expected: V2 names the stop for this case (for example: `auditors`
  whenever the next step is the developer or the lead and no full note
  gives the auditors; its answer writes a note the parser counts, with
  the three choices as `done by hand` or copied when known), and
  architecture decision 15 says the same.

### CA2 (P3) Where the parser reads the three choices is not said

- Owner: architect
- Where: architecture decision 15 ("A preparation note counts only when
  it names all three choices"; "their results for a full note do not
  change").
- Problem: `review_role::prepared_for` (`src/loop/review_role.rs:515-525`)
  searches the whole note, reason included; `status::prepared_audit`
  (`src/loop/status.rs:90-106`) reads only the text before the first `:`
  after `preparation: `. A reason such as `the designer needed no
  change` or `architect not needed later` can then make a note count or
  change a choice.
- Reproduce: apply `prepared_for("architect", ...)` to
  `preparation: designer needed, contract audit needed: architect not needed later`.
- Expected: decision 15 says all choices (and the auditors part) are read
  only from the text between `preparation: ` and the first `: `.

### CA3 (P3) End of a run: restart rule and `work` end lines

- Owner: architect
- Where: architecture decisions 1 and 7; design decision 20, V4; issue
  "Visible behaviour" (ended run).
- Problem: decision 1 says a waiting command or `answer` starts the
  driver again when it is gone; after a normal end (decision 7) the
  driver is gone too, and decision 1 does not exclude a run with the end
  mark. Also the issue says the last `session wait ID` prints "the end
  lines and `Next: none`", but V4 and T8 give end lines (`Run ended:`)
  only for cruise; for a `work` run only "the end of the run with the
  report".
- Reproduce: read decisions 1 and 7 for a run that ended normally; read
  V4 for the lines of the last `session wait ID`.
- Expected: decision 1 says a run with the end mark is never started
  again; V4 (designer) names the end lines of a `work` run, or the issue
  says `Run ended:` is cruise only.

## Sources

- Checked findings of the last audit: CA1 fixed (design decision 6,
  architecture decision 15); CA2 fixed (design decision 19, V2
  `not ready`, architecture decision 6); CA3 fixed (V3, T5, decision 10);
  CA4 fixed (decision 20, V1 "Ended, not read", V4, architecture
  decision 7); CA5 fixed (architecture decision 16, issue "Done when");
  CA6 fixed (decision 21, Interactions 3, architecture step 6); CA7 fixed
  (architecture decisions 2 and 3).
- Read: `blt show B190`; `git diff .blt/docs/4d57c11e32/design.md`;
  `.blt/docs/4d57c11e32/architecture.md` (not tracked, read whole);
  `contract-audit-prev.md`; `AGENTS.md`.
- Code read: `src/loop/status.rs` (`prepared_audit`, `preparation_note`,
  `next_step_kind`), `src/loop/review_role.rs` (`prepared_for`),
  `src/loop/work.rs` (`record_supervisor`, lines 79-90),
  `src/loop/close.rs` (`run`, lines 1940-2045), `src/loop/cruise.rs`
  (step match), `loop/roles/supervisor.md`; grep for `"supervisor"` and
  `"navigator"` in `src/`.

## Not verified

- No probe was run; the findings follow from the text and code read.
- Text of the architecture that did not change since the last audit
  could not be told apart (the file is not tracked); it was read for P1
  findings only, and none was found.
