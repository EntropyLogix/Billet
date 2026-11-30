# Handoff: B26, round 03

## Summary

Poprawka po decyzji rundy 02 (D1, P3): testy wielkości liter słów
kluczowych `accepted` i `no findings`. Werdykty `Accepted` i `No findings.`
raportu oraz `Accepted` decyzji są pokazywane jako `unrecognized verdict`;
decyzja z `Accepted` daje `Next:` „the lead continues the round”. Kod
`crew/bin/crew` bez zmian (żaden test nie wykazał defektu).

Kod jest w linked worktree `/config/workspace/Billet-b26` (branch
`b26-crew-status-results`, z `main` 1b271b3), bez commitów. Rola
uruchomiona w worktree przez `crew/bin/crew` z `main`, bo zainstalowany
`blt-crew` (`~/.claude/skills/blt-crew/bin/crew`) nie obsługuje worktree
i odmawiał (`blt: issue B26 not found`); linie `Worktree:`/`Branch:` są
zapisane niżej. Fingerprint policzony w worktree.

## Changes

- `tests/cli.rs`, `crew_review_loop`:
  - tabela werdyktów raportu 3: nowe wiersze `("Accepted", "unrecognized
    verdict")` i `("No findings.", "unrecognized verdict")` (linie 6526–6527);
  - tabela werdyktów decyzji: nowy wiersz `"Accepted"` →
    `unrecognized verdict`, `Next: blt-crew audit {id} (the lead continues
    the round)` (linie 6663–6667).
- `crew/bin/crew`: bez zmian w tej rundzie.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: raport `Accepted`, `No findings.` → `unrecognized verdict` | `tests/cli.rs:6533` (asercja pętli tabeli raportu 3: `  report 3: unrecognized verdict`) |
| D1: decyzja `Accepted` → `unrecognized verdict` i `Next:` lead kontynuuje rundę | `tests/cli.rs:6676` (asercja pętli tabeli decyzji: linia `decision:` i koniec `Next:`) |
| D1: mutant `accepted \| accepted[!A-Za-z]* \| Accepted*)` | W worktree, mutant wstawiony `sed`em do `verdict()` w `crew/bin/crew`, potem przywrócony (`cmp` z kopią: identyczny): `cargo test --locked --test cli -- crew` → exit 101, `panicked at tests/cli.rs:6533:9: verdict "Accepted"`. Dodatkowo z tymczasowo usuniętym wierszem `Accepted` raportu: exit 101, `panicked at tests/cli.rs:6675:9: decision verdict "Accepted"` (przypadek decyzji sam zabija mutanta; 6675 = 6676 przesunięte o usunięty wiersz) |
| D1: mutant `'no findings' \| 'no findings'[!A-Za-z]* \| 'No findings'*)` | Jak wyżej: exit 101, `panicked at tests/cli.rs:6533:9: verdict "No findings."` |
| D1: bez mutanta | `cargo test --locked --test cli -- crew` → exit 0, `5 passed; 0 failed` |
| D1: bramki README | patrz „Checks run” |

## Checks run

W `/config/workspace/Billet-b26`, po ostatniej edycji:

- `cargo fmt --all -- --check` → exit 0
- `cargo test --locked --lib --test cli` → exit 0 (lib: 11 passed; cli: 47 passed)
- `cargo +1.89 test --locked` → exit 0 (11 passed, 47 passed, 0 failed)
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0

## Disputed

Brak.

## Unrelated problems recorded

Brak nowych wpisów. Uwaga dla osoby: zainstalowany `blt-crew` jest starszy
niż `crew/bin/crew` z `main` i nie obsługuje linked worktree; to kwestia
instalacji, nie kodu, więc nie dodałem propozycji.

Worktree: /config/workspace/Billet-b26
Branch: b26-crew-status-results
Fingerprint: HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff 525cf32193d7 untracked e69de29bb2d1
