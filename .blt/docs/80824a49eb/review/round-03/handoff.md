# Handoff: B109, round 03

## Summary

Round 03 fixes D1 to D3 from the round 02 decision. `contribute` now refuses
a fork whose host differs from the upstream host before any write, with a
`Next:` for a fork on the upstream host. `receive` and `receive N` now give
the unknown-host login advice before the repo path error when `gh` has no
login on a host parsed from `origin`. A new test observes the number hold
during the failing `receive N` login check. The contract and scope are
unchanged.

## Changes

- `src/loop/remote.rs`: add `same_host` and a unit test for host case,
  trailing dot and port.
- `src/loop/sync/contribute.rs`: check the upstream host for known non-GitHub
  hosts, then refuse a fork host that differs from the upstream host with
  `fork_host_refusal` and `fork_next`; a known non-GitHub fork host keeps its
  `is not GitHub` message and gets the upstream-host manual `Next:`. Both run
  in `check_contribute_remotes`, before `ForkLock::acquire` and
  `acquire_hold`.
- `src/loop/receive.rs`: add `check_host_login` for the shared auth status
  check and the host messages.
- `src/loop/receive/list.rs`, `src/loop/receive/preflight.rs`: use
  `check_host_login`; when `parse_url` fails on an unknown non-`github.com`
  host, check its login first so the host advice and manual `Next:` win over
  the path error. Keep the path error for `github.com` and for a host with a
  login.
- `tests/cli.rs`: host-specific login failure in the contribute `gh` stub;
  new tests for the fork host refusal, unknown-host receive paths and the
  login-before-hold check.
- `README.md`, `loop/README.md`: unchanged from round 02; the host text
  matches the code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: refuse a fork on the wrong host before writes | Code: `src/loop/sync/contribute.rs:291` checks `up_host` and `origin_host`; `same_host` (`src/loop/remote.rs:69`) mismatch calls `fork_host_refusal` (`:263`) before `gh`, lock, hold or cleanup. Test: `tests/cli.rs:41595` `loop_contribute_refuses_a_fork_on_another_host_before_writes` uses upstream `https://github.com/OWNER/REPO.git`, origin `https://code.example.test/FORK/REPO.git`, a `gh` login only on `github.com`, blocked external Git, a prunable worktree record and an observer git shim; it checks the exact host refusal, the fork-on-upstream `Next:`, no hold or lock during refusal, no `gh` calls, the prunable record stays, and an active hold or existing fork lock stays unchanged. Test passes. |
| D2: unknown-host login advice before the repo path | Code: `src/loop/receive/list.rs:84` and `src/loop/receive/preflight.rs:259` call `check_host_login` (`src/loop/receive.rs:426`) on the raw host when `parse_url` fails. Test: `tests/cli.rs:50275` `loop_receive_refuses_an_unknown_host_before_the_github_path` runs `receive 7` and `receive` with `gh` present and no login for `https://code.example.test/ORG/SUBGROUP/REPO.git`, `http://code.example.test/ORG/REPO.git` and `code.example.test:ORG/REPO.git`; it checks the two-case host message, manual `Next:`, unchanged state, no hold, lock or worktree, `auth status --hostname code.example.test` in the log, and no pull requests work. Test passes. |
| D3: observe the hold during the failing login check | Test: `tests/cli.rs:50336` `loop_receive_refuses_login_before_the_number_hold` runs `receive 7` on a GitHub-shaped URL at `code.example.test` with no login and an observing `gh` shim that records if the hold or lock exists during a runtime `gh` call; it asserts no hold or lock during the login check and unchanged state. Mutant probe: moving only `self.acquire_hold()?` to just before the `gh` checks in `src/loop/receive/preflight.rs` made this test fail at `no hold during the login check`; source restored. |
| Contract 1: message, `Next:` and no change for `gitlab.com` and unknown hosts | Tests: `tests/cli.rs:41351` (`contribute` gitlab.com, same and separate forks), `tests/cli.rs:41466` (no hold, lock or cleanup during gitlab refusal), `tests/cli.rs:50028` (receive and receive N on gitlab.com and unknown host), `tests/cli.rs:50149` (receive without `gh` for three host cases), `tests/cli.rs:50224` (gitlab subgroup and HTTP URL before the path check), `tests/cli.rs:50275` (unknown-host paths with no login); all pass. |
| Contract 2: `github.com` and GitHub Enterprise with a login work as before | Tests: `tests/cli.rs:41704` `loop_contribute_works_with_github_and_enterprise_hosts` (both hosts), `tests/cli.rs:50545` `loop_receive_takes_a_pull_request_on_github_com`, and `tests/cli.rs:46443` `loop_receive_stops_for_safety` (Enterprise receive flow and messages); all pass. Same-host Enterprise no-login advice still passes at `tests/cli.rs:41351` and `tests/cli.rs:50028`. |
| Contract 3: Git-only steps work on every host | Code check: `rg -n '"gh"|b"gh"' src/loop/sync.rs` finds no `gh` call in standalone `sync`. Test: `tests/cli.rs:40594` `loop_sync_uses_git_only_on_any_host` passes with no `gh` on `PATH` and unchanged state. |
| Contract 4: both README texts match the code | `README.md:758-759` and `loop/README.md:653-654` say `blt` and the loop work with any Git host, `contribute` and `receive` use GitHub only through `gh`, and `sync` uses only Git; the code check above matches. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` (pass)
- `cargo clippy --locked --quiet --all-targets -- -D warnings` (pass)
- `cargo test --locked --quiet` (pass: 14, 0, 82, 890 passed + 1 ignored, 23)
- `git diff --check` (pass)
- D3 mutant probe in `src/loop/receive/preflight.rs`: moving only `self.acquire_hold()?` before the `gh` checks failed `loop_receive_refuses_login_before_the_number_hold` at `no hold during the login check`; source restored.
- `blt-loop fingerprint` in the worktree (output below)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b109
Branch: b109-say-clearly-that-contribute-and-receive-work-only-with-github
Fingerprint: HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 759fc4a2f8a7 untracked 2e4424f8d252
