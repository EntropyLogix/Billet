# Decision: B37, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Przywróć w dev.md jasną instrukcję wpisania odcisku

- Change: W kroku 3 sekcji **Hand over** napisz prosto, że wynik `cd {{WORKTREE}} && {{CREW}} fingerprint` zastępuje cały tekst po `Fingerprint:` w handoffie, że `Fingerprint:` zostaje na początku tej linii, i że linie `Worktree:` i `Branch:` nad nią zostają takie, jak zapisał je crew. Usuń sprzeczność: teraz „Keep that line … as crew wrote them” każe zostawić bez zmian także linię `Fingerprint:`, a „put its output after” nie mówi, że tekst zastępczy z szablonu (`crew/templates/handoff.md:18`) znika. crew czyta odcisk wzorcem `^Fingerprint: HEAD ` (`crew/bin/crew:360`, `:1089`).
- Where: `crew/roles/dev.md:45-47`.
- Done when: Tekst zawiera słowo „replace” (albo równoważne proste słowo) dla tekstu po `Fingerprint:`, każe zostawić `Fingerprint:` na początku linii i zostawić linie `Worktree:` i `Branch:`; nie każe zostawić bez zmian linii `Fingerprint:`. `crew/roles/dev.md` ma mniej niż 540 słów (`wc -w`). Bramki z README przechodzą.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-2 (`crew/roles/config.md` nie skrócony) | Decyzja osoby: `config.md` zostaje bez zmian, jak `closer*.md`. Doszedł na `main` (caf636a) po napisaniu kontraktu i jest już w prostym stylu. Nie zmieniaj go. |
| Mutanty M2, M5–M9 z raportu lead (przeżyły) | Dotyczą punktów tekstowych sprawdzonych diffem i skryptem; punkt 3 kontraktu nie wymaga dla nich mutantów ani nowych testów. Nie dodawaj testów porównujących te teksty. |

## Decided by the person

- lead-2: osoba wybrała „Wyłączyć jak closer” — `crew/roles/config.md` zostaje bez zmian; w punkcie 1 kontraktu ma stać obok `closer*.md`. Zmianę opisu zgłoszenia robi osoba (`blt update B37 --body -`); deweloper jej nie robi.

## Sources

- `blt show B37`, `.blt/docs/46e9a3/review/round-02/handoff.md`, `.blt/docs/46e9a3/review/round-01/decision.md`.
- `.blt/docs/46e9a3/review/round-02/audit-lead.md` (jedyny raport tej rundy).
- `git diff main...HEAD -- crew/` w `/config/workspace/Billet-b37`; `crew/bin/crew:360`, `:1089`; `crew/templates/handoff.md:18`.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet` (11, 0, 112, 0 passed), mutanty z `cargo test --locked --quiet --test cli crew_` w kopii tymczasowej.
