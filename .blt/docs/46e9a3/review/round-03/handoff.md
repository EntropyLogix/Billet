# Handoff: B37, round 03

## Summary

Poprawka D1 z rundy 02: krok 3 sekcji **Hand over** w `crew/roles/dev.md` mówi teraz prosto, że wynik `fingerprint` zastępuje cały tekst po `Fingerprint:`, że `Fingerprint:` zostaje na początku linii, i że linie `Worktree:` i `Branch:` zostają takie, jak zapisał je crew. Inne pliki bez zmian.

## Changes

- D1: `crew/roles/dev.md:44-48` — krok 3 przepisany:
  „run `cd {{WORKTREE}} && {{CREW}} fingerprint`. In the handoff, replace all the text after `Fingerprint:` with its output. Keep `Fingerprint:` at the start of that line. Keep the `Worktree:` and `Branch:` lines above it as crew wrote them. crew reads all three lines.”
  Usunięte zdanie „Keep that line … as crew wrote them”, które kazało zostawić bez zmian także linię `Fingerprint:`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: „replace” dla tekstu po `Fingerprint:` | `crew/roles/dev.md:45-46` (odczytane `grep -n`): „replace all the text after `Fingerprint:` with its output” |
| D1: `Fingerprint:` na początku linii | `crew/roles/dev.md:46-47`: „Keep `Fingerprint:` at the start of that line.” |
| D1: linie `Worktree:` i `Branch:` zostają | `crew/roles/dev.md:47-48`: „Keep the `Worktree:` and `Branch:` lines above it as crew wrote them.” |
| D1: brak polecenia, by zostawić linię `Fingerprint:` bez zmian | `crew/roles/dev.md:44-48`; zdanie „Keep that line” usunięte (`git diff -- crew/roles/dev.md`) |
| D1: mniej niż 540 słów | `wc -w crew/roles/dev.md` → `472` |
| D1: bramki z README | patrz „Checks run” |

## Checks run

W `/config/workspace/Billet-b37`, po ostatniej edycji:

- `cargo fmt --all -- --check` → kod wyjścia 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` → kod wyjścia 0.
- `cargo test --locked --quiet` → `11 passed`, `0 passed`, `112 passed`, `0 passed`; 0 failed.

Żaden test nie porównuje tekstu kroku 3 (`grep -rn "put its output\|Keep that line\|replace the text after" tests/` — brak trafień), więc testy nie wymagały zmian. Mutantów nie robiłem: D1 to punkt tekstowy (punkt 3 kontraktu).

## Disputed

Brak.

## Unrelated problems recorded

Brak.

Worktree: /config/workspace/Billet-b37
Branch: b37-crew-basic-english
Fingerprint: HEAD 16b447e8d8d8fd1166daa7e2df3dd25916b45758 diff 927a45207dc0 untracked e69de29bb2d1
