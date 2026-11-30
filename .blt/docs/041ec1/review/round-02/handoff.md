# Handoff: B26, round 02

## Summary

Poprawki po decyzji rundy 01 (D1–D3). Nagłówek-placeholder szablonu
(`<auditor>-1 (P?) Title` w raporcie, `D1 (P?) Title` w decyzji) nie jest
już liczony w przeglądzie ani wypisywany w widoku rundy; tekst placeholdera
`crew` bierze z `crew/templates/`, renderując szablon tak samo jak przy
tworzeniu dokumentu. Dodane testy widoku rundy z decyzją, placeholdera
i numerów rund 08, 09 i 010.

Kod jest w linked worktree `/config/workspace/Billet-b26` (branch
`b26-crew-status-results`, z `main` 1b271b3), bez commitów. Fingerprint
policzony w worktree; tam audytor czyta kod i liczy fingerprint.

## Changes

- `crew/bin/crew` (D2):
  - `headings()`: nagłówki `###` sekcji (dawne ciało `items()`);
  - `placeholders()`: renderuje `templates/audit.md` (z `AUDITOR` z nazwy
    `audit-X.md`) albo `templates/decision.md` i zwraca nagłówki `###` tej
    samej sekcji szablonu;
  - `items()`: nagłówki dokumentu bez tych, które są identyczne z
    placeholderami jego szablonu. Z `items()` korzystają i `tally()`
    (przegląd), i `detail()` (widok rundy).
- `tests/cli.rs`:
  - helper `template_heading()` czyta nagłówek `###` z
    `crew/templates/<szablon>` i podstawia `{{AUDITOR}}`;
  - `crew_review_loop`: tabela werdyktów raportu 3 oczekuje teraz liczby
    bez placeholdera; nowe przypadki nagłówków raportu 3; linia
    `decision:` dla decyzji z samym placeholderem; pełny widok rundy 01
    z decyzją; zaktualizowane linie przeglądu rundy 01 po rundzie 02;
  - nowy test `crew_status_reads_rounds_past_07` (10 rund).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 widok rundy z decyzją | `tests/cli.rs:6705` (`assert_eq!` całego `status ID 1`: ścieżka decyzji, cały dwuliniowy werdykt `changes needed: D1 and D2,` z wyjaśnieniem, tylko `D1 (P2) First change` i `D2 (P3) Second change` spod `## Changes`, bez `### not a change` z `## Rejected points`; raport 3 z werdyktem `Changes needed: wrong case` / `second line` wypisanym w całości); `tests/cli.rs:6700` (przegląd: `report 3: unrecognized verdict`, `decision: changes needed, 2 changes (P2: 1, P3: 1)`). Mutanty `detail decision ... Findings`, decyzja jako `decision: none`, ukryty werdykt decyzji, `unrecognized verdict` jako `in progress` w widoku rundy: wszystkie KILLED (`cargo test --locked --test cli crew_review_loop -- --exact` kończy się błędem) |
| D2 placeholder nie liczony | `tests/cli.rs:6523` (raport z samym placeholderem i `no findings.` → `report 3: no findings`, analogicznie `changes needed`, `accepted`); `tests/cli.rs:6721` (`report lead: no findings` w przeglądzie); `tests/cli.rs:6705` (widok rundy: `report lead` z samym placeholderem pokazuje `no findings.` bez linii nagłówka; raport 3 pokazuje tylko `- 3-2 (P?) Real`); `tests/cli.rs:6670` (decyzja z samym `D1 (P?) Title`: `decision: accepted`, `decision: changes needed`) |
| D2 inne nagłówki liczone | `tests/cli.rs:6538` (placeholder + `3-2 (P?) Real` → `1 finding`), `tests/cli.rs:6539` (placeholder + `lead-1 (P?) Title` w raporcie 3 → `1 finding`), `tests/cli.rs:6540` (`3-1 (P?) Real title` + `3-3 (P?) Title` → `2 findings`), asercja `tests/cli.rs:6552` |
| D2 tekst z szablonu | `tests/cli.rs:6177` (`template_heading()` czyta `crew/templates/`), `tests/cli.rs:6513` i `tests/cli.rs:6643` (utworzone dokumenty zawierają nagłówek z szablonu). Mutanty: placeholder dalej liczony, każdy `(P?)` pomijany, `X-1 (P?) Title` dowolnego audytora pomijany, kod z wpisanym starym tekstem przy zmienionym `crew/templates/audit.md` (`### {{AUDITOR}}-1 (P?) Finding title`): wszystkie KILLED |
| D3 rundy 08, 09, 010 | `tests/cli.rs:6766` (`assert_eq!` dla `08`, `09`, `010`, `10` → `Round 08`/`09`/`10` z katalogiem `round-08`/`09`/`10`), `tests/cli.rs:6779` (`011` odrzucone, `review rounds: 10`). Mutant `round_detail "$2"`: KILLED (`cargo test --locked --test cli crew_status_reads_rounds_past_07 -- --exact` kończy się błędem) |

Mutanty uruchomiłem skryptem w katalogu tymczasowym poza repozytorium,
który podmieniał `crew/bin/crew` (i dla jednego mutanta
`crew/templates/audit.md`), uruchamiał wskazany test i przywracał pliki;
wynik: 9 z 9 KILLED. Skrypt usunięty.

## Checks run

- `cargo fmt`, potem `cargo fmt --check`: OK
- `cargo clippy --all-targets --locked -- -D warnings`: OK
- `cargo test --locked`: 11 testów jednostkowych i 47 w `tests/cli.rs`
  przeszło, 0 nieudanych
- ręcznie: `crew/bin/crew status B23` i `status B26 1` z worktree na
  rejestrze w `/config/workspace/Billet`: liczby i widok rundy jak wyżej,
  bez zmian dla dokumentów bez placeholdera

## Disputed

Brak.

## Unrelated problems recorded

Brak.

Fingerprint: HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff 5adba3926465 untracked e69de29bb2d1
