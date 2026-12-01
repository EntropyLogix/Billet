# Audit: B22, round 01 (lead)

## Verdict

## Code state

## Findings

### lead-1 (P?) Title

- Where:
- Problem:
- Reproduce:
- Expected:

## Verified claims

## Not verified
# Audit: B22, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` zgłosił zmianę względem handoff. Handoff wskazuje `HEAD 98907804f3217372f494b5fce10bf9ae0243d5bf diff 39b647da69ce untracked e69de29bb2d1`, a bieżący stan wskazuje `HEAD c0420d89021536bb69a52cf6824d6d341962eb53 diff db6b11493426 untracked e69de29bb2d1`. Zgodnie z instrukcją audyt objął kod w bieżącym worktree.

## Findings

- **lead-1 — P1** — `git tag --list v1.2.0`, `blt list --release 1.2.0`, kontrakt B22. Wymagane wydanie nie jest zakończone. Tag `v1.2.0` nie istnieje, a `blt list --release 1.2.0` nie zwraca zamkniętych zależności. Odtworzenie: uruchom powyższe dwa polecenia. Oczekiwany wynik: tag istnieje, a `blt release 1.2.0` przypisuje wydanie zamkniętym zależnościom. Jest to czynność osoby prowadzącej wydanie wskazana w handoff, więc wymaga decyzji osoby.
- **lead-2 — P2** — `README.md:103` i bramka `cargo test --locked`. Mutant M3 zmienia `--tag v1.2.0` na `--tag v1.1.0`, a pełny test nadal przechodzi. Odtworzenie: zmień ten tag w kopii repozytorium i uruchom `cargo test --locked`. Oczekiwany wynik: kontrola wersji instalacji ze źródeł wykrywa rozbieżność. W repozytorium nie ma automatycznego testu tego wymagania. Rekomendacja: osoba powinna zdecydować, czy dodać kontrolę metadanych, czy zaakceptować ręczną weryfikację.
- **lead-3 — P2** — `.github/workflows/release.yml:18-25` i `cargo test --locked`. Mutant M4 usuwa krok sprawdzający zgodność taga z wersją pakietu, a test nadal przechodzi. Odtworzenie: usuń ten krok w kopii repozytorium i uruchom test biblioteki. Oczekiwany wynik: test lub kontrola workflow wykrywa brak bramki taga. Rekomendacja: osoba powinna zdecydować, czy wymagać testu workflow lub skryptu kontrolnego.

## Verified claims

- `Cargo.toml:3` i `Cargo.lock:7` zawierają wersję `1.2.0`.
- `README.md:103` wskazuje `--tag v1.2.0`.
- `cargo fmt --check` zakończył się kodem 0.
- `cargo clippy --locked --all-targets -- -D warnings` zakończył się kodem 0.
- `cargo test --locked` zakończył się kodem 0: 11 testów jednostkowych, 152 testy CLI i 0 niepowodzeń.
- `cargo package --locked --allow-dirty` zakończył się kodem 0 i zweryfikował `billet v1.2.0`.
- Workflow wydania uruchamia się dla tagów `v*` w `.github/workflows/release.yml:3-5`, buduje artefakty i publikuje je przez `gh release create` w liniach 98-103.
- Repozytorium nie zawiera osobnego pliku changelogu. Handoff prawidłowo wskazuje istniejące generowanie notatek GitHub przez `gh release create --generate-notes`.
- Mutant M1 zmieniający wersję w `Cargo.toml` i mutant M2 zmieniający wersję pakietu w `Cargo.lock` zostały zabite przez `cargo test --locked`, który odrzucił niespójny lockfile.
- Mutant M3 zmieniający tag w README oraz mutant M4 usuwający kontrolę taga w workflow przeżyły `cargo test --locked`, co stanowi punkty `lead-2` i `lead-3`.

Żaden inny raport audytora nie był dostępny przy sprawdzeniu statusu B22. Crew nie widzi audytora, który jeszcze nie rozpoczął pracy.

## Not verified

- Utworzenie taga i wykonanie `blt release 1.2.0` pozostają niewykonane. Nie uruchamiałem tych poleceń, ponieważ zmieniają stan wydania i należą do osoby prowadzącej wydanie.
