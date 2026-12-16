# Handoff: B184, round 01

## Summary

The PowerShell install test server in `tests/cli.rs` now sets each accepted
stream blocking before it reads and writes. A failed write panics in the
server thread, so the test fails with that error. Product code is unchanged.

## Changes

- `tests/cli.rs:27593`: `stream.set_nonblocking(false).unwrap();` on each
  accepted stream, before the read loop and the writes.
- `tests/cli.rs:27619-27633`: replaced `let _ = stream.write_all(...)` with
  `.expect("write 404 response")`, `.expect("write response header")` and
  `.expect("write response body")`. The panic reaches the test through
  `server.join().unwrap()` at `tests/cli.rs:27777`.
- No product code changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Done when 1: test passes 10 of 10 on billet-mac | `tmp/remote-test.sh billet-mac /config/workspace/Billet-b184 'for i in 1 2 3 4 5 6 7 8 9 10; do cargo test --locked --test cli powershell_install_script_validates_alias_before_writes; done'`: exit 0; 10 runs `test result: ok. 1 passed; 0 failed; 0 ignored` (6.21-6.66 s each). Log: `/config/workspace/Billet/tmp/remote/billet-mac-20261216-170412.log`. PowerShell was missing on billet-mac (the first run skipped in 0.00 s, log `billet-mac-20261216-170220.log`); I installed portable PowerShell 7.7.1 in `~/.local/share/powershell-7.7.1` and linked `~/.local/bin/pwsh` for the run. |
| Change: each accepted stream is blocking | `tests/cli.rs:27593`, before the read loop and all writes. |
| Change: a failed write is not silent | `.expect(...)` at `tests/cli.rs:27623`, `27632`, `27633`; `server.join().unwrap()` at `tests/cli.rs:27777`. Negative probe on billet-mac with `set_nonblocking(true)` instead of `false`: exit 101, `thread '<unnamed>' panicked at tests/cli.rs:27633:44: write response body: Os { code: 35, kind: WouldBlock, message: "Resource temporarily unavailable" }`. |
| Change: product code does not change | `git diff --stat` in the worktree: only `tests/cli.rs` (10 insertions, 5 deletions). |
| Done when 2: CI on main after merge is green on all three systems | Not verified. It needs the merge and the CI run on main, outside the developer role. |
| Done when 3: README gates pass | `cargo fmt --check`: exit 0. `cargo clippy --locked --all-targets -- -D warnings`: exit 0. `cargo test --locked`: exit 0 (cli: 576 passed, 0 failed, 1 ignored; loop_prompts: 23 passed). `cargo package --locked`: exit 0, packaged and verified blt 1.5.2. |

## Contract notes

None.

## Checks run

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked`
- `cargo fmt --check` and `cargo test --locked --test cli powershell_install_script_validates_alias_before_writes` locally before the full gates (1 passed)
- `cargo package --locked`
- `tmp/remote-test.sh billet-mac /config/workspace/Billet-b184 'for i in 1 2 3 4 5 6 7 8 9 10; do cargo test --locked --test cli powershell_install_script_validates_alias_before_writes; done'` (10 of 10 passed)
- Negative probe on billet-mac with the accepted stream non-blocking (test failed with `WouldBlock`, as expected)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b184
Branch: b184-keep-the-install-test-server-blocking-on-macos
Fingerprint: HEAD 2058df7143421ecbfb68b7c56f03d3164bf46005 diff 54b9a96fe1c7 untracked e69de29bb2d1
Change: 5ec39e72bce1ab1f9487086bdf93e09805ee48cb
Change base: 2058df7143421ecbfb68b7c56f03d3164bf46005
Change tree: c59fb72c433e62bfed937eccc90ffcc9acab0e18
