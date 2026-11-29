# Decision: B6, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Naprawić wykrywanie najnowszego wydania w instalatorze

- Change: zmienić obsługę przekierowania `/latest`, tak aby działała w PowerShell 7 i Windows PowerShell 5.1, oraz zachować brak zmian przy błędzie.
- Where: `install.ps1:22-31`.
- Done when: lokalny fake release HTTP z 302 przechodzi `install.ps1` bez `-Version` w PowerShell 7, a probe checksum mismatch nadal kończy się bez katalogu instalacji; przypadek bez `-Version` jest objęty testem/probem.

### D2 (P2) Rozpoznawać każdy CRLF w `memory.md`

- Change: traktować co najmniej jeden CRLF jako `CRLF line endings`, pominąć tolerant read i nie emitować wtórnego `memory.md missing header`.
- Where: `src/check.rs:782-807`.
- Done when: `memory.md` z jedną i wieloma liniami CRLF daje dokładnie właściwy problem i podpowiedź `git add --renormalize .blt`; `blt remember` nie próbuje parsować uszkodzonego pliku.

### D3 (P2) Naprawiać zmieniony `.gitattributes` przez `blt init`

- Change: gdy plik istnieje, ale nie zawiera dokładnej linii `* text eol=lf`, `init` ma ją dopisać lub odtworzyć bez usuwania pozostałych reguł.
- Where: `src/store.rs:212-215`.
- Done when: po zmianie pliku na `* text` komenda `blt init --no-hooks` dodaje wymaganą linię, a następne `blt check` nie zgłasza problemu.

### D4 (P2) Dodać testy Linuxowe dla reguł CRLF i naprawy

- Change: dodać testy niezależne od platformy dla CRLF w issue, `config.json` i `memory.md`, brakującego i zmienionego `.gitattributes`, dokładnych podpowiedzi oraz naprawy przez `init`.
- Where: `tests/cli.rs`.
- Done when: `cargo test --locked` uruchamia te testy na Linuxie i mutacje wyłączające każde z tych zachowań nie przechodzą.

### D5 (P1) Ustawić powłokę kroku tagu w release workflow

- Change: nadać krokowi sprawdzania wersji jawną powłokę zgodną z jego składnią albo przepisać go na PowerShell.
- Where: `.github/workflows/release.yml:18-24`.
- Done when: krok jest poprawny na `ubuntu-latest` i `windows-latest`; nie jest parsowany przez `pwsh` jako Bash.

### D6 (P2) Ograniczyć testy POSIX do Unix

- Change: objąć `crew` helper oraz `crew_review_loop` i `release_scripts_trust_only_published_checksums` bramkami `cfg(unix)`; nie uruchamiać `sh`, `uname`, `tar` ani ścieżek z separatorem `:` na Windowsie.
- Where: `tests/cli.rs:5263-5303`, `5522-5523`.
- Done when: testy dla targetu Windows kompilują się bez prób uruchamiania tych POSIX-only funkcji.

### D7 (P2) Dodać wymagane testy Windows-only

- Change: dodać pod `cfg(windows)` test ścieżek z `/` w wyjściu tekstowym i JSON oraz test nieudanej podmiany pliku, gdy cel jest otwarty przez inny proces.
- Where: `tests/cli.rs`.
- Done when: oba testy kompilują się dla `x86_64-pc-windows-msvc` i `aarch64-pc-windows-msvc`; ich uruchomienie zostaje wykonane w B9.

### D8 (P3) Normalizować separatory tylko na Windowsie

- Change: zachować literalny backslash w nazwach plików na Unixie, a na Windowsie emitować `/` w każdym tekście i JSON.
- Where: `src/store.rs:59`, `src/domain.rs:5`, `src/integration.rs:27-51`.
- Done when: unixowy plik o nazwie zawierającej `\\` jest raportowany z tą nazwą, a Windowsowe ścieżki mają `/`.

### D9 (P3) Poprawić liczbę archiwów w README

- Change: zastąpić „the four archives” liczbą zgodną z sześcioma targetami release workflow.
- Where: `README.md:54`.
- Done when: opis release workflow wymienia wszystkie sześć archiwów i nadal zawiera Windows install oraz POSIX shell dla crew.

## Rejected points

| Point | Reason |
| --- | --- |
| `claude-1` | Osoba przeniosła wykonanie CI, release i ręczną weryfikację Windows do B9; B9 zależy od B6. |
| `claude-7` — test instalatora uruchamiany na Windowsie | Uruchomienie należy do B9; B6 nadal musi dostarczyć testy slash/rename i probe Linuxowy z D1. |
| `claude-9` | Kontrakt nie wymaga nowych wariantów `ProblemKind`; zachowanie i komunikaty są wymagane niezależnie od nazw enum. |
| `claude-11` | Wspólna funkcja byłaby refaktoryzacją, bez naruszenia zachowania kontraktowego. |
| `claude-12` | Martwa gałąź nie zmienia zachowania ani warunku odbioru. |
| `claude-13` — dodatkowe rozszerzenia SPEC | Aktualny SPEC już zapisuje CRLF i separatory; wymagane doprecyzowanie dotyczy tylko liczby archiwów w README (D9). |
| `claude-14` | Pinowanie akcji zewnętrznej nie jest częścią kontraktu B6. |

## Decided by the person

Osoba otrzymała pytanie o kompletność raportów i o cross-check. Raport `audit-claude.md` jest jedynym raportem audytora widocznym w `crew status B6`; odpowiedź „kontynuuj” została potraktowana jako zgoda na użycie obecnych raportów. Cross-check nie został uruchomiony.

## Sources

- `blt show B6` — aktualny kontrakt i nota przenosząca wykonanie Windows do B9.
- `blt show B9` — zakres uruchomienia CI, release i ręcznej weryfikacji na Windowsie.
- `.blt/docs/14cc8f/review/round-01/handoff.md`.
- `.blt/docs/14cc8f/review/round-01/audit-claude.md`.
- `.blt/docs/14cc8f/review/round-01/audit-lead.md`.
