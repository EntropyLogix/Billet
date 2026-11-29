# Audit: B6, round 01 (lead)

## Verdict

changes needed

## Code state

Fingerprint zgodny z handoffem: `HEAD c4f82f2c7f5588dd8ea55aa0795e7eb12e5b6d09 diff 8da2ffe30a4b untracked e13a001fe23e`. Nie zmieniałem drzewa roboczego ani stanu Billet.

## Findings

### lead-1 (P1) Instalator bez `-Version` nie obsługuje przekierowania w PowerShell 7

- Where: `install.ps1:22-31`
- Problem: `Invoke-WebRequest -MaximumRedirection 0` w PowerShell 7 zgłasza `HttpResponseException` dla 302, a skrypt łapie tylko `[System.Net.WebException]`. Podstawowa komenda z README kończy się błędem.
- Reproduce: lokalny serwer HTTP `/latest` zwracający 302 do `/tag/v9.9.9`, następnie `BLT_RELEASES_URL=http://127.0.0.1:<port> pwsh -File install.ps1 -Dir <dir>`; wynik: `Response status code does not indicate success: 302 (Found).`, katalog instalacji nie powstaje.
- Expected: najnowsza wersja jest odczytana z przekierowania w PowerShell 7 i Windows PowerShell 5.1; wariant bez `-Version` przechodzi przez lokalny probe.

### lead-2 (P2) Każdy CRLF w `memory.md` nie jest rozpoznawany

- Where: `src/check.rs:782`
- Problem: kod zgłasza CRLF dopiero przy `crlf_count > 1`. Domyślne `memory.md` z jedną linią CRLF daje `memory.md missing header`, a `blt remember` odrzuca plik.
- Reproduce: po `blt init --no-hooks` zapisać `# Project Memory\r\n` do `.blt/memory.md`; `blt check` zwraca `memory.md missing header` z podpowiedzią ręcznej naprawy, a `blt remember a.b x` kończy się tym samym błędem.
- Expected: dowolny CRLF daje `CRLF line endings` z podpowiedzią `git add --renormalize .blt`, a tolerant read pomija plik.

### lead-3 (P2) `blt init` nie naprawia zmienionego `.gitattributes`

- Where: `src/store.rs:212-215`
- Problem: `init` zapisuje `.gitattributes` tylko, gdy pliku nie ma. `check` wskazuje `run \`blt init\` to repair .blt/.gitattributes`, lecz po `blt init` plik z treścią `* text` pozostaje bez wymaganej linii.
- Reproduce: `blt init --no-hooks`; zapisać `* text\n` do `.blt/.gitattributes`; uruchomić `blt check`, potem `blt init --no-hooks` i ponownie `blt check`; ten sam problem pozostaje.
- Expected: `init` dopisuje lub odtwarza `* text eol=lf` bez utraty pozostałych reguł, po czym `check` nie zgłasza tego problemu.

### lead-4 (P2) Testy nie chronią platformowo niezależnych reguł CRLF i naprawy `.gitattributes`

- Where: `tests/cli.rs:473-502`
- Problem: jedyny nowy test jest pod `#[cfg(windows)]` i sprawdza tylko issue CRLF oraz brak `.gitattributes`. Nie testuje Linuxowych wymagań kontraktu: CRLF w issue, `config.json` i `memory.md`, oba warianty `.gitattributes`, podpowiedzi i naprawy `init`.
- Reproduce: `cargo test --locked` przechodzi; w kopiach repozytorium przeżyły mutacje `M1` (wyłączenie issue CRLF), `M2` (wyłączenie config CRLF), `M3` (próg memory `>2`), `M4` (wyłączenie zmienionego `.gitattributes`) i `M7` (błędny checksum instalatora), każdy po `cargo test --locked`.
- Expected: testy uruchamiane na Linuxie zabijają mutanta dla każdego wymienionego zachowania i sprawdzają dokładne komunikaty oraz podpowiedzi.

### lead-5 (P1) Sprawdzanie taga w `release.yml` używa Bash na runnerze Windows

- Where: `.github/workflows/release.yml:18-24`
- Problem: krok nie ma `shell: bash`, więc na `windows-latest` używa `pwsh`, który odrzuca `version=$(...)` i `[ ... ]`.
- Reproduce: uruchomienie treści kroku przez `pwsh` kończy się `ParserError: Missing type name after '['`.
- Expected: krok ma jawnie wybraną powłokę zgodną ze składnią albo jest zapisany w PowerShell i przechodzi na obu runnerach.

### lead-6 (P2) Testy POSIX uruchomią się na Windowsie

