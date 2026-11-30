# Audit: B37, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` zgadza się z handoffem: HEAD `9ac7d2efce547ed5e372ecb53866711ed2b530d0`, diff `deba7bb90ae4`, untracked `e69de29bb2d1`.

## Findings

### lead-1 (P2) Odpowiedź na każdą wiadomość została osłabiona

- Where: `crew/roles/common.md:3-7` (zmiana względem poprzedniej wersji).
- Problem: Poprzednia reguła wymagała odpowiedzi osobie przy każdej wiadomości (`every message included`). Nowy tekst mówi tylko „Write to the person”, więc usuwa wymóg odpowiadania na każdą wiadomość.
- Reproduce: Porównanie `git show HEAD:crew/roles/common.md` z bieżącym plikiem pokazuje usunięcie frazy `every message included`.
- Expected: Skrót zachowuje wymóg odpowiedzi na każdą wiadomość, używając krótszego sformułowania.

### lead-2 (P2) Brak instrukcji kontynuowania po zgodzie osoby

- Where: `crew/roles/dev.md:15-17` (sekcja **Large work**).
- Problem: Poprzednia reguła mówiła, aby po pytaniu o przekazanie do architekta kontynuować, gdy osoba wyrazi zgodę. Nowy tekst kończy się na samym pytaniu i nie opisuje działania po odpowiedzi.
- Reproduce: Porównanie diffu pokazuje usunięcie zdania `Continue if the person says so.`
- Expected: Po zgodzie osoby deweloper kontynuuje pracę w bieżącej roli; po odmowie stosuje zwykły przepływ.

### lead-3 (P2) Usunięto wymóg trzymania decyzji projektowych w jednym miejscu

- Where: `crew/roles/designer.md:23-27` (sekcja **Add to the contract**).
- Problem: Poprzednia reguła wymagała trzymania każdej decyzji w jednym miejscu. Nowy tekst mówi tylko, by nie powtarzać ani nie zmieniać decyzji architektury, więc nie zachowuje ogólnego wymogu jednego źródła decyzji.
- Reproduce: Porównanie diffu pokazuje usunięcie zdań `Keep every decision in one place` i `do not restate or change its decisions` w ich pierwotnym zakresie.
- Expected: Projektant utrzymuje wszystkie decyzje w jednym aktualnym dokumencie i nie dubluje decyzji architektury.

## Verified claims

- Punkt 1: częściowo potwierdzony. `cargo test --locked --test cli --quiet crew_shows_people_only_the_usage_forms` zakończył się powodzeniem; test w `tests/cli.rs:9680` potwierdza `Syntax:`, `argument-hint`, formy użycia i niezmienione teksty closerów. Skany słów potwierdzają, że `crew/SKILL.md` i każdy zmieniony plik roli jest krótszy; `git diff --quiet HEAD -- crew/roles/closer*.md` potwierdził brak zmian closerów.
- Punkt 2: findingi lead-1, lead-2 i lead-3 pokazują, że pełne zachowanie nie zostało zachowane. Pozostałe placeholdery, nagłówki i słowa werdyktu zachowały się w porównaniu plików.
- Punkt 3: potwierdzony dla tekstu. `crew/roles/auditing.md` opisuje wybór punktów przez audytora, testy tylko dla danego punktu oraz listę punktów z mutantem i bez niego. Mutant nie jest potrzebny: to reguła tekstowa, a nie zachowanie produktu.
- Punkt 4: potwierdzony dla tekstu. `crew/roles/common.md:20-23` wymaga cichego wyjścia narzędzi i czytania diffu; `crew/README.md` zawiera tę samą regułę. Mutant nie jest potrzebny: to reguła tekstowa.
- Punkt 5: potwierdzony. `cargo test --locked --quiet` zakończył się wynikiem 103/103 testów, `cargo fmt --all -- --check` zakończył się kodem 0, a `cargo clippy --locked --all-targets --quiet -- -D warnings` zakończył się kodem 0. `crew_review_loop` i `crew_closer` również przeszły. Mutant nie jest potrzebny: zmiana dotyczy README i tekstów, a zachowanie CLI zostało sprawdzone bezpośrednio.

## Not verified

Brak.
