# Audit: B99, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B99` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 18008e6a22a2 untracked e69de29bb2d1)`. I read the worktree `/config/workspace/Billet-b99` as `git diff main` (14 files, no new files) and changed nothing in it.

Registry note: one of my probes ran by mistake against the main registry, not a test registry (`mktemp` failed and the script went on). It wrote the description of B1 (`.blt/closed/80c94d.md`) and added an issue B104 "One" (`.blt/open/9ca2b9dffa.md`). I put B1 back with `git checkout -- .blt/closed/80c94d.md` (the file had no changes before) and deleted the B104 file (no documents directory). `git status` of the main checkout is now as at the start of the session; `blt show B104` gives `issue B104 not found`. No other file changed (`find -newermt`).

## Findings

No findings of my own. Contract notes: CA1 (`design.md`, stale sentence in "Contract audit") is `not done` in the handoff with a good reason: its owner is the designer and the developer does not change design documents. It changes no behavior.

Verdicts on report 2 (all reproduced by me):

- 2-1 (P3), line break in the `--if-version` value: accepted. Probe: `blt update B1 --title y --if-version $'abc\nNext: blt close B1'` gives exit 1 and four lines, two of them `Next:`. A tab is also printed as given. The fix adds an error case that the contract does not name: a question for the person.
- 2-2 (P3), no test for a wrong V with `--release` on a closed issue: accepted. Tests read: the only `--release` with a wrong V is on an open issue (`tests/cli.rs:21316`, the `is not closed` error comes first); `tests/cli.rs:21201` has the right V. Product code is right: probe on a closed issue, `--release 9.9 --if-version 1111111111111111` gives the refusal, exit 1; the current V writes. Within the contract.
- 2-3 (P3), invalid `--number` text order: accepted. Probe: `blt update B999 --number x1 --if-version 00` gives `blt: invalid issue number "x1"` with the usage lines, exit 2, before the lookup, as today. The contract point "Order of errors" says it comes after the version check "as today": the two parts disagree. The code keeps the order of today; the contract text must change: a question for the person.

## Verified claims

Gates (commands run in the worktree):
- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: no output, exit 0.
- `cargo test -q`: 13 unit tests, 231 in `tests/cli.rs`, all pass.

Contract points:
- V: code read (`src/store.rs` `version_of`: FNV-1a 64, offset `cbf29ce484222325`, prime `100000001b3`, xor then multiply, `{:016x}`). Test `version_is_fnv1a_64_of_the_issue_file` has the vectors `""`, `a`, `foobar` and compares `show` V with `version_of` of the file read from disk (`tests/cli.rs:21066-21074`). No mutant of my own: report 2 mutants M2, M3, M5 were caught.
- `Version:` line and JSON `version`: code read (`cmd_show`). Probe: text `show` has `Version:` right before `Ready:`/`Documents:`; JSON (also by number `show 1 --json` and MCP `show`) has `"updated_at":...,"version":"..."`; text and JSON give the same V for a closed issue.
- Refusal: probes: `--body -` with a wrong V reads standard input and does not hang (exit 1); reusing the V of before one's own write is refused; an uppercase V and a V with a trailing space are refused with the value as given (contract: "V is the value as given"). Exact stderr in all three lines matches the contract.
- Current V: probe `echo new | blt update B1 --body - --if-version V` gives `updated B1`, exit 0; on a closed issue `--release` with the current V writes.
- Order of errors and the write lock: code read (`cmd_update`: lock, `load`, `--release` check, version check, then `parse_priority`, then the write on the same `Loaded`). Report 2 mutants M8, M10 were caught; its race probe (20 rounds of 4) gave one success per round.
- MCP: probe: `if_version: ""` gives the tool error `--if-version needs the version from blt show`; MCP `show` has `version`.
- Texts: diff read. Help, README line, README and SPEC rule text, the workflow line in `src/instructions.rs` (word for word the design text), the role sentence once in each of designer, architect, dev, lead, `loop/README.md`, `loop/bin/loop` `Write:` line. `grep -rnE "update \{\{ID\}\}|update ID|blt update|BLT\}\} update" src loop README.md SPEC.md AGENTS.md | grep -v if-version`: the other hits do not rewrite a description (`--number`, `-p`, `--release`, lists of allowed commands).
- `Write:` line test: the handoff names `loop_review_loop`; the check is in `loop_linked_worktree` (`tests/cli.rs:9600`). The claim is true; the test name in the handoff is wrong.
- Disputed test changes (example limit 1..=3, role word limits 400 and 310): they follow from the contract text. Agreed.
- Basic English of new agent texts: read; short sentences, one word "version". No problem found.

Mutants: none of my own. The points of behavior have report 2 mutants (M1-M12), and I checked its one surviving mutant (M9, 2-2) by reading the tests.

## Not verified

- A hand edit or Git merge at the same time as an update (no registry lock for an editor); the contract asks only for the lock of `blt` writers.
- MCP clients other than the JSON-RPC probe.
