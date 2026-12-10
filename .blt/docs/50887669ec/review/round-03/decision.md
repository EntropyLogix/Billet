# Decision: B129, round 03

## Verdict

changes needed

## Changes

Stage 1 is not accepted yet. By Q3 this is a fix round of stage 1: round 04 fixes D1-D4 only and adds no new stage. Reports used: `audit-lead.md` of this round (the only report).

### D1 (P2) Test the reinstall forms of the Rust version warning (lead-1)

- Change: a test runs the Rust binary directly (not through the shell, which prints its own warning in the hand-off) and checks the exact warning line for: an executable installer under `HOME` (`~/...` form), a not executable installer (`sh ...` form), and a `SOURCE` file that names an installer outside `HOME` with a character that needs quoting.
- Where: `tests/loop_golden.rs` (or a golden that runs natively on Unix), for `src/loop/version.rs:116-150`.
- Done when: the test passes; in a copy, each mutant of lead-1 (M1 no `sh ` prefix, M2 no `~/` form, M4 `SOURCE` not read) fails it. The handoff names the test and the mutant results.

### D2 (P3) Test the native-only paths on Unix (lead-2)

- Change: Unix tests that run the Rust binary directly for: a failed `blt --version` gives no warning; `BLT_LOOP_INTERNAL=1` gives no warning; an old name called through a link (as `~/.local/bin/blt-loop`) prints the resolved real path of the binary in `Next:` (A4).
- Where: `tests/loop_golden.rs` (or native Unix goldens), for `src/loop/version.rs:163`, `src/loop/main.rs:84`, `src/loop/main.rs:163-164`.
- Done when: the tests pass; in a copy, mutants M3, M12 and M13 of lead-2 each fail one. The handoff names them.

### D3 (P2) `fingerprint` in a top folder whose name ends in a line break (lead-3)

- Change: keep the Rust result (the fingerprint of that folder, exit 0). Add a `written` golden case for it (G3: marked `written`, not recorded), Unix only, name says so; give its reason in the handoff (1.5.0 loses the end line break and refuses with a `cd` error; the contract now allows this under E4).
- Where: `tests/golden/loop/fingerprint/<unix-...-line-break>/`, `src/loop/fingerprint.rs:54-70` (no code change expected).
- Done when: the case passes against the Rust binary on Linux; a mutant that drops the end line break of the top path fails it. Contract point changed by the person's decision: `## Change`, the goldens point (E4 also covers this case); `architecture.md` E4 is read with that sentence.

### D4 (P3) Usage test with the hand-off on (lead-4)

- Change: `loop_shows_people_only_the_usage_forms` runs with `BLT_LOOP_RUST` set, like the other loop tests (for example through `loop_command_at`).
- Where: `tests/cli.rs:19745`.
- Done when: the test passes with the hand-off on; a mutant that drops one people form from the Rust usage text fails it.

All rounds end with the README gates (`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo +1.89 test --locked`) and `cargo check --target x86_64-pc-windows-msvc --bin blt-loop`. Nothing is installed from the branch (A10).

## Rejected points

| Point | Reason |
| --- | --- |
| `fingerprint` with `git hash-object` failing: Rust prints 8 git error lines, 1.5.0 printed 3 | Forced failure; the 1.5.0 count depends on pipe timing (the failed last `hash-object` closes the pipe). The result line and exit code are the same. No fixed 1.5.0 output to match. |
| Contract notes B105, B138, B115, B147 not done | Planned for stages 2, 3 and 13 in `## Steps`; the handoff names the stage of each. |

## Decided by the person

- lead-3: allow the Rust result under E4 (option "Dopuść w E4"), with a `written` golden.
- The contract text of B129 changes: in `## Change`, the goldens point gets "E4 also covers `fingerprint` in a repository whose top folder name ends in a line break: blt-loop prints the fingerprint of that folder (1.5.0 refuses); this is a `written` case." Done with `blt update B129` (new hash `d7bcc54b59f90804`) and a lead note.

## Sources

- `.blt/docs/50887669ec/review/round-03/audit-lead.md`, `handoff.md`; `.blt/docs/50887669ec/review/round-02/decision.md`; `blt show B129`; `architecture.md` (A2-A8, G2-G5, E1-E6, `## Steps` stage 1); gates, probes and mutants listed in the audit report.
