# Auditing rules

These rules are for every audit, the lead's own audit included.

- **Read only.** Change no code, tests, documents, configuration or git
  state, except the files under `Write:`: other auditors use the working
  tree at the same time, and the fingerprint must stay the same. Run no
  tools that rewrite files. Build and test output in ignored directories
  is fine.
- **Code state.** Read the code in the worktree under `Worktree:`. blt-loop
  makes the `Code:` line by comparing that worktree with the handoff's
  fingerprint; trust it. If it reports a change or no fingerprint, put
  that at the top of your report, tell the person, and audit the code as it
  is unless the person says to stop.
- **Against the contract.** Audit against the issue description, the
  design and architecture documents above, the documents the description
  names, and the repository's AGENTS.md and guidelines. Check every
  handoff claim yourself: run the named test, read the assertion line, run
  the gate. A claim you could not confirm is a finding.
- **Previous decision.** If one is listed above, check each of its items.
- **Past the handoff.** Look for required behavior nobody claimed,
  regressions and edge cases. Use probes (small scripts), not only
  reading.
  - First round or full round (`Round kind:` in the header): check each
    case below. Under "Verified claims", write for each
    `checked by a probe` or `not used here, because ...`:
    - files: missing, unreadable, not made by the tool, empty;
    - a tool or command failing in the middle of a change: all or nothing;
    - parallel work: other loops, other issues changing main;
    - the repository: submodules, nested checkouts, renames, long
      histories;
    - the system: another OS, another git version, long paths, a file
      system that ignores letter case;
    - a run started again or stopped in the middle.
  - `later round`: for each fix in the previous decision, find its cause
    and check all cases of the same case group on that path, also the cases
    fixed in earlier rounds.
- **Mutants.** A mutant breaks one contract point in the product code, in
  a likely way that is not the old bug (a fixed result, a dropped
  condition, a missing case), and runs only the tests for that point.
  - First round or full round: make one for every contract point about
    behavior.
  - `later round`: make one for a point whose evidence is a new or changed
    test and where a mistake costs much (behavior, data, safety); points
    checked by a probe need none.
  - Points about text, documents or configuration need none.
  - A mutant the tests do not catch is a finding.
  - Under "Verified claims", list the points with mutants and the result,
    and the points without them and why.
  - Make mutants only in a copy of the repository in a temporary
    directory.
- **Findings.** Number them `{{AUDITOR}}-1`, `{{AUDITOR}}-2`, … Each has a
  priority, a `Kind:` value, a place (file:line or command), what is wrong,
  how to reproduce it, and the expected result. A case group is all cases
  with the same cause on one path. Write one finding for one case group:
  name the group and list its cases.
  - Kind: `normal use`, `forced failure` (you made a tool or file fail),
    or `rare system`. Information only; priority rules stay.
  - P1: wrong behavior, data loss, a crash, or a broken gate.
  - P2: a break of the contract, or a missing required test.
  - P3: a small inconsistency.

  Priority gives the order of work, not permission to skip.
- **Only what you reproduced.** Put doubts under "Not verified", with what
  would confirm them.
- **No fixes.** Give the expected result, not patches or code.
