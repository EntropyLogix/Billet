# Handoff: B26, round 01

## Summary

`blt-crew status ID` pokazuje słowo kluczowe werdyktu oraz liczbę ustaleń
albo zmian według priorytetu i nie pokazuje już czasów. Nowe
`blt-crew status ID ROUND` pokazuje jedną rundę w całości: ścieżki
dokumentów, całe sekcje Verdict i tytuły ustaleń i zmian. `Next:` oraz
role (`existing, verdict: ...`) używają tego samego słowa kluczowego.

Kod jest w linked worktree `/config/workspace/Billet-b26` (branch
`b26-crew-status-results`, utworzony z `main` 1b271b3), bez commitów.
Zainstalowany crew jest sprzed B21, więc ten handoff nie ma linii
`Worktree:`. Rolę uruchomiłem z głównego checkoutu (`Root:`), a
fingerprint policzyłem w worktree. Audytor powinien czytać kod i liczyć
fingerprint w `/config/workspace/Billet-b26`.

## Changes

- `crew/bin/crew`:
  - `section()` wycina sekcję `## NAME` dokumentu;
  - `verdict()` zwraca `changes needed`, `accepted`, `no findings` (dokładnie
    albo z dalszym tekstem po znaku innym niż litera), `in progress` (pusta
    sekcja albo tekst szablonu decyzji) albo `unrecognized verdict`;
  - `items()` i `tally()` liczą nagłówki `###` w `## Findings` (raport)
    albo `## Changes` (decyzja), z rozbiciem według `(Pn)` zaraz po
    identyfikatorze, w kolejności priorytetów; nagłówki bez priorytetu
    liczą się tylko do sumy;
  - `summary()`: werdykt i, dla zakończonego dokumentu, liczba;
  - `role_status` przyjmuje opcjonalne `ROUND` (cyfry; wiodące zera
    pomijane; `0`, liczba większa od liczby rund i liczby dłuższe niż 4
    cyfry bez zer wiodących są odrzucane komunikatem
    `ID has no round R (review rounds: N).`; inne argumenty dają
    `usage: blt-crew status ID [ROUND]`);
  - `round_detail()` i `detail()` drukują widok rundy;
  - linia `handoff:` w przeglądzie to `present` albo `missing`;
    `modified()` usunięte;
  - `next_step`: decyzja `accepted` daje zamknięcie, `in progress` i
    `unrecognized verdict` dają „the lead continues the round”, reszta
    daje rework;
  - usage: `blt-crew status ID [ROUND]` z opisem w dwóch liniach.
- `crew/SKILL.md`: `status ID [ROUND]` w `description` i `argument-hint`.
- `crew/README.md`, `README.md`: opis nowych linii statusu, reguły
  werdyktu i formy z `ROUND`.
- `tests/cli.rs` (`crew_review_loop`, `crew_shows_people_only_the_usage_forms`):
  przypadki istniejącego kontraktu statusu, opisane w Evidence. Test form
  usage rozpoznaje teraz dowolny opcjonalny argument `[X]`, nie tylko
  `[N]`.

Wynik na prawdziwych danych B23 (`/config/workspace/Billet-b26/crew/bin/crew
status B23` uruchomione w `/config/workspace/Billet`): runda 01 `report
lead: changes needed, 5 findings (P2: 1, P3: 4)`, a `status B23 1` pokazuje
cały werdykt rundy 01, który wcześniej był ucięty, oraz lead-1…lead-5 i
D1…D5.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Słowo kluczowe werdyktu i liczby | `tests/cli.rs:6499` (tabela wariantów werdyktu: dokładne, z dopiskiem, wieloliniowe, `no findings.`, `acceptedly`, `Changes needed`, tekst szablonu, puste → oczekiwana linia `report 3:`); `tests/cli.rs:6528` (`changes needed, 4 findings (P1: 1, P3: 2)`: kolejność priorytetów, nagłówek bez priorytetu, `###` poza `## Findings` nie liczony); `tests/cli.rs:6644` (`decision: changes needed, 1 change`) |
| 1. Bez czasów | `tests/cli.rs:6645` (`status shows no times`), `tests/cli.rs:6647` (`handoff: present`) |
| 2. Widok rundy | `tests/cli.rs:6534` i następna linia (`assert_eq!` całego wyjścia dla `1` i `01`: ścieżki, cały wieloliniowy werdykt, tytuły, raport w toku, `decision: none`) |
| 2. Odmowy | `tests/cli.rs:6540` (`2`, `0`, `00`, 20 cyfr → `has no round`), `tests/cli.rs:6274` (runda przy 0 rundach), `tests/cli.rs:6549` (`x`, `-1`, pusty, dwa argumenty → usage) |
| 3. `Next:` i role | `tests/cli.rs:6601` (decyzja `accepted`, `accepted —` wieloliniowa → zamknięcie; `acceptable` → lead kontynuuje; `changes needed: D1 only` → rework); istniejące `existing, verdict: changes needed` w `crew_review_loop` przechodzi |
| 4. Usage, SKILL.md, README | `tests/cli.rs:6941` (`crew_shows_people_only_the_usage_forms`: `argument-hint` równa się formom usage, `description` kończy się nimi, każde polecenie w README i SKILL.md jest formą usage, łącznie z `status ID ROUND`) |
| 5. Testy i bramki | `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked` w worktree: exit 0; 11 testów jednostkowych i 46 testów w `tests/cli.rs` przeszło |

Mutantów nie uruchamiałem; zgodnie z regułami audytu robią to audytorzy.

## Checks run

- `cargo fmt` (zmienił tylko moje nowe linie w `tests/cli.rs`), potem
  `cargo fmt --check`: OK
- `cargo clippy --all-targets --locked -- -D warnings`: OK
- `cargo test --locked`: 11 + 46 passed, 0 failed
- ręcznie: `crew/bin/crew status B23`, `status B23 1`, `status B23 04`,
  `status B23 9|x|0`, `status B23 1 2` na rejestrze w
  `/config/workspace/Billet`

## Disputed

Brak. Dwie decyzje w granicach kontraktu, do oceny przez leada:
- decyzja z `unrecognized verdict` daje `Next:` „the lead continues the
  round”, a nie rework, bo lead musi poprawić werdykt;
- widok rundy nie drukuje linii `Issue:` ani `Next:`, bo kontrakt mówi
  „shows that round only”.

## Unrelated problems recorded

Brak.

Fingerprint: HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff b0428cfd3859 untracked e69de29bb2d1
