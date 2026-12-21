# Handoff: B109, round 02

## Summary

Round 02 fixes D1 to D6 from the round 01 decision. `contribute` and
`receive N` now check the host and login before number holds, fork locks and
worktree cleanup. `receive` and `receive N` read the host before the `gh`
install check and check a known non-GitHub host before the GitHub URL path.
`host_of` reads SSH URLs without a user, such as `gitlab.com:OWNER/REPO.git`,
and rejects local paths. The refusal tests block external Git transport, and
the GitLab sync test runs with no `gh` on `PATH`. The contract and scope are
unchanged.

## Changes

- `src/loop/remote.rs`: host parsing for `HOST:PATH` without a user and
  local-path rejection; unit tests for scheme, SSH, and local paths.
- `src/loop/sync.rs`: split the host/login preflight out of `checks`; run it
  before `ForkLock::acquire` and `acquire_hold` in `contribute`; keep the
  same preflight for standalone `sync` without a GitHub check.
- `src/loop/sync/contribute.rs`: `scp_like`, `repo_ref` and `owner_of` read
  SSH URLs without a user; unit test.
- `src/loop/receive.rs`, `src/loop/receive/list.rs`,
  `src/loop/receive/preflight.rs`: read origin and host before checking
  `gh`; refuse known non-GitHub hosts before GitHub path validation; give
  the host messages and manual `Next:` without `gh`; move the number hold
  after host and login checks.
- `tests/cli.rs`: offline host-refusal tests with blocked external Git
  transport, tests for no hold/lock during refusal, active and left-behind
  hold preservation, prunable worktree preservation, receive without `gh`
  for three host cases, GitLab subgroup and HTTP URL refusal for both
  receive forms, and `sync` without `gh`.
- `README.md`, `loop/README.md`: unchanged from round 01; the host text
  matches the code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: refuse the host before holds, locks and cleanup | Code: `src/loop/sync/contribute.rs:469` runs `contribute_remote_preflight` (`src/loop/sync.rs:633`) before `ForkLock::acquire` and `acquire_hold`; `src/loop/receive/preflight.rs:330` takes the hold after host and login checks. Tests: `tests/cli.rs:41455` checks a git shim sees no hold or lock during `contribute` refusal, active and left-behind holds stay unchanged, an existing fork lock stays unchanged, and a prunable worktree record stays in `git worktree list --porcelain`; `tests/cli.rs:50155` checks the same for `receive N`, including an observer git wrapper, active and left-behind holds, and an existing receive lock; both tests pass. |
