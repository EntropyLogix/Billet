# Audit: B257, round 02 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `3e13f3f7f812705f663ba844029d1d024b7abc28`,
diff `bf4f2ca590bc`, untracked `e69de29bb2d1`. The worktree has only the
four handoff changes in `README.md`, `src/loop/engine.rs`,
`src/loop/close_lock.rs` and `src/loop/session.rs`.

## Findings

No findings.

## Verified claims

- D1, shared default: `src/loop/engine.rs:17` defines one named `u64`
  constant with value 540. `engine.rs:1631-1638`,
  `close_lock.rs:127-135` and `session.rs:2305-2312` use it for the
  cruise wait, close wait and omitted session timeout. `rg` finds no other
  bare 540 in the relevant `src/` wait paths.
- D2, environment controls: `README.md:758-761` names
  `BLT_LOOP_WAIT` and `BLT_LOOP_CLOSE_WAIT`, explains their scopes and
  states their 540-second default below the ten-minute foreground shell
  limit.
- D3, unchanged behavior and gates: the fallback helpers preserve the
  existing `u64` parsing and explicit-value override. `cargo fmt --all --
  --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`
  and `git diff --check` all exited 0. The full tests reported 902 passed,
  1 ignored and 23 additional unit tests passed.
- The round-01 finding `lead-1` is resolved. In a temporary copy, changing
  the shared initializer from 540 to 541 made
  `wait_seconds_uses_the_named_default_without_an_environment_value`,
  `wait_duration_uses_the_named_default_without_an_environment_value` and
  `session_wait_uses_the_named_default_when_timeout_is_omitted` each fail
  with 541 versus 540.
- Files: checked by reading all four changed paths and by `git status --short`.
  They are readable and the worktree has no extra changed files.
- Parallel work: checked by the handoff fingerprint and `git status --short`.
  No unreported worktree change is present.
- The repository has no submodules in this worktree. No rename or nested
  checkout is involved in the changed paths.
- No contract notes were listed in the round-02 handoff. The only report
  used from `blt-loop status B257` was the round-01 lead report, and its
  `lead-1` finding is covered above. No other auditor report was present.
- Mutant coverage covers all three changed behavior points through the
  shared-default mutant. README wording and the constant name have no
  behavior mutant.

## Not verified

Windows, macOS, another Git version and a case-insensitive file system were
not run. The changed paths use a compile-time constant and existing
environment parsing, with no platform-specific lookup.
