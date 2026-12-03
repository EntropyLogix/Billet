# Audit: B73, round 01 (lead)

## Verdict

changes needed

## Code state

matches the handoff (HEAD 5c72041cec9bfbf8c146376a45170956140a3c0e diff 9a84b3ed4161 untracked e69de29bb2d1)

## Findings

### lead-1 (P2) Ambiguous text in loop/roles/lead.md

- Where: loop/roles/lead.md:3,5-7,12-14
- Problem: Shortening `lead.md` for the 250-word limit broke clarity and one meaning (`AGENTS.md` Basic English rule and B73 contract). Step 1 (`add a finding if missing or not done with no good reason`) can mean one finding when the section is missing instead of a finding for each ID in `Contract notes:`. Line 3 and step 3 (`List contract or scope points with your advice; record answers.`) dropped `the person` and `one short list of every`, so it does not say who gets the list. Step 4 (`changes (ID, place, change, evidence)`) dropped completion meaning from `evidence`.
- Reproduce: Read `loop/roles/lead.md:3-15` and compare with B73 (`The lead makes a finding for each one that is missing, or not done with no good reason.`) and `AGENTS.md`.
- Expected: Simple Basic English under 250 words with one clear meaning: step 1 adds a finding for each ID in `Contract notes:` that is missing from `Contract notes` in `{{HANDOFF}}` or `not done` with no good reason; step 3 gives the person one short list of every contract or scope point with advice and records answers; step 4 states each change needs ID, place, exact change, and proof it is done.

### lead-2 (P3) Repeated block and unclear wording in loop/roles/supervisor.md

- Where: loop/roles/supervisor.md:56-77
- Problem: Step 2 repeats the same ~35-word fix-and-audit rule under `before the third contract audit` and again under `one more audit`, using extra tokens (`AGENTS.md` Basic English rule). Under `one more audit`, `ask what to do first` is unclear after the person already answered `one more audit`.
- Reproduce: Read `loop/roles/supervisor.md:56-77`.
- Expected: State the fix-and-audit rule (including the change-by-hand case) once in simple Basic English with fewer tokens, and refer to it from `one more audit` without `ask what to do first`.

### lead-3 (P3) Lost clarity and non-Basic words in loop/roles/dev.md and loop/roles/architect.md

- Where: loop/roles/dev.md:8,28-35, loop/roles/architect.md:18-19
- Problem: In `dev.md`, shortening dropped `required` (line 8), dropped `contract or decision` before `item` (line 28), changed `After the last check` to `Last` before `fingerprint` (line 34), and kept non-Basic `omit` (line 33). In `architect.md:18-19`, `internal` is non-Basic and repeats step 4's `How the code does it is for the developer.`
- Reproduce: Read `git diff -- loop/roles/dev.md loop/roles/architect.md` against `AGENTS.md`.
- Expected: Simple Basic English under 350 words for `dev.md` that keeps `required` checks, names contract or decision items, says to run `fingerprint` after the last check, replaces `omit` with a simple word, and uses simple Basic English in `architect.md:18-19` without `internal`.

## Verified claims

- Gates passed in `/config/workspace/Billet-b73`:
  - `sh -n loop/bin/loop` -> exit 0
  - `cargo fmt --all -- --check` -> exit 0
  - `cargo clippy -q --locked --all-targets -- -D warnings` -> exit 0
  - `cargo test -q --locked --lib --test cli` -> exit 0 (11 lib, 197 cli, 0 failed)
  - `cargo +1.89 test -q --locked` -> exit 0 (11 lib, 0 bin, 197 cli, 0 doc, 0 failed)
- Handoff evidence verified by reading `loop/` diffs and `tests/cli.rs` assertions (`12948-12999`, `13006-13012`, `13046-13097`, `13118-13129`, `12534-12590`, `12785-12825`, `13134-13433`, `7735-7747`, `7994-8060`).
- Word counts verified: `loop/roles/dev.md` 339 words (< 350), `loop/roles/lead.md` 246 words (< 250).
- Probes in temporary directory (deleted after):
  - Probe 1 (`accepted with notes` end-to-end with only P3 findings): passed (`status`, `dev`, handoff `## Contract notes`, and `lead` outputs matched).
  - Probe 2 (3-audit `contract-audit-prev.md` chain, `go to dev` takeover, and `prev` hidden from `dev`/`lead`): passed.
  - Probe 3 (`decision.md` with `accepted with notes` refused by `close`): passed (`not accepted: accepted with notes`).
- Mutants in temporary copy (deleted after, all 5 killed):
  - Mutant 1 (`verdict()` places `accepted` before `accepted with notes`): killed by `loop_contract_audit_verdicts_and_contract_notes` (`tests/cli.rs:12949`).
  - Mutant 2 (`contract_notes_ids()` omits `accepted with notes` branch): killed by `loop_contract_audit_verdicts_and_contract_notes` (`tests/cli.rs:12967`).
  - Mutant 3 (`role_contract_audit()` omits copying `changes needed` report to `contract-audit-prev.md`): killed by `loop_contract_audit_verdicts_and_contract_notes` (`tests/cli.rs:13059`).
  - Mutant 4 (`contract_audit_limit()` returns `4 + extra_n`): killed by `loop_contract_audit_limit_and_person_answer` (`tests/cli.rs:13182`).
  - Mutant 5 (`role_dev()` drops `contract_audit_decision() = 'go to dev'` guard): killed by `loop_review_loop` (`tests/cli.rs:7521`).
- Points without mutants and why: role prompts, templates, `loop/README.md`, and Basic English or word-count checks (text and document points); `go to dev` takeover refusal and `decision.md` `accepted with notes` safety were checked by probes.

## Not verified

None.
