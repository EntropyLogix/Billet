# Audit: B129, round 40

## Verdict

changes needed

## Findings

### lead-1

- Priority: P2
- Kind: rare system
- Place: `src/loop/receive/preflight.rs:1283`
- Problem: The state-directory safety check uses `rw_real.starts_with(&self.main)` after checking equality. This treats a sibling path with the checkout as its lexical prefix as inside the checkout. The shell reference checks a path component boundary (`$RECEIVE_MAIN/*`).
- Reproduce: Use a checkout at `/work/repo` and set `XDG_STATE_HOME=/work/repo-state`. Make the state directory available, then run `blt-loop receive N --audit-only` with otherwise valid inputs. Rust refuses with `the state directory ... is inside the checkout ...`; the v1.5.0 shell continues because `/work/repo-state` is outside `/work/repo`.
- Expected: Refuse only when the canonical state directory equals the checkout or is below it as a path component. A sibling whose name merely starts with the checkout name must be accepted.

## Previous decision

Round 39 accepted Stage 11 and started Stage 12. The Stage 12 scope is otherwise covered by the handoff and the tests below.

## Verified claims

- Stage 12 golden parity: checked by `cargo test --locked -q` (`31` golden tests passed) and the recorded `tests/golden/loop/receive/**` cases.
- Stage 12 CLI behavior: checked by `cargo test --locked -q` (`487` CLI tests passed).
- README gates: checked by `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked -q`, all successful.
- The handoff's written E1 case and the timeout and signal cases are present and named. The handoff lists the reasons for cases that are not goldens.
- The handoff fingerprint matches the worktree reported by `blt-loop`.
- No other auditor report exists in this round.
- The previous decision's Stage 11 acceptance is not reopened. Its macOS runtime evidence is outside this Stage 12 audit.

## Scope advice

- Keep the stage 12 receive split and the Rust process/deadline model. Fix the path-component check before accepting the stage.
- Keep the contract unchanged. This is a portability correction to the required 1.5.0 behavior.
- After the fix, add a golden or focused CLI case for a sibling state path, then rerun all gates and the cross-platform runs.

## Not verified

- Windows and macOS runtime execution was not available in this container. The handoff reports remote runs for prior stages, but no Stage 12 remote result is included in this round.
- Fault injection for low-level directory creation and kill failures was not repeated because the handoff records the same cases as OS-level tests and the path issue above is independently reproducible by inspection against the shell boundary check.

## Mutants

No new mutant was made. The changed Stage 12 behavior has golden and CLI coverage, while `lead-1` is an uncovered path-boundary case that needs a new test.

## Checks

- `cargo fmt --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked -q`: passed (`13` library, `44` blt-loop, `487` CLI, `31` golden tests).
