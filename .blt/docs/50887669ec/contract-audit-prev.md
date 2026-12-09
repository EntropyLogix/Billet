# Contract audit: B129

## Verdict

changes needed

## Findings of the last audit

- CA1: fixed. Contract Done when 3, first item, and architecture.md P5,
  Steps 2 and 13, R5 now give the 1.5.0 rule of B138 option A. Checked
  against `loop/bin/loop` 545-600 (`active_supervisor_run`,
  `session_open_role_allowed`, `open_optional_next`) and 477 (extra
  auditors left out when the run has no `audit-` row); every profile row
  has designer, architect, dev, lead, closer (`ROLES_FILTER`, 4221-4232).
- CA2: fixed. Done when 7 and 9, A7, Goal, Affected code, Step 14 check
  and the last Risks line follow Q2. The `install.ps1` line: see "Checked"
  below.
- CA3: fixed for commits (G4, Done when 2). The new text has a gap for
  other object ids: CA1 below.
- CA4: fixed. Change, Approach 1, G2, Step 0 and the Steps header agree:
  each stage records its own goldens from `v1.5.0`; stage 0 only the
  sample case.
- CA5: fixed. G4 lists durations and token counts; the old R8 (B108) is
  gone; the Q lines point to "Decided by the person".
- CA6: fixed. Contract Change, last item; A10.
- QA, QB: in the contract ("Decided by the person") and in the Steps
  header, with the same meaning. The added details (stage 0 diff since the
  branch base; in the final audit the developer changes nothing unless the
  lead asks) follow from Q3 and QB.

## Findings

### CA1 (P2) The id rule has no place for blob and tree ids

- Where: architecture.md G4 ("A Git object id (full or short) becomes a
  token that says which commit it is ... An id that has no name fails the
  case"); contract Done when 2.
- Problem: 1.5.0 prints and writes Git object ids that are not commits.
  `fingerprint` prints `HEAD <commit> diff <12 hex> untracked <12 hex>`;
  the last two are blob ids of `git hash-object` (`loop/bin/loop`
  883-897). The closer documents keep `Change` (a blob id, 1574) and
  `Change tree` (a tree id, 1612-1613). Read as written, G4 gives these ids
  no commit name, so every `fingerprint` golden (Step 1), handoff check
  golden and closer golden fails. The developer must change the rule or
  stop and ask. Also, `sync`, `contribute` and `receive` cases have more
  than one repository (upstream, fork); G4 says only "the case
  repository".
- Reproduce: read G4; run `blt-loop fingerprint` in any repository with a
  change; the `diff` id is a blob, not a commit.
- Expected: G4 and Done when 2 say: only commit ids get `<commit:...>`
  tokens, from the names and refs of every repository of the case; blob
  and tree ids (fingerprint `diff` and `untracked`, closer `Change` and
  `Change tree`) are content hashes and are not changed: the recipe fixes
  the content they hash.

## Checked

- `install.ps1` line 88 changes from `blt-loop needs Git Bash or WSL. To
  install it, run this in Git Bash:` to `To install blt-loop, run this in
  Git Bash:`. This is inside "no new behavior": after the port the old
  sentence is false (Done when 6, approved before the port plan: blt-loop
  runs on Windows without Git Bash); Done when 9 asks for it; the install
  way, the files and the `Next:` line stay as in 1.5.0 (Q2); it is
  `install.ps1` text, not blt-loop output. No question for the person.
- Changed text with no new conflict: Goal, P5, P6, A7, A10, G2, G4
  (durations), Approach, Affected code, Steps header, Steps 0-2, 13, 14,
  R5, R8; contract Change, Done when 2, 3, 7, 9.

## Sources

- `blt show B129` (contract, notes); `git diff .blt/open/50887669ec.md`
  (contract changes since the last audit); `.blt/docs/50887669ec/architecture.md`;
  `.blt/docs/50887669ec/contract-audit-prev.md`.
- `loop/bin/loop` (same as `v1.5.0`: `git diff --stat v1.5.0 HEAD -- loop
  src tests install.ps1 install.sh` is empty): 462-600, 883-897,
  1574-1613, 2018, 2438-2447, 4221-4232, 4316-4377, 7851-7965.
- `install.ps1` 78-90; `rg 'Git Bash|WSL'` in `README.md`,
  `loop/README.md`, `install.sh`, `loop/install.sh`.

## Not verified

- No probes run; this audit reads text and code only.
- Whether `Change tree` ids are the same in two runs of one recipe
  (`code_tree` was not read in full).
- The Git Bash install on Windows (A6, `bin/loop` running `bin/loop.exe`,
  the `blt-loop` link): R8 leaves it to the person.
