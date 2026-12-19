# Decision: B218, round 01

## Verdict

changes needed

The contract is not changed. No person answered in this session; the advice below is the lead's.

## Changes

- lead-1 (P1): `loop/install.sh`, `checkout_built`/`artifact_matches`. Do not refuse a build from this checkout because another build in `target/` differs. Change: the source-path check is the proof of origin; drop the byte comparison with `target/*`, or accept the pair when any build (not all) in `target/` matches or none is required. Proof: a test with a release-like binary differing from an existing `target/debug` artifact installs; `cargo install --path . --locked` after `cargo test` installs.
- lead-2 (P2): `tests/cli.rs`. Add a test where the older `blt-loop` reports another `__source` and is refused; it must fail with the source check removed. Proof: the mutant `[ "$reported" = "$checkout_root" ] || return 1` -> `true` fails the test.

## Rejected

None.

## Contract points changed by a person

None.
