# Audit: B296, round 03 (lead)

## Verdict

changes needed

## Code state

The handoff fingerprint matches the worktree (`HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff a203154bfd02 untracked e281540312c6`). The changed files and new compact implementation are present in `/config/workspace/Billet-b296`. No audited file changed during this audit.

## Reports used

I used `.blt/docs/4fa74a6e23/review/round-03/audit-gate.md`. Its three findings were checked against the worktree and the contract. The gate report is finished, so no wait was needed. I also checked the round-03 handoff, the round-02 decision, the architecture, the contract audit and the navigator points.

## Findings

### lead-1 (P2) The stored contract still has the old `Loaded before` form

- Kind: normal use
- Where: B296 exact form [13], `cd /config/workspace/Billet && blt show B296` line 69.
- Problem: The contract still says that a day read or loaded through its compact file is `YYYY-MM-DD (N KB, compact)` and that `Loaded before` uses the kept form. It does not contain the person's approved rule that the compact mark comes from the loaded-days file, that a kept compact day has the current size without `--full`, and that `--full` prints `YYYY-MM-DD (compact)` without a size. The code, README and tests use the approved rule, so the registry contract disagrees with the delivered behavior.
- Reproduce: `cd /config/workspace/Billet && blt show B296 | rg -n 'In the lists|Loaded before|Size of a day'` prints the old wording. The round-02 decision records the approved replacement text.
- Expected: Exact form [13] contains the approved replacement text so the contract, README, tests and implementation agree.
- Verdict for gate-1: confirmed, changes needed.

### lead-2 (P3) The top-level navigate usage has different compact option spacing

- Kind: normal use
- Where: `src/loop/help.rs:37`, `NAVIGATE_USAGE`.
- Problem: The top-level usage prints `compact [YYYY-MM-DD] [--draft|--write|--drop]`, while the compact command usage and README print `[--draft | --write | --drop]`. Done requires README, help and usage texts to agree.
- Reproduce: `/config/workspace/Billet-b296/target/debug/blt-loop navigate --nonsense` prints the no-space form. `src/loop/help.rs:396` and `src/loop/text.rs:146` print the spaced form.
- Expected: Both usage outputs use the same spaced option form, with a test covering the top-level usage line.
- Verdict for gate-2: confirmed, changes needed.

### lead-3 (P3) Refused `load` omits existing draft notices

- Kind: forced failure
- Where: `src/loop/navigate/load.rs:349` and `src/loop/navigate/load.rs:465-488`, `load_refused`.
- Problem: `load` computes draft notices, but the write-error path calls `load_refused` with only warnings. The refusal therefore omits `Draft of a compact: ...` even when a draft exists. Exact form [14] requires `load` and `load --list` to print the notice for each draft after warning lines.
- Reproduce: The gate report's forced-failure probe creates a stored draft, makes the load file path a directory, and runs `blt-loop navigate load --days 2`. The command exits 2 with only the load-file refusal and no draft notice. Code review confirms that `load_refused` receives no notices.
- Expected: The refusal prints the draft notice after warning lines, and a forced-failure test covers a draft that exists.
- Verdict for gate-3: confirmed, changes needed.

## Contract and scope advice

- Points 1 through 7 and the behavior already covered by point 8 are implemented and covered by the handoff tests. Keep them.
- Point 8 needs the approved `Loaded before` wording in the B296 registry before this issue can be accepted.
- Help and usage text must use one compact option spelling.
- Refused `load` must preserve the draft notice required by point 6 and exact form [14].
- No new contract text was approved in this supervised session. The round-02 approved replacement remains the text to record.

## Verified claims

### Gates and named tests

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0.
- `cargo test -q`: exit 0, with 14 unit tests, 191 binary tests, 1081 CLI tests passed and 1 ignored, and 23 prompt tests passed.
- `cargo test -q --test cli -- loop_navigator_compact loop_navigator_load_`: exit 0, 22 tests passed.
- The handoff's round-03 tests and the gate report's probes cover the three earlier fixes. The three gate findings above remain reproducible.

### Previous decision

- lead-1, lead-2 and lead-3 from round 02 are fixed in the code and pass the named regression tests.
- lead-2's contract update was not present in `blt show B296`, so its registry part remains open.

### Full-round probe categories

- Files missing, unreadable, tool-created and empty: checked by probes recorded in the gate report and handoff. No new failure was found.
- A command failing in the middle of a change: checked by the rollback and load-write probes recorded in the gate report. No new failure was found.
- Parallel work and other issues changing main: not used here because the change reads only the navigator state and the fingerprint matches the handoff.
- Submodules, nested checkouts, renames and long histories: not used here because the implementation reads day-file names and state files only. The gate report's probes cover the relevant name and fallback behavior.
- Other operating systems, git versions, long paths and case-insensitive filesystems: not verified. Only Linux runtime tests and Windows-target clippy ran.
- A run started again or stopped in the middle: checked by the repeat, draft refusal, write, drop and reload probes in the gate report.

### Mutants

The handoff and gate report ran 47 isolated mutants for behavior points and all were caught by their named tests. The remaining open points are text and refusal-output points. No additional product mutant is needed for the contract wording or usage prose. The refused-load notice still needs a forced-failure test as part of the fix.

## Not verified

- Native Windows and macOS runtime behavior, CRLF drafts, case-insensitive filesystems, concurrent compact commands and a rollback whose restoration also fails were not run.
- The `--draft` read-back race described in the handoff was not reproduced.

## Sources

- `.blt/docs/4fa74a6e23/review/round-03/handoff.md`
- `.blt/docs/4fa74a6e23/review/round-03/audit-gate.md`
- `.blt/docs/4fa74a6e23/review/round-02/decision.md`
- `.blt/docs/4fa74a6e23/architecture.md`
- `.blt/docs/4fa74a6e23/contract-audit.md`
- `.blt/docs/4fa74a6e23/navigator-points.md`
