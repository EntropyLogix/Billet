# Handoff: B227, round 01

## Summary

`receive` now reads the first entry of a role list and the first agent of an `agent` list in `audit_profile`, and keeps named agent lookup from B226.

## Changes

- `src/loop/receive/audit.rs:542-571`: in `entry_to_role`, take `items.first()` when a role entry is a JSON array, then resolve a named agent string via `supervisor.agents` (already present from B226), then take `list.first()` when `agent` is a JSON array. Read `model` and `effort` from the resolved entry.
- `tests/cli.rs:70961-71133`: add `loop_receive_uses_first_entry_and_agent_from_audit_lists` covering four cases (`lists-objects-and-agent`, `lists-with-named-agents`, `single-with-agent-list`, `single-entries`). Each case runs `receive 7 --audit-only` and checks exit code `0`, no `"role without an agent"` error, `Verdict: accepted`, exact call order, role text, and model/effort arguments.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `audit.lead` as a list of entries | `tests/cli.rs:70966-71001` (`lists-objects-and-agent`) and `tests/cli.rs:71003-71027` (`lists-with-named-agents`): first entry (`claude`, `m-lead-1`/`m-named-lead`, `low`) runs with `Role: lead` |
| `audit.extra` item as a list of entries | `tests/cli.rs:70966-71001` (`lists-objects-and-agent`) and `tests/cli.rs:71003-71027` (`lists-with-named-agents`): first entry (`codex`, `m-extra-1`/`m-named-extra`, `medium`/`high`) runs with `Role: audit-2` |
| `agent` as a list (in a role list, in a single object, in a named agent, and with empty effort on `agy`) | `tests/cli.rs:70966-71051` (`lists-objects-and-agent`: `["codex", "agy"]` and `["agy", "devin"]` with `""` effort; `lists-with-named-agents`: named entries with `["claude", "codex"]` and `["codex", "claude"]`; `single-with-agent-list`: single `lead` object with `["claude", "codex"]` and single named `extra` entry with `["codex", "claude"]`) |
| Named agents resolved (B226 note) | `tests/cli.rs:70923-70959` (`loop_receive_reads_named_agents_in_the_audit_profile`) and `tests/cli.rs:71003-71051` (`lists-with-named-agents`, `single-with-agent-list`) |
| Profile with single entries works as before | `tests/cli.rs:71053-71073` (`single-entries`): `codex` (`m-single-extra`, `medium`) and `claude` (`m-single-lead`, `low`) run and return `Verdict: accepted` |
| Out of scope: usage-limit fallback in `receive` | Not changed |
| README gates pass | See `Checks run` below |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (`FMT_OK`).
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed (`CLIPPY_OK`).
- `cargo clippy --quiet --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed (`WIN_CLIPPY_OK`).
- `cargo test --quiet --locked`: passed (exit code `0`; suites: `14 passed`, `0 passed`, `78 passed`, `875 passed; 0 failed; 1 ignored`, `23 passed`, `0 passed`, `0 passed`; `990 passed, 0 failed, 1 ignored`).

Note: the first full test run failed only on the new test because `extra[1]` used `["agy", "claude"]` with `"effort": ""`, which `src/loop/config.rs` rejects because `claude` requires non-empty `effort`. Changed `extra[1]` to `["agy", "devin"]`, then reran `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, and the Windows clippy check; all passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b227
Branch: b227-let-receive-use-a-profile-whose-lead-or-extra-auditor-is-a-list-of-agents
Fingerprint: HEAD 3c0c65605432a8c2bb513c36dbdb1a6d5254eacb diff af28cd6b9caf untracked e69de29bb2d1
Change: 0e90b1fe2b6218ec92d5638fd0b50a6a95efb3d2
Change base: 3c0c65605432a8c2bb513c36dbdb1a6d5254eacb
Change tree: e900817dba8d397888ceba6839378e06573a5d22
