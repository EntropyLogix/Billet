# Handoff: B109, round 04

## Summary

Round 04 fixes D1 and D2 from the round 03 decision. `contribute` now treats
GitHub's `ssh.github.com` SSH endpoint as the same GitHub service as
`github.com` for the fork host check, the GitHub repo ref and the `gh` login
host. It also reads all effective push URLs of `origin` in remote preflight
and refuses a push host on another service before any hold, lock, cleanup or
sync. The contract and scope are unchanged.

## Changes

- `src/loop/remote.rs`: add `is_github_service` for `github.com` and
  `ssh.github.com`, `same_github_service` for host service checks, and
  `github_login_host` for the `gh` login hostname; add unit assertions for the
  SSH endpoint and unrelated hosts.
- `src/loop/sync/contribute.rs`: use `same_github_service` in the fork host
  check; use `is_github_service` in `repo_ref`; add `origin_push_urls` using
  `git remote get-url --push --all origin`, check every effective push URL in
  preflight before the `gh` checks and before holds, locks, cleanup or sync,
  and refuse a push host on another service with the host name and a manual
  `Next:`.
- `tests/cli.rs`: add offline tests for D1, separate HTTPS and SSH URLs on
  GitHub, and the push-host refusal cases with an observer for holds, locks,
  sync and push calls.
- `README.md`, `loop/README.md`: unchanged; the host text still matches the
  code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (round 03): keep GitHub SSH on port 443 working | Code: `src/loop/remote.rs:73-87` (`is_github_service`, `same_github_service`, `github_login_host`), `src/loop/sync/contribute.rs:47` and `:59` (`repo_ref`), `:354` (fork check), `:409` (login host). Test: `tests/cli.rs:41704` `loop_contribute_accepts_a_github_ssh_fork_on_port_443` uses HTTPS upstream on `github.com`, `ssh://git@ssh.github.com:443/CONTRIB/REPO.git` as the fork fetch and push URL, local `insteadOf` rewrites, blocked external Git and a `gh` shim; it checks exit 0, the opened stub pull request, `auth status --hostname github.com`, `pr create --head CONTRIB:contribute/<key>`, and the pushed branch on origin. Passes. Unrelated fork host refusal still passes at `tests/cli.rs:41595`. Unit test checks `same_github_service` at `src/loop/remote.rs:159-164`. |
| D2 (round 03): check the fork push host before a write | Code: `src/loop/sync/contribute.rs:289-305` reads all effective push URLs with `git remote get-url --push --all origin`; `:381-405` checks every push host in `check_contribute_remotes` before `gh`, `ForkLock::acquire`, `acquire_hold`, `checks` and `sync_run` (`contribute` calls `contribute_remote_preflight` first at `:579`). Tests: `tests/cli.rs:41852` `loop_contribute_refuses_a_fork_push_host_from_another_service` covers one `gitlab.com` push URL, one unknown push host, and two push URLs with one `gitlab.com`; it uses blocked external Git, a prunable worktree record and an observer git shim. It checks the exact host refusal and manual `Next:`, unchanged repo state, no hold or lock during refusal or after, the prunable record stays, no `gh` calls, the push-URL preflight ran, and no push, ls-remote, fetch, merge, rebase, cherry-pick, update-ref or worktree add call ran. Passes. Same-service separate HTTPS and SSH URLs pass at `tests/cli.rs:41763` in all three cases (HTTPS fetch + SSH push, SSH fetch + HTTPS push, SSH upstream + HTTPS fork). |
| Contract 1: message, `Next:` and no change for `gitlab.com` and unknown hosts | Tests: `tests/cli.rs:41351` (`contribute` gitlab.com, same and separate forks), `tests/cli.rs:41466` (no hold, lock or cleanup during gitlab refusal), `tests/cli.rs:50549` (receive unknown host before GitHub path), `tests/cli.rs:50610` (no hold or lock during failed receive login), and the push-host test at `tests/cli.rs:41852`; all pass. |
| Contract 2: `github.com` and GitHub Enterprise with a login work as before | Tests: `tests/cli.rs:41978` `loop_contribute_works_with_github_and_enterprise_hosts`, `tests/cli.rs:50819` `loop_receive_takes_a_pull_request_on_github_com`, and `tests/cli.rs:46717` `loop_receive_stops_for_safety`; all pass. |
| Contract 3: Git-only steps work on every host | Code check: `rg -n '"gh"|b"gh"' src/loop/sync.rs` finds no `gh` call in standalone `sync`. Test: `tests/cli.rs:40594` `loop_sync_uses_git_only_on_any_host` passes with no `gh` on `PATH`. |
| Contract 4: both README texts match the code | `README.md:758-759` and `loop/README.md:653-654` say `blt` and the loop work with any Git host, `contribute` and `receive` use GitHub only through `gh`, and `sync` uses only Git; the code check matches. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` (pass)
- `cargo clippy --locked --quiet --all-targets -- -D warnings` (pass)
- `cargo test --locked --quiet` (pass: 14, 0, 82, 893 passed + 1 ignored, 23)
- `git diff --check` (pass)
- `blt-loop fingerprint` in the worktree (output below)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b109
Branch: b109-say-clearly-that-contribute-and-receive-work-only-with-github
Fingerprint: HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 3cd7e0ac304c untracked e779ebfb8827
