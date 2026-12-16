# Audit: B158, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff c75887ac69d9 untracked 625a4276ad74`.
Probes ran in new temporary directories. `git status` showed no probe changes.

## Findings

### lead-1 (P1) The same code gets a new fingerprint after upgrade

- Kind: normal use
- Where: `src/loop/fingerprint.rs:132-175`, `src/loop/close/proof.rs:137-188`, `tests/cli.rs:41894-41910`.
- Problem: B says fingerprint stdout does not change. For an untracked path with an LF in its name, Git returns one NUL-terminated path. The old fingerprint split it at LF too; the new one hashes the full path. The same tree now gives a different `untracked` hash. `close` treats an unchanged handoff from the old version as changed code. The new test checks the new value, not the old one.
- Reproduce: In a worktree, write `x` and LF to an untracked file named `a`, LF, `b`. Record the old `blt-loop fingerprint` in a handoff with an accepted decision. Without touching the code, run the new `fingerprint` and `close`. Both fingerprint runs exit 0, but the old `untracked` hash is `9ac4f2935f7b` and the new one is `7dd533240ac9`. The new `close` exits 2 and says `the code of B1 is not the code of the last handoff`. The probe checked both hashes against the Git commands in the old and new source.
- Expected: Keep the public stdout and exit code from before B158. Warn once for the full path, still let `accept` read the path as one name, and do not refuse an unchanged accepted handoff on upgrade.

## Verified claims

- Round 03 D1: checked by a probe. With a saved accepted tree, the next handoff listed only `M code.txt`, kept the done and not done notes, and linked to the old proof. It did not add the missing note. The lead prompt listed all three IDs and asked for a check of old proof. `tests/cli.rs:41518-41553` checks these points.
- A refusals: `tests/cli.rs:41114-41355,42199-42251,42352-42376` check exit 2, `Next:` and no change for the listed refusal cases. The `lead-8` check at `41334-41352` compares the next step from `status` for both accepted verdicts.
- A acceptance: `tests/cli.rs:41358-41398` checks the decision, note, review status, report and close. `41403-41474,41672-41807` check both later round paths, A/M/D paths and the symlink, the note, decision, status and report, and close with and without a lead after the partial commit.
- Help and role text: `src/loop/text.rs:9-14`, `loop/SKILL.md`, `loop/README.md`, and the changed role texts name the tool and its rules. The prompt checks at `tests/loop_prompts/prompts.rs:389-401` and the changed snapshots cover the role and next-step text.
- B warnings: `tests/cli.rs:42084-42166,42381-42405` check ignored, clean and untracked paths, escaping, the limit, exit status and stdout for those fixtures. The probe confirmed one warning for the LF path. Stdout is not stable for that path; see `lead-1`.
- Git rule: `src/loop/fingerprint.rs:132-141` asks Git for non-ignored paths. `src/loop/accept.rs:224-307` asks Git for operation state and index entries. The closer's tree and index checks in `src/loop/close/git.rs` use Git commands. None of these checks reads ignore files or Git operation files.
- Mutants: none. The independent probe covers the D1 change. Prompt text needs no mutant. Other behavior tests are from earlier rounds.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked -q --all-targets -- -D warnings`, `cargo test --locked -q`, `cargo +1.89 test --locked -q` and `git diff --check` passed. Each test run had 592 passed and one ignored.

## Not verified

No macOS or Windows run. The probes used Linux and Git 2.43.0.
