# Decision: B37, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Zachowaj wymóg odpowiedzi na każdą wiadomość

- Change: Uzupełnij skrócony tekst wspólnych reguł o wymóg odpowiadania osobie przy każdej wiadomości.
- Where: `crew/roles/common.md`, akapit otwierający.
- Done when: Tekst jasno wymaga odpowiedzi na każdą wiadomość i pozostaje krótszy lub równie krótki jak wersja bazowa.

### D2 (P2) Zachowaj działanie po zgodzie osoby przy dużej pracy

- Change: Przywróć w instrukcji dewelopera jasne działanie po pytaniu o przekazanie pracy do architekta: po zgodzie osoby deweloper kontynuuje bieżącą pracę.
- Where: `crew/roles/dev.md`, sekcja **Large work**.
- Done when: Instrukcja zawiera warunek „Continue if the person says so” albo równoważne proste zdanie, a test lub przegląd tekstu potwierdza oba warianty odpowiedzi.

### D3 (P2) Zachowaj jedno miejsce decyzji projektowych

- Change: Przywróć ogólny wymóg utrzymywania wszystkich decyzji projektowych w jednym aktualnym dokumencie, przy zachowaniu zakazu powtarzania lub zmiany decyzji architektury.
- Where: `crew/roles/designer.md`, sekcja **Add to the contract**.
- Done when: Instrukcja wymaga jednego miejsca dla każdej decyzji oraz niezmieniania decyzji architektury; test `crew_review_loop` nadal przechodzi.

## Rejected points

| Point | Reason |
| --- | --- |
| Brak dodatkowych punktów | Nie rozpoczął się żaden raport dodatkowego audytora; nie było punktów do rozstrzygnięcia. |

## Decided by the person

Brak punktów wymagających decyzji osoby.

## Sources

- `blt show B37` i `.blt/docs/46e9a3/review/round-01/handoff.md`.
- `crew/SKILL.md`, `crew/README.md` oraz zmienione pliki `crew/roles/*.md` w `/config/workspace/Billet-b37`.
- `cargo test --locked --quiet` (103/103), `cargo test --locked --test cli --quiet crew_shows_people_only_the_usage_forms`, `crew_review_loop`, `crew_closer`, `cargo fmt --all -- --check` i `cargo clippy --locked --all-targets --quiet -- -D warnings`.
