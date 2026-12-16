# Audit lead: B157, round 08

Code: matches the handoff (HEAD b19c6a7, diff 1997cde1c9fa).
Other auditor reports: none.

## Verdict

changes needed (1 finding: P2)

## Findings

### lead-1 (P2, normal use) README has no best-effort line

- Place: `README.md:160-167`, `loop/README.md:713-725`.
- Wrong: navigator note of 2026-12-16 10:11:55 (from the person) says to put one line in the README: the name check is best effort and the person who picks the alias owns any conflict the check cannot see. `grep -n -i "best effort\|cannot see"` in both READMEs finds nothing. The handoff does not mention it.
- Reproduce: `grep -n -i "best effort\|cannot see" README.md loop/README.md`.
- Expected: one line, in Basic English, in the alias text of `README.md` (and `loop/README.md` if it repeats the refusal list).

## Verified claims

- Previous decision (round 07 D1, YAML reader): superseded by the narrowed contract. `grep` of `src/loop/skill.rs` shows no YAML reader; `plain_skill_name` (`src/loop/skill.rs:541-574`) reads only a plain `name:` line with no quotes or one matching pair. Checked by reading.
- Name check roots: `validate_alias` (`src/loop/skill.rs:636-645`) loops only `entries(opts)`. Checked by reading.
- Built-ins, invalid name, `blt-loop`, folder name, plain `name:` refusals with `Next:` and unchanged trees: tests at `tests/cli.rs:26071-26246` pass.
- Other forms (quoted key, flow mapping, project root) not read: test `tests/cli.rs:26247-26266` passes.
- Alias files, `allowed-tools`, call text, update, rename, `--remove-alias`, `--uninstall`, no-alias install: tests pass (full suite).
- Gates run by me in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked`: 14 lib, 47 blt-loop, 502 cli (1 ignored), 22 prompt, all ok.
- Mutant (copy in `tmp/`, deleted after): dropped the `name:`-line comparison in `skill_name_conflict`. `loop_install_alias_refuses_skill_name_from_skill_file` failed (exit 0 instead of 1). Caught.
- Mutants for the folder-name check, built-ins and rollback: not made; unchanged since earlier rounds and covered by the unchanged tests.
- First-round cases (files, failures, parallel, system): not rerun; round 08 only narrows the name check.

## Not verified

- `cargo +1.89` run from the handoff: not rerun; confirm with `cargo +1.89 test --locked --quiet`.