- Where: `tests/cli.rs:5263-5269`, `5302-5303`, `5522-5523`
- Problem: helper `crew` buduje `PATH` separatorem `:`, uruchamia skrypt `crew/bin/crew`, a `crew_review_loop` i `release_scripts_trust_only_published_checksums` używają `sh`, `uname` i `tar`; te testy nie mają `#[cfg(unix)]`.
- Reproduce: odczyt kodu pokazuje brak bramki przy obu funkcjach; `cargo test` na Unixie przechodzi, więc brak bramki nie jest wykrywany przez bieżący zestaw.
- Expected: helper i testy zależne od POSIX są oznaczone `cfg(unix)`, a testy Windows nie próbują uruchamiać tych skryptów.

### lead-7 (P3) Konwersja separatora psuje legalne uniksowe nazwy z `\\`

- Where: `src/store.rs:59`, `src/domain.rs:5`, `src/integration.rs:27-51`
- Problem: `replace('\\', "/")` jest wykonywane na każdej platformie. Na Unixie `\\` jest zwykłym znakiem nazwy, więc raport pokazuje ścieżkę, która nie istnieje.
- Reproduce: utworzyć `.blt/open/a\\b.md` z błędną treścią i uruchomić `blt check`; tekst i JSON pokazują `.blt/open/a/b.md`.
- Expected: na Unixie zachować literalny `\\`, a na Windowsie normalizować separator do `/`.

### lead-8 (P3) README podaje złą liczbę archiwów

- Where: `README.md:54`
- Problem: README opisuje sześć targetów (w tym dwa Windows), ale nadal mówi, że workflow buduje „the four archives”.
- Reproduce: odczyt README i macierzy `build` w `.github/workflows/release.yml`.
- Expected: dokumentacja mówi o sześciu archiwach.

Punkty z raportu `audit-claude.md` otrzymują następujące, jawne werdykty:

- `claude-1`: **for the person** — po zmianie kontraktu wykonanie CI, release i ręczna weryfikacja Windows należą do B9; B9 zależy od B6.
- `claude-2`: **confirmed**, pokryty przez `lead-1`.
- `claude-3`: **confirmed**, pokryty przez `lead-5`.
- `claude-4`: **confirmed**, pokryty przez `lead-2`.
- `claude-5`: **confirmed**, pokryty przez `lead-3`.
- `claude-6`: **confirmed**, pokryty przez `lead-4`.
- `claude-7`: **confirmed** dla brakujących testów slash/rename i testu instalatora na Windowsie; slash/rename pozostają wymaganiem B6, a uruchomienie i probe Windowsa należą do B9.
- `claude-8`: **confirmed**, pokryty przez `lead-6`.
- `claude-9`: **false alarm** — ponowne użycie istniejących `ProblemKind` nie narusza kontraktu; wymagane są komunikaty, podpowiedzi i tolerant reads, nie nowe warianty enum.
- `claude-10`: **confirmed**, pokryty przez `lead-7`.
- `claude-11`: **false alarm** — wspólna funkcja byłaby refaktoryzacją, lecz kontrakt wymaga zachowania wyjścia, nie konkretnej struktury implementacji.
- `claude-12`: **false alarm** — martwa gałąź nie zmienia zachowania kontraktowego.
- `claude-13`: **confirmed** dla błędnej liczby archiwów w README, pokryte przez `lead-8`; pozostałe sugerowane rozszerzenia SPEC nie są wymagane przez aktualny kontrakt.
- `claude-14`: **false alarm** — kontrakt nie wymaga pinowania akcji ani jednego sposobu instalacji toolchainu.

## Verified claims

- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` i `cargo test --locked` przechodzą: 11 testów jednostkowych, 38 CLI.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc` i `aarch64-pc-windows-msvc` przechodzą.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` przechodzi.
- Issue z CRLF daje `CRLF line endings` i właściwą podpowiedź; config z CRLF również daje ten komunikat. `memory.md` z dwoma CRLF daje komunikat CRLF oraz dodatkowo mylący `memory.md missing header`.
- `blt init` tworzy brakujący `.blt/.gitattributes` z `* text eol=lf`, ale nie naprawia istniejącej zmienionej treści.
- `install.ps1 -Version 9.9.9` przechodzi lokalny checksum probe, a zmieniony checksum nie instaluje pliku; wariant bez `-Version` nie przechodzi probe przekierowania w PowerShell 7.
- Ścieżki tekstowe i JSON przechodzą przez normalizację separatora; testy POSIX wskazane wyżej nie mają bramek platformowych.

## Not verified

- Rzeczywiste uruchomienie CI na `windows-latest` i `macos-latest`, wydanie z taga oraz ręczne testy Windows pozostają w B9.
- Działanie `BCryptGenRandom`, `File::lock`/`LockFileEx` i błąd `rename` przy otwartym celu nie zostały uruchomione na Windowsie.
- PowerShell 5.1 nie jest dostępny w tym środowisku; poprawkę instalatora trzeba potwierdzić w B9.
- Mutanty dotyczące workflow i dokumentacji przeżywają `cargo test`, bo obecny zestaw nie wykonuje tych artefaktów; ich wymagane zachowanie wynika z bezpośredniej inspekcji konfiguracji i probe powłoki.
