# Audit lead: B221, round 01

Code: matches the handoff. No findings.

## Verdict

accepted

## Verified claims

- Do 1: read the diff. `root_hash` keys a `HashMap<PathBuf, String>` by the canonical root only. Confirmed.
- Do 2: diff shows 1015 deletions, only in `src/loop/session_state.rs`. No `git_store` left; the file reads no Git file (grep of `fs::read` shows only loop state files).
- Do 3: `root_hash_uncached` is unchanged (`git hash-object --stdin`). Confirmed in the diff.
- `src/hold.rs` and `tests/cli.rs` are not in the diff: the macOS fix and test stay.
- Gate: `cargo clippy --locked --all-targets -D warnings` passed (run by me). The named test passed (run by me).
- macOS suite: not verified (Linux only). Code for it is unchanged.
- Contract notes: none claimed, none missing.

## Mutant

- Do 1/3 (cache key): the lookup ignored the key (`values().next()`) in a temp copy. `root_hash_matches_the_uncached_value_for_each_root` failed. Caught.
- Text points: no mutants needed.

## Edge cases

- files missing/unreadable: canonical fails, `root_hash` returns None. Not used here as a probe: unchanged path.
- tool failing in the middle: nothing is written; the cache gets the value only after success. Read in the diff.
- parallel work, repository layouts, other OS, run stopped: not used here, because the cache is in memory per process and the only key is the path.
- Poisoned mutex: handled with `into_inner`. Read in the diff.

## Not verified

- Full test suite on macOS: run it on macOS before close.
