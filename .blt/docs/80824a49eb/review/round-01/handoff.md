# Handoff: B109, round 01

## Summary

`contribute` and `receive` now stop before changes when the host is known not
GitHub (`gitlab.com`) or when another host has no `gh` login. The refusal says
the command works only with GitHub, names the host, and gives manual Git and
web page steps in `Next:`. GitHub Enterprise still works when `gh` is logged in
on that host. `sync` stays Git-only on every host. Both READMEs now say this.

## Changes

- `src/loop/remote.rs`: host parsing from Git remote URLs; `github.com` and
  known-not-GitHub (`gitlab.com`) checks; unit tests.
- `src/loop/main.rs`: add the `remote` module.
- `src/loop/sync/contribute.rs`: check upstream and origin hosts before sync;
  refuse `gitlab.com`; for another host without a `gh` login, give both cases
  (GitHub Enterprise login or not supported) and manual `Next:`; check `gh`
  login on the remote host when a host is present.
- `src/loop/receive.rs`, `src/loop/receive/preflight.rs`,
  `src/loop/receive/list.rs`: the same host refusal and non-GitHub login
  message for `receive N` and `receive`; manual `Next:` for both.
- `README.md`, `loop/README.md`: state that `blt` and the review loop work
  with any Git host, `contribute` and `receive` take pull requests from
  GitHub only through `gh`, and `sync` uses only Git.
- `tests/cli.rs`: new host-refusal and host-success tests for `contribute`,
  `receive` and `sync`; update the existing non-GitHub login test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Change 1: stop before changes with message, `Next:` and host name for `gitlab.com` | `tests/cli.rs:41297` (`contribute` exact stderr, `assert_clean_stop`, no hold, no `gh` calls); `tests/cli.rs:49684` (`receive N` and `receive` list exact stderr, state and owner status unchanged, no hold, lock or worktree, no `gh` calls) |
| Change 1: same for another host with no `gh` login, both cases in message | `tests/cli.rs:41297` (ghe.example: exact both-case message and `Next:`, no `pr` calls, clean stop); `tests/cli.rs:49684` (example.test: exact both-case message and `Next:` for `receive N` and list, clean state); `tests/cli.rs:46091` (existing `receive` no-login path updated to the both-case message) |
| Change 2: `github.com` and GitHub Enterprise with `gh` login work as before | `tests/cli.rs:41381` (`contribute` succeeds on `github.com` and `ghe.example`; `gh` login is checked on that host and `pr create` uses that repo); `tests/cli.rs:49803` (`receive 7 --no-audit` merges a pull request on `github.com`; `gh` login and merge use `github.com`); `tests/cli.rs:45052` (existing `receive` merge flow on `example.test` still passes) |
| Change 3: Git-only steps work on every host | `src/loop/sync.rs` has no `gh` call for standalone `sync`; `tests/cli.rs:40547` (`sync` on `gitlab.com` with no `gh` on `PATH` exits 0 and leaves state unchanged) |
| Change 4: both README texts match the code | `README.md:758-759`, `loop/README.md:653-654` give the two-sentence host statement; `README.md:31-32`, `loop/README.md:666-667` and `712-713` name the `gh` and GitHub needs; code check: `grep -rn "gh" src/loop/sync.rs src/loop/sync/` finds `gh` only in `sync/contribute.rs`, so `sync` uses only Git |
| Checks | `cargo fmt --all -- --check`: pass; `cargo clippy --locked --all-targets -- -D warnings`: pass; `cargo test --locked --quiet`: all pass (883 passed, 1 ignored in `tests/cli.rs`; other suites pass) |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` (pass)
- `cargo clippy --locked --all-targets -- -D warnings` (pass)
- `cargo test --locked --quiet` (pass)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b109
Branch: b109-say-clearly-that-contribute-and-receive-work-only-with-github
Fingerprint: HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 9eeceed5e59e untracked eb9933c2c879
