# Audit: B74, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 2c0769c310c1 diff 8dbcc1ef62a0 untracked e69de29bb2d1). Work is not committed; read as `git diff 2c0769c` in `/config/workspace/Billet-b74`.

## Findings

### lead-1 (P2) Two rules lost when the language rule moved to SKILL.md

- Where: `loop/SKILL.md:41-45` (new **Language**); base `loop/roles/common.md:5-6` and base `loop/SKILL.md:37-39`.
- Problem: base `common.md` said "Keep code, commands, names, paths, quoted output and template headings as they are, and add no sections." Base `SKILL.md` said "Keep commands, paths, issue IDs, report numbers and verdicts as printed" for `status` and `flow`. The new **Language** text has no "add no sections", and no "names" or "report numbers". No other file has "no sections". `review.md` R1 and R7 say the rule moved, not that parts were dropped. The contract says: text only, behavior does not change.
- Reproduce: `cd /config/workspace/Billet-b74 && git grep -n "no sections" -- loop src` prints nothing; `git grep -n "no sections" 2c0769c -- loop` prints `loop/roles/common.md:6`.
- Expected: one place in the text for every role says that roles add no sections to loop documents, and the keep list again covers names and report numbers (or `review.md` says why one is not needed).

### lead-2 (P3) "Read only" names an exception for a thing it no longer lists

- Where: `loop/roles/auditing.md:5-9`.
- Problem: the list "code, tests, documents, configuration or git state" no longer has "Billet state", but the exception says "except the files under `Write:` and the registry commands your role names". The exception is for something not in the list, so a reader can take it that the registry is not part of "read only" at all. The rule for the registry is in `common.md` (**Billet**), so this sentence does not need it.
- Reproduce: `sed -n 5,9p loop/roles/auditing.md` in the worktree.
- Expected: one meaning: either "Billet state" is in the list with the exception, or the exception names only the files under `Write:`.

### lead-3 (P2) Messages of `loop/bin/loop` and Rust errors not reviewed for length

- Where: contract "Files: ... help and messages in `src/*.rs` and `loop/bin/loop`" and order 4; handoff, last Evidence row; `review.md` "Help and messages".
- Problem: the handoff says the 166 refusal messages of `loop/bin/loop` and the other Rust error messages were not read one by one for length. That part of the contract is not done.
- Reproduce: `grep -c 'refuse "' loop/bin/loop` prints 166; the handoff row "Help and messages" says "Not verified".
- Expected: the messages are read for order 4 and `review.md` says the result, or the person takes this part out of the contract.
- Note: I read the 5 longest refusal messages (`grep -o 'refuse "[^"]*"' loop/bin/loop | awk '{print length, $0}' | sort -rn | head -5`); I found no words to remove in them.

## Verified claims

- Gates (command, in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0, 197 + 11 passed, 0 failed. `cargo package` not run again.
- Sizes in `review.md`: each before/after matches `git show 2c0769c:FILE | wc -c` and `wc -c FILE` for every listed file; templates 1322 bytes, 7 files.
- Line numbers in `review.md` checked for C1 (`auditing.md:5-8`), C2 (`SKILL.md:41-43`), C3 (`check.rs:470`, `check.rs:816`), C4 (`supervisor.md:12-14`), `contract-audit.md:14`, `lead.md:11-17`: the cited text is there at base `2c0769c`.
- Rules moved to `common.md` reach the roles that lost them: `loop/bin/loop:977` (dev), `:1091` (contract audit), `:1148` (audit), `:1192` (lead), `:1590` (closer), `:2734` (designer, architect) all render `common.md`. `config.md` (`:1043`), `supervisor.md` (`:3804`), `archivist.md` (`:2525`), `archive-audit.md` (`:2490`) do not; they now take language and order of rules from `SKILL.md`.
- Disputed point (rules in `SKILL.md`): `loop/bin/loop:3497-3498` starts a supervised role with `call=/blt-loop ...` or `$blt-loop ...`, so `SKILL.md` is loaded. Accepted.
- `lead.md` new step 4 matches the code: `code_state` (`loop/bin/loop:622-624`) prints "... is missing; the developer did not hand over this round."
- Closer: `Mode:` (`loop/bin/loop:1577`) says "no rebase, merge, or removal"; `Start:` (`:1582-1584`) names the first step. R14 and R15 hold.
- Behavior: `git diff 2c0769c --stat -- src loop/bin`: only string literals in `src/check.rs` and `src/instructions.rs`; `loop/bin/loop` not changed.
- Tests changed with text: `tests/cli.rs` diff read; each changed assertion matches the new text (2951, 3094, 3130, 5681, 5697, 7939, 8404, 8425, 8729, 13081, 15439-15456).
- Mutants: none. Every point is text; the only product code change is two string literals in `src/check.rs`, checked by `tests/cli.rs:5682` and `:5698`.

## Not verified

- Whether the review found every conflict and rule said twice in all files. I read the full diff and the new `common.md`, `closer.md`, `invoke.md`, `supervised.md`, `SKILL.md`, `instructions.rs`, but not every unchanged role file line by line.
- Whether an agent keeps `SKILL.md` in context after context compaction. A session test with a compacted context would confirm it.
