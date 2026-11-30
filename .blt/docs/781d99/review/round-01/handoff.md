# Handoff: B32, round 01

## Summary

Skrócono teksty dla agentów i zachowano reguły workflow. Dodano regułę `--approved` dla pracy uzgodnionej z osobą oraz pozostawiono nowe znaleziska jako propozycje z `blt note`.

## Changes

- Skrócono workflow `blt start`, payload SessionStart i stały wpis w `AGENTS.md`.
- Uproszczono instrukcje MCP, opis narzędzia `add`, opisy komend i opcji pomocy.
- Uproszczono wybrane komunikaty diagnostyczne rejestru, linked worktrees i `blt check`.
- Zaktualizowano README, szablon handoffu i testy tekstów.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Workflow i SessionStart | `tests/cli.rs:2547-2623`, test `start_covers_workflow_rules_in_order` sprawdza tekst `blt start`, JSON i payload hooka w tej samej kolejności. |
| Wpis `AGENTS.md` | `tests/cli.rs:2418-2494`, test `agent_instruction_line_states_preserve_outside_bytes` sprawdza zapis, idempotencję i zachowanie pozostałych bajtów. |
| Reguła `--approved` w MCP i pomocy | `tests/cli.rs:2737-2792` oraz `tests/cli.rs:6674-6677` sprawdzają opis MCP `add` i stronę `blt help add`. |
| Komendy, opcje, diagnostyka i check | `cargo test --locked` zakończone wynikiem 74 testów CLI i 11 testów biblioteki bez błędów. |
| README i szablon | `git diff --check` zakończone bez błędów. Zmieniono tylko opis reguły w README i tekst szablonu handoffu. |

## Checks run

- `cargo fmt --check` — OK
- `cargo clippy --locked --all-targets -- -D warnings` — OK
- `cargo test --locked` — OK, 11 testów biblioteki, 74 testy CLI i 0 testów doctest zakończonych błędem
- `git diff --check` — OK

## Disputed

Brak.

## Unrelated problems recorded

Nie znaleziono.

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD e9d6b8aa6354e9487161fb3dc3ef0fb82d0dfc74 diff 8922491bb706 untracked e69de29bb2d1