| D1: active or left-behind hold does not hide refusal | Tests: `tests/cli.rs:41455` and `tests/cli.rs:50155` loop over active and left-behind hold records, expect the host refusal instead of the hold refusal, and compare the hold bytes before and after. |
| D2: receive host advice when `gh` is absent | Code: `src/loop/receive/list.rs:64-78` and `src/loop/receive/preflight.rs:241-255` check the host before the `gh` install check; `src/loop/receive.rs:398-414` gives the known-host and no-`gh` host messages. Test: `tests/cli.rs:50029` runs `receive` and `receive N` without `gh` on `PATH` for `github.com`, `gitlab.com` and `example.test`, and checks the message, `Next:` and unchanged repo state; `tests/cli.rs:46323` also checks the unknown-host no-`gh` message; tests pass. |
| D3: check the known host before the GitHub path | Code: `known_non_github` at `src/loop/receive.rs:869` is called at `src/loop/receive/list.rs:64` and `src/loop/receive/preflight.rs:241` before `parse_url`. Test: `tests/cli.rs:50104` runs both receive forms for `https://gitlab.com/GROUP/SUBGROUP/REPO.git` and `http://gitlab.com/OWNER/REPO.git` and checks the exact GitLab refusal, manual `Next:`, no `gh` calls and unchanged state; test passes. |
| D4: read the host from SSH URLs without a user | Code: `src/loop/remote.rs:20` reads `HOST:PATH` and rejects local paths; unit test `src/loop/remote.rs:83` covers `gitlab.com:OWNER/REPO.git`, `github.com:OWNER/REPO.git`, `./repo:name`, `../repo:name`, `~/repo:name`, `dir/name:thing`, `C:\\repo`, `C:/repo` and `file:///tmp/upstream.git`; `src/loop/sync/contribute.rs:32-88` updates `scp_like`, `repo_ref` and `owner_of`, with unit test at `src/loop/sync/contribute.rs:1642`. CLI test: `tests/cli.rs:41340` checks `contribute` refuses `gitlab.com:OWNER/REPO.git` with the manual `Next:`; tests pass. |
| D5: keep refusal tests offline even when they fail | Code: `tests/cli.rs:40261` sets `protocol.allow=never` and `protocol.file.allow=always`; all host refusal fixtures call it (`tests/cli.rs:41362`, `41402`, `41433`, `41476`, `49911`, `49975`, `50032`, `50107`, `50158`). Probe: forcing `known_not_github` to false in a temporary source edit made `loop_contribute_refuses_hosts_that_are_not_github` fail with `git ls-remote upstream failed: fatal: transport 'https' not allowed` and `loop_receive_refuses_hosts_that_are_not_github` fail with `git ls-remote origin failed: fatal: transport 'https' not allowed`, with no remote request; source restored. Normal tests pass. |
| D6: prove `sync` works without `gh` | Code: `src/loop/sync.rs` has no `gh` call for standalone `sync`; `grep` finds `gh` only in `src/loop/sync/contribute.rs`. Test: `tests/cli.rs:40583` uses `sync_shim` with `f.command(..., false)`, asserts no `gh` is on the command `PATH`, runs `sync` on `gitlab.com` and checks exit 0 and unchanged state; test passes. |
| Contract 1: message, `Next:` and no repository change for `gitlab.com` and unknown host | Tests: `tests/cli.rs:41340` (`contribute`), `tests/cli.rs:49908` (`receive N` and `receive` list), `tests/cli.rs:50104` (GitLab subgroup and HTTP URL), `tests/cli.rs:50155` (no hold or lock and unchanged state); all check exact message, `Next:`, state and no `gh` calls where applicable; tests pass. |
| Contract 2: `github.com` and GitHub Enterprise with a `gh` login work as before | Tests: `tests/cli.rs:41584` (`contribute` succeeds on `github.com` and `ghe.example`), `tests/cli.rs:50284` (`receive 7 --no-audit` merges on `github.com`), `tests/cli.rs:46201` (existing `receive` flow on Enterprise fixture `example.test` still passes); tests pass. |
| Contract 3: Git-only steps work on every host | Code check: standalone `sync` calls only `git` in `src/loop/sync.rs`; test `tests/cli.rs:40583` passes with no `gh` on `PATH`. |
| Contract 4: both README texts match the code | `README.md:31-32` and `758-759`; `loop/README.md:653-654`, `666-667` and `711-713`; code check: `grep` finds `gh` in `sync` only in `contribute.rs`. |
| D1/D3/D5: existing hold, lock and safety tests still pass | Tests: `tests/cli.rs:3234` (active hold refuses all three commands), `tests/cli.rs:46323` (receive safety, including no-`gh` unknown-host message), `tests/cli.rs:41290` (`contribute` checks `gh` before sync); tests pass. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` (pass)
- `cargo clippy --locked --quiet --all-targets -- -D warnings` (pass)
- `cargo test --locked --quiet` (pass: 14, 82, 887 passed + 1 ignored, 23 passed)
- `git -c protocol.allow=never -c protocol.file.allow=always ls-remote https://gitlab.com/OWNER/REPO.git` (fatal transport 'https' not allowed)
- `git -c protocol.allow=never -c protocol.file.allow=always ls-remote gitlab.com:OWNER/REPO.git` (fatal transport 'ssh' not allowed)
- Mutant probe in `src/loop/remote.rs`: `known_not_github` forced to false, targeted contribute and receive refusal tests failed with blocked-transport errors; source restored.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b109
Branch: b109-say-clearly-that-contribute-and-receive-work-only-with-github
Fingerprint: HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 39ad6f6ad4bb untracked 208b76282e2e
