# Decision: B21, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Zmienna `ROOT` ze środowiska nie może wyłączać przekierowania

- Change: crew ignoruje wartości swoich wewnętrznych zmiennych odziedziczone ze środowiska (co najmniej `ROOT`, a także `CODE`, `BRANCH`, `BLT`, `WORKTREE`), tak by wybór rejestru zawsze szedł przez `locate`. Dziś `locate` kończy się od razu przy niepustym `ROOT`, więc z `ROOT` w środowisku crew w linked worktree czyta kopię `.blt` z brancha.
- Where: `crew/bin/crew` (`locate` i inicjalizacja zmiennych na początku skryptu); test w `tests/cli.rs` (`crew_linked_worktree` albo obok).
- Done when: `ROOT=/tmp blt-crew status ID` uruchomione w linked worktree pokazuje stan z rejestru głównego checkoutu (status i rundy jak bez `ROOT`), a test uruchamia crew z ustawionym `ROOT` i sprawdza `Root:` głównego checkoutu oraz że kopia z brancha nie została zmieniona. Mutant przywracający wczesny powrót przy odziedziczonym `ROOT` powoduje niepowodzenie testu.

### D2 (P3) Testy ostrzeżenia o nieistniejącym worktree i odmowy dla repozytorium bare

- Change: dodaj testy (a) handoffu, którego linia `Worktree:` wskazuje nieistniejący katalog — nagłówek audytora i `status` pokazują `WARNING: the recorded worktree … does not exist.`; (b) crew uruchomionego w linked worktree repozytorium bare — odmowa z kodem 2 i komunikatem, że nie ma głównego checkoutu z rejestrem.
- Where: `tests/cli.rs`.
- Done when: mutant zamieniający w `code_state` `if [ ! -d "$code_dir" ]; then` na `if false; then` oraz mutant zamieniający w `locate` `grep -qx bare &&` na `grep -qx nevermatches &&` powodują niepowodzenie testów (sprawdzone w kopii ze świeżym buildem: testy wołają crew przez `env!("CARGO_MANIFEST_DIR")`).

### D3 (P3) Zawijanie akapitów w rolach

- Change: zawiń do szerokości sąsiednich akapitów linie wydłużone podstawieniem `{{BLT}}` i nowe akapity; usuń pustą linię między punktami listy „While you work” w `crew/roles/dev.md`. Treść bez zmian. Linia `Fingerprint:` w `crew/templates/handoff.md` zostaje jednoliniowa.
- Where: `crew/roles/dev.md`, `crew/roles/auditing.md`, `crew/roles/architect.md`, `crew/roles/designer.md`, `crew/roles/splitting.md`.
- Done when: `git diff -U0 main -- crew/roles/ | grep '^+[^+]' | awk 'length($0)-1 > 76'` nie wypisuje nic, a lista w `dev.md` nie ma pustej linii między punktami.

### D4 Rebase na `main` przed oddaniem rundy 02

- Change: przed oddaniem zrób `git rebase main` brancha `b21-crew-worktrees` (najpierw zacommituj albo odłóż WIP na branchu; bez commitowania `.blt`). `main` ma commit B16 `6a8cbb3`; scalenie daje konflikt treści w `README.md` (`crew/README.md` i `tests/cli.rs` scalają się automatycznie). Rozwiąż konflikt, zachowując zmiany obu stron.
- Where: worktree `/config/workspace/Billet-b21`.
- Done when: `main` jest przodkiem `HEAD` brancha, bramki (`cargo test --locked`, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`) przechodzą na zrebase'owanym kodzie, a handoff rundy 02 ma fingerprint policzony po rebase i opisuje rozwiązanie konfliktu.

## Rejected points

| Point | Reason |
| --- | --- |
| — | Brak innych raportów w rundzie 01; wszystkie punkty raportu prowadzącego potwierdzone (lead-1 sondą, lead-2 mutantami, lead-3 odczytem plików). |

## Decided by the person

- Rebase na `main` w rundzie 02, przed oddaniem (D4), aby audyt objął rozwiązanie konfliktu z B16.

## Sources

- `.blt/docs/40bb9f/review/round-01/audit-lead.md` — lead-1 → D1, lead-2 → D2, lead-3 → D3; „Not verified” (konflikt z `main`) → D4 po decyzji osoby.
