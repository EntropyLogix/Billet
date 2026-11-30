# Handoff: B29, round 01

## Summary

Przebudowa README porządkuje informacje dla osób korzystających z Billetu.
`README.md` zaczyna się od krótkiego opisu, instalacji, szybkiego startu i
codziennego obiegu issue. Materiał referencyjny znajduje się dalej pod sekcją
`Reference`. `crew/README.md` zaczyna się od prostego opisu pętli dla osoby,
a szczegóły wewnętrzne są później. Zarys nagłówków został zatwierdzony przez
osobę przed przeniesieniem treści.

## Changes

- Przeniesiono podstawowe informacje `README.md` do kolejności `Install`,
  `Quick start`, `Everyday workflow`, a następnie `Reference`.
- Uporządkowano materiał referencyjny pod niższymi nagłówkami i zachowano
  komendy, integracje, format plików, dokumenty, zależności, wydania i zakres.
- Przeniesiono szczegóły wewnętrzne `crew/README.md` za sekcję `The loop`.
- Zmieniono testowy odczyt sekcji command reference tak, aby odpowiadał nowemu
  poziomowi nagłówka.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `README.md` opens with the requested basic sections | `rg -n '^## ' README.md` prints `Install`, `Quick start`, `Everyday workflow`, `Reference`, then `Development` and `License`. |
| Reference material is separated after the basics | `rg -n '^### ' README.md` lists the reference sections under `Reference`, including `Command reference`, `MCP server`, `Issue documents`, `Subtasks and dependencies`, `Releases`, `Agent integrations`, `Optional: blt-crew`, `Issue file format`, and `Scope notes`. |
| Links resolve | A Python link check reports `README.md links ['installation-details'] missing []`. |
| Crew opens with the person-facing loop | `crew/bin/crew flow` output matches the `The loop` section exactly. `crew_review_loop` and `crew_shows_people_only_the_usage_forms` pass in `cargo test --locked --lib --test cli`. |
| Commands remain valid | `cargo test --locked --lib --test cli` passes 11 unit tests and 51 CLI tests. |
| Full project gates pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo +1.89 test --locked` all exit 0. |
| Outline approval | The person approved the proposed README and crew README heading outline before the text was moved. |

## Checks run

- `cargo fmt --all -- --check` — passed.
- `cargo test --locked --lib --test cli` — passed, 11 unit tests and 51 CLI tests.
- `cargo +1.89 test --locked` — passed, 11 unit tests, 50 CLI tests, and doc-tests.
- `cargo clippy --locked --all-targets -- -D warnings` — passed.
- `git diff --check -- README.md crew/README.md tests/cli.rs` — passed.
- `crew/bin/crew flow` matched the `The loop` section.

## Disputed

None.

## Unrelated problems recorded

- `B31` records a completion-command mismatch that was observed in the
  working tree while checking the gates. The mismatch was resolved before the
  final checks, and B29 did not change `src/commands.rs`.

Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff 1420436c0c42 untracked e69de29bb2d1
