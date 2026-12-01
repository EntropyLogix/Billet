# Handoff: B41, round 01

## Summary

Dodano pamięć projektu do `blt start`, jego wariantów JSON i hooka oraz do narzędzia MCP `start`. Duża pamięć daje ostrzeżenie w `blt check`, a niedostępna pamięć nie zatrzymuje `start`.

## Changes

- `start` odczytuje i dołącza pełną zawartość `.blt/memory.md` po workflow, gdy pamięć ma fakty. Pusta pamięć nie dodaje treści.
- `start`, `start --json` i `start --hook-json` zachowują swoje formaty, a ostrzeżenie o nieczytelnej pamięci trafia do ostrzeżeń CLI lub wyniku MCP.
- Workflow mówi, że fakty projektu są poniżej, oraz zachowuje polecenia `blt remember TOPIC TEXT` i `blt recall [TOPIC]`.
- `blt check` ostrzega, gdy `memory.md` przekracza 2048 bajtów, bez ustawiania błędnego kodu wyjścia.
- SPEC.md i README.md opisują automatyczne dołączanie pamięci oraz ostrzeżenie rozmiaru.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Workflow includes the memory rule and recording commands | `tests/cli.rs:2584` `start_covers_workflow_rules_in_order` passed; `src/instructions.rs:19` |
| CLI start includes facts and tolerates unreadable memory; check warns above 2048 bytes | `tests/cli.rs:1599-1619` `start_reads_memory_and_check_warns_when_it_is_large` passed |
| Hook JSON includes memory and excludes issue contents | `tests/cli.rs:1943-1970` `session_start_hook_payload_includes_memory_and_is_read_only` passed |
| MCP start includes project memory | `tests/cli.rs:2754-2790` `mcp_initialize_protocol` passed |
| Start output and warning implementation | `src/commands.rs:1740-1824`, `src/commands.rs:1973-2029` |
| Documentation updated | `SPEC.md:328-342`, `README.md:75-78` |

## Checks run

- `cargo fmt --check` — passed.
- `cargo clippy --locked -- -D warnings` — passed.
- `cargo test --locked --lib` — 11 passed.
- Targeted CLI tests for start, hook, MCP, workflow, and size warning — passed.
- `cargo test --locked` — failed only at pre-existing `crew_shows_people_only_the_usage_forms` (`tests/cli.rs:10420`), where the already modified crew command output lacks the expected archive usage lines. The 112 other tests passed.

## Disputed

## Unrelated problems recorded

The full-suite failure in `crew_shows_people_only_the_usage_forms` concerns pre-existing changes in `crew/` and is outside B41.

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 834de40beb03 untracked 622f4c78e691
