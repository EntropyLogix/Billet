# Audit: B74, round 02 (lead)

## Verdict

changes needed

## Code state

`Code:` of `blt-loop audit B74`: matches the handoff (HEAD 2c0769c, diff 4074651c0406, untracked e69de29bb2d1). Code read in `/config/workspace/Billet-b74` as `git diff 2c0769c`.

## Findings

### lead-1 (P3) `review.md` R11 names a place that no longer has the rule

- Where: `.blt/docs/99224f/review.md:28` (row R11); `loop/roles/auditing.md:5-9`.
- Problem: R11 says the rule "Auditors change no status" is kept in `auditing.md`. After D2 of round 01, `auditing.md` "Read only" no longer names Billet state, and `audit.md` lost "Do not change the issue's status". The rule now comes only from `common.md` **Billet** ("Of the commands that change the registry, run only those your role names"), as C1 says. So R11 gives a wrong "Kept in", and C1 and R11 do not agree. Behavior does not change: `audit.md` names no registry command.
- Reproduce: `grep -n -i "billet\|status\|registry" loop/roles/auditing.md loop/roles/audit.md` in the worktree: no match, exit 1. `grep -n R11 .blt/docs/99224f/review.md`: "Kept in" is `auditing.md`.
- Expected: R11 "Kept in" names `common.md` (**Billet**), the place the rule is now, as C1 does.

## Verified claims

- D1 (round 01): `git grep -n "no sections" -- loop` prints one line, `loop/SKILL.md:45`. `sed -n 43,48p loop/SKILL.md` has the keep list with names, IDs, report numbers, keys, values, verdicts. `tests/cli.rs` `loop_shows_people_only_the_usage_forms` checks this text (read in `git diff 2c0769c -- tests/cli.rs`). R1 and R7 in `review.md` say "nothing dropped" and list the kept items (read). `SKILL.md` is read by every role: `loop/bin/loop` starts supervised roles with the skill command (round 01 decision); roles without `common.md` (supervisor, config, invoke, archivist, archive audit) get the language, refusal and order rules from `SKILL.md` only; `grep -rn -i "language\|refus\|order of rules" loop/roles` shows no other copy.
- D2 (round 01): `sed -n 5,9p loop/roles/auditing.md`: the exception names only the files under `Write:`, and the list has no Billet state. `review.md` C1 gives this final text (read).
- D3 (round 01): `review.md` "Help and messages" quotes the contract sentence from "Change" and says out of scope by the contract (read). The round 02 handoff has no "Not verified".
- Sizes: `git show 2c0769c:FILE | wc -c` and `wc -c FILE` for `src/instructions.rs`, `src/check.rs`, `loop/SKILL.md` and every `loop/roles/*.md`: all equal to the table of `review.md`. Totals 39131 and 36463 match. `cat loop/templates/*.md | wc -c`: 1322.
- Closer steps (R14, R16): `loop/bin/loop:1577-1594` prints the `Mode:` and `Start:` header lines and then `common.md`, `closer.md` and the step file, so "`Start:` above" and **At the end** in `closer.md` are in the same output.
- Supervisor "`done by hand` in the note below": `loop/roles/supervisor.md:41` has that note.
- Old texts: `git grep` for the removed sentences finds them only in `README.md:447`, `SPEC.md:130` and `loop/README.md:443`, which are documents for people, not in the contract's file list; `loop/README.md` has a proposal (dev note of 18:05:40).
- Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0, 197 + 11 passed.
- Mutants: none made. Every point of this round is text, a document or a test of a text; the rules say these need no mutant. The handoff's mutant for D1 was not run again.

## Not verified

None.
