# Audit: B158, round 09 (lead)

## Verdict

accepted

## Code state

Matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff db2986f8b1a0 untracked 625a4276ad74`. The round 06 and 08 handoffs record the same fingerprint. I read the diff from the merge base and the new files. The probe ran in a new directory under `tmp/`. Git status of both checkouts was the same before and after the probe.

## Findings

None.

## Verified claims

- Round 08 D1: The person rejected the change for Git refs named like Git operation markers, as recorded in the round 08 decision and `blt show B158`. A probe with a tag named `MERGE_HEAD` confirmed the known safe refusal: exit 2, `Next:`, no change to the issue files or index. After the tag was removed, `accept` worked. The person moved the nested repository case to B121 (`blt show B121`). The untracked link target case stays in B169 (`blt show B169`).
- A refusals: `tests/cli.rs:41114-41354,42239-42293,42392-42417,42450-42569` check exit 2, `Next:` and no file change. They cover the status and reason checks, running audit, missing handoff, decision checks, unavailable worktree, real Git operations and Git errors. `tests/cli.rs:41334-41353` checks the `lead-8` choice against `status` for both accepted verdicts. A probe also stopped a merge without conflicts with `git merge --no-ff --no-commit`; `accept` refused and left the registry and index as they were.
- A first acceptance: `tests/cli.rs:41358-41398` checks the written decision, note, `review` status, report and close.
- A later acceptance: `tests/cli.rs:41403-41476,41672-41807,42337-42389` check a known and an unknown tree, A/M/D paths, the note, `review` status, the decision with `--no-audit`, `status` and `report`. Both partial commit and link removal tests check that close puts the real commit on main. The probe checked a case-only rename and a file changed to a link: the handoff listed `D Rename.txt`, `M code.txt` and `A rename.txt`, matched the public fingerprint and left the index unchanged.
- Contract notes: The handoff records the Git rule and `lead-8`. The Git state, path list, hash and tree checks use Git commands, not reads of Git files (`src/loop/accept.rs:210-310,374-450`, `src/loop/fingerprint.rs:132-182`). `tests/cli.rs:41480-41553` checks prior proof and open notes. `tests/cli.rs:41894-41971,42516-42569` check the legacy LF fingerprint, the whole path and refusal if Git cannot hash it.
- A and B text: `loop/SKILL.md`, `loop/README.md` and `src/loop/text.rs` name `accept` as a tool for people. The lead checks only the listed change when the old tree is known. The closer stops and names both choices. The developer acts on each warning and does not commit links or folders made for tools. `tests/loop_prompts/prompts.rs:389-401` and the CLI snapshots check the role text, flow and next steps.
- B warnings: `tests/cli.rs:42124-42207,42421-42446` check a clean worktree, ignored paths, an untracked file and link, escaped names, the ten-line limit and the same stdout and exit code.
- Mutants: None. No behavior test changed in round 09. The extra checks used a probe. Text needs no mutant.
- Gates: `cargo fmt --all -- --check`, `git diff --check`, `cargo clippy --locked -q --all-targets -- -D warnings`, `cargo test --locked -q` and `cargo +1.89 test --locked -q` all exited 0. Each test run had 594 passed and one ignored.

## Not verified

No macOS or Windows run. The probe used Linux and Git 2.43.0.
