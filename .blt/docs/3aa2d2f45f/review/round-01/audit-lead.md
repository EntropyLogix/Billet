# Audit: B118, round 01 (lead)

## Verdict

changes needed (2 findings, both P3: missing tests; product code is right).

## Code state

Matches the handoff (HEAD 3756530, diff e68c1e37fc4c, untracked 582d239788ae).
No other auditor reports.

## Findings

### lead-1 (P3) No test for a renamed file (previous_filename)

- Kind: normal use
- Where: src/loop/receive/list.rs (`previous_filename` branch in `list_pr_issue_keys`)
- Problem: the handoff claims `previous_filename` is read. No test covers it.
- Reproduce: in a copy, change the branch to `if let Some(prev) = None::<&str>`; run `cargo test --test cli loop_receive_lists`: 2 passed.
- Expected: a test with a renamed `.blt/` file whose old path names the issue; the mutant fails it.

### lead-2 (P3) No test for a pull request that changes more than one issue

- Kind: normal use
- Where: src/loop/receive/list.rs (`keys.join(",")` in `list`)
- Problem: the output for many issues is not tested.
- Reproduce: change `keys.join(",")` to `keys[0].clone()`; same run: 2 passed.
- Expected: a test with two issue paths; it asserts the printed keys.

## Verified claims

- Gates: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --locked`: all passed (run by me; 618 + 57 + 23 + 14 passed).
- Empty list, issue and no-issue lines, filters, takes nothing: tests read at tests/cli.rs:41465-41556; assertions match the handoff.
- `blt-loop receive --audit-only` (no N) still refuses with usage, code 2: checked by a probe (built binary, new git repo).
- `receive` in a repo with no origin: stops with "there is no remote origin", code 2: probe.
- Mutants (copy in a temp dir, tests `loop_receive_lists*`):
  - fork flag dropped: caught. `state` check dropped: caught. base ref check dropped: caught. `no issue` branch dropped: caught.
  - `previous_filename` dropped: NOT caught (lead-1). Many keys cut to first: NOT caught (lead-2).
  - `full_name != repo` and base repo check set to true: not caught; equivalent for this API (the fork flag and the pulls endpoint of this repo already decide it), so no finding.
  - Text and document points: no mutants.
- First-round cases:
  - missing/unreadable/empty files: not used here, because the command reads no local files except git config.
  - failure in the middle: not used here, because the command writes nothing (the test asserts state, lock and worktrees are unchanged).
  - parallel work: not used here, because it holds no lock and changes nothing.
  - submodules, renames, long histories: renames covered by lead-1; the others are not used here, because only gh data is read.
  - another OS, case-insensitive file system: not used here, because no path is made.
  - run again or stopped: checked by reading: nothing is left behind; the temp dir is the common receive one.

## Not verified

- A real `gh` on GitHub (more than 100 pull requests or files): the fake `gh` only. Confirm with a real repository.
- The PATH blt is 1.5.1, older than the skill (1.5.2); the probes ran past that warning.
