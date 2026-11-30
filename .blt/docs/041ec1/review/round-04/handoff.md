# Handoff: B26, round 04

## Summary

Poprawka po decyzji rundy 03 (D1, P2): test, że raport i decyzja `in
progress` pokazują w widoku rundy (`blt-crew status ID ROUND`) tylko
`in progress`, także gdy mają coś do ukrycia (prawdziwy nagłówek `###` w
raporcie, werdykt szablonu `changes needed | accepted` w decyzji). Kod
`crew/bin/crew` bez zmian: test nie wykazał defektu.

Kod jest w linked worktree `/config/workspace/Billet-b26` (branch
`b26-crew-status-results`, z `main` 1b271b3), bez commitów. Rola
uruchomiona ponownie w worktree zainstalowanym `blt-crew`, który zapisał
linie `Worktree:`/`Branch:` niżej. Fingerprint policzony w worktree.

## Changes

- `tests/cli.rs`, `crew_review_loop` (linie 6647–6663), przypadek tego
  testu kontraktowego, nie nowy test: zaraz po asercji, że świeża decyzja
  rundy 01 zawiera nagłówek szablonu (decyzja nietknięta, werdykt
  `changes needed | accepted`), raport 3 dostaje pusty `## Verdict` i
  nagłówek `### 3-2 (P2) Real` pod `## Findings` obok nagłówka szablonu.
  Asercja porównuje całe wyjście `status ID 1`: pod `report 3`,
  `report lead` i `decision` jest wyłącznie `    in progress`.
- `crew/bin/crew`: bez zmian w tej rundzie.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: raport w toku z `### 3-2 (P2) Real` i decyzja-szablon pokazują tylko `    in progress` | `tests/cli.rs:6656` (`assert_eq!` całego wyjścia `crew_ok(&sub, &["status", &id, "1"])`) |
| D1: mutant (usunięta linia `return` po `printf '    in progress\n'` w `detail()`, `crew/bin/crew:628`) | W worktree mutant wstawiony `sed -i '628{/^        return$/d}'`, potem plik przywrócony z kopii (`cmp` z kopią: identyczny): `cargo test --locked --test cli -- crew` → exit 101, `panicked at tests/cli.rs:6656:5`; lewa strona zawiera `report 3: …/audit-3.md\n    in progress\n    - 3-2 (P2) Real` oraz `decision: …/decision.md\n    in progress\n    changes needed \| accepted` |
| D1: bez mutanta | `cargo test --locked --test cli -- crew` → exit 0, `5 passed; 0 failed` |
| D1: bramki README | patrz „Checks run” |

## Checks run

W `/config/workspace/Billet-b26`, po ostatniej edycji:

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test --locked` → exit 0 (lib: 11 passed; cli: 47 passed; 0 failed)
- `cargo +1.89 test --locked` → exit 0 (11 passed, 47 passed, 0 failed)

## Disputed

Brak.

## Unrelated problems recorded

Brak.

Worktree: /config/workspace/Billet-b26
Branch: b26-crew-status-results
Fingerprint: HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff 776f9ceabc09 untracked e69de29bb2d1
