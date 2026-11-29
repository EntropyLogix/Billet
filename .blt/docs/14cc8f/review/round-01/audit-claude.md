# Audit: B6, round 01 (claude)

## Verdict

changes needed

## Code state

Crew: `matches the handoff (HEAD c4f82f2c7f5588dd8ea55aa0795e7eb12e5b6d09 diff 8da2ffe30a4b untracked e13a001fe23e)`. Cała praca B6 jest niezacommitowana w drzewie roboczym na gałęzi `b6-windows`, która nie istnieje na origin; GitHub API zwraca 0 przebiegów workflow dla `b6-windows`. Audytowałem kod z drzewa roboczego, budując go do katalogu poza repozytorium. Na Linuksie przechodzą `cargo test --locked` (11 + 38), `cargo fmt --check` i `cargo clippy --locked --all-targets -- -D warnings`. Na Windowsie niczego nie dało się uruchomić.

## Findings

### claude-1 (P1) Warunek odbioru „CI zielone na trzech systemach” nie mógł zostać sprawdzony

- Where: gałąź `b6-windows`; `.github/workflows/ci.yml`
- Problem: zmiany nie są zacommitowane ani wypchnięte, więc `ci.yml` nigdy się nie uruchomił. Kontrakt wymaga zielonego CI na Linuksie, macOS i Windowsie dla końcowego commita gałęzi, a kod Windows nie był nigdzie wykonany: handoff opiera się wyłącznie na `cargo check`/`clippy` dla celu Windows.
- Reproduce: `git ls-remote origin b6-windows` (pusto); `curl -s 'https://api.github.com/repos/EntropyLogix/Billet/actions/runs?branch=b6-windows'` → `total_count: 0`.
- Expected: commit na `b6-windows`, push i zielony przebieg `ci` na `ubuntu-latest`, `macos-latest` i `windows-latest`, z linkiem w handoffie.

### claude-2 (P1) `install.ps1` bez `-Version` nie działa w PowerShell 7

- Where: `install.ps1:23-24`
- Problem: odczyt najnowszego wydania używa `Invoke-WebRequest -MaximumRedirection 0` i łapie tylko `[System.Net.WebException]`. W PowerShell 7 przekierowanie 302 kończy się `HttpResponseException`, które nie jest łapane, więc instalacja w podstawowym wariancie z README (`irm … | iex`, bez `-Version`) kończy się błędem.
- Reproduce: lokalny serwer HTTP z fałszywym wydaniem i `/latest` → 302 na `/tag/v9.9.9`; `BLT_RELEASES_URL=http://127.0.0.1:18765 pwsh -File install.ps1 -Dir …` (PowerShell 7.6.4) → `Response status code does not indicate success: 302 (Found).`; to samo przez `Get-Content -Raw install.ps1 | Invoke-Expression`. Z `-Version 9.9.9` instalacja przechodzi.
- Expected: najnowsza wersja jest ustalana poprawnie w PowerShell 7 i w Windows PowerShell 5.1, a test na runnerze Windows obejmuje wariant bez `-Version`.

### claude-3 (P1) Job `test` w `release.yml` padnie na `windows-latest`

- Where: `.github/workflows/release.yml:18-24`
- Problem: macierz `test` obejmuje teraz `windows-latest`, a krok „Check that the tag matches the package version” jest napisany w składni bash bez `shell: bash`. Na runnerach Windows domyślną powłoką jest `pwsh`, więc krok kończy się błędem parsera, `build` się nie uruchomi i żadne wydanie nie powstanie.
- Reproduce: tekst kroku uruchomiony przez `pwsh -Command '…'` → `ParserError: Missing type name after '['.`
- Expected: krok działa na obu systemach (na przykład z jawną powłoką bash), a wypchnięcie taga daje wydanie.

### claude-4 (P2) `memory.md` z CRLF jest zgłaszany jako „missing header”, a `blt remember` przestaje działać

- Where: `src/check.rs:782` (`crlf_count(...) > 1`)
- Problem: problem CRLF powstaje tylko przy więcej niż jednym CRLF. Domyślny `memory.md` ma jedną linię, więc po checkoucie z `core.autocrlf=true` ma dokładnie jeden CRLF: `check` zgłasza wtedy `memory.md missing header` z podpowiedzią „fix memory.md manually”, a `blt remember` kończy się błędem. To główny scenariusz kontraktu (punkt 2).
- Reproduce: `blt init --no-hooks; printf '# Project Memory\r\n' > .blt/memory.md; blt check` → `.blt/memory.md: memory.md missing header` / `hint: fix memory.md manually`; `blt remember a.b x` → `blt: memory.md: memory.md missing header`.
- Expected: każdy CRLF w `memory.md` jest zgłaszany jako `CRLF line endings` z podpowiedzią `git add --renormalize .blt`, bez mylącego „missing header”.

### claude-5 (P2) `blt init` nie naprawia zmienionego `.blt/.gitattributes`, choć `check` każe go uruchomić

- Where: `src/check.rs:837`, `src/store.rs:212`
- Problem: `init` zapisuje `.gitattributes` tylko wtedy, gdy pliku brakuje. Dla pliku bez linii `* text eol=lf` `check` podaje ``run `blt init` to repair .blt/.gitattributes``, ale `init` niczego nie zmienia i problem zostaje.
- Reproduce: `blt init --no-hooks; echo "* text" > .blt/.gitattributes; blt check; blt init --no-hooks; blt check` → ten sam problem przed i po `init`; plik nadal zawiera `* text`.
- Expected: podpowiedź prowadzi do naprawy: `init` uzupełnia wymaganą linię (bez usuwania innych), albo podpowiedź mówi, jak naprawić plik ręcznie.

### claude-6 (P2) Zachowania CRLF i `.gitattributes` nie są chronione testami poza Windowsem

- Where: `tests/cli.rs:475` (jedyny test, `#[cfg(windows)]`)
- Problem: punkt 2 kontraktu jest niezależny od systemu, ale jedyny test jest wyłączony poza Windowsem i nie był jeszcze uruchomiony. Mutanty w kopii repozytorium (Linux, pełny zestaw testów):
  - M1 `read_issue_file` akceptuje CRLF: przeżył;
  - M3 `check` nie zgłasza braku `.gitattributes`: przeżył;
  - M4 `check` nie zgłasza zmienionego `.gitattributes`: przeżył;
  - M5 CRLF w `config.json` niezgłaszany: przeżył;
  - M6 CRLF w `memory.md` niezgłaszany: przeżył;
  - M7 podpowiedź dla CRLF w zgłoszeniu zamieniona na ogólną: przeżył.

  M4–M7 przeżyłyby także test Windows, bo nie sprawdza ani zmienionego pliku, ani `config.json`, ani `memory.md`, ani treści podpowiedzi dla zgłoszenia.
- Reproduce: każdy mutant w kopii drzewa i `cargo test --locked`.
- Expected: testy na wszystkich systemach, najlepiej w rodzinie uszkodzeń rejestru, zabijają każdy z tych mutantów.

### claude-7 (P2) Brak testów wymaganych przez punkty 4 i 7 kontraktu

- Where: `tests/cli.rs`
- Problem: brakuje testu `/` w wyjściu na Windowsie (tekst i JSON, na przykład `check` i ostrzeżenia), testu podmiany pliku, gdy inny proces trzyma cel otwarty, oraz testu `install.ps1` na lokalnym fałszywym wydaniu na runnerze Windows.
- Reproduce: przegląd `git diff -- tests/cli.rs`: jedyny nowy test to `windows_registry_reports_crlf_and_requires_gitattributes`.
- Expected: wszystkie trzy testy istnieją i przechodzą w CI na Windowsie.

### claude-8 (P2) Testy wymagające POSIX nie są wyłączone na Windowsie

- Where: `tests/cli.rs:5303` (`crew_review_loop`), `tests/cli.rs:5523` (`release_scripts_trust_only_published_checksums`), `tests/cli.rs:5263-5265` (helper `crew`)
- Problem: kontrakt (punkt 4) wymaga wyłączenia testów korzystających z funkcji Unix. Te dwa testy uruchamiają bezpośrednio skrypty `sh` (`crew/bin/crew`, `install.sh`, `formula.sh`) oraz `uname` i `tar`, a helper buduje `PATH` z separatorem `:`. Bez bramki `cfg(unix)` uruchomią się w CI na `windows-latest`.
- Reproduce: odczyt kodu: oba testy nie mają `#[cfg(unix)]`, w przeciwieństwie do `crew_install_and_uninstall`.
- Expected: testy zależne od POSIX są wyłączone na Windowsie, a `cargo test` przechodzi na `windows-latest`.

### claude-9 (P3) Nowe problemy rejestru używają cudzych rodzajów `ProblemKind`

- Where: `src/check.rs:811-840`, `src/check.rs:782-789`, `src/check.rs:717-724`
- Problem: problemy `.gitattributes` są zgłaszane jako `GitignoreFile`, `GitignoreMissing`, `GitignoreUnreadable` i `GitignoreLegacyRule`, CRLF w `memory.md` jako `MemoryMalformed`, a w `config.json` jako `ConfigInvalid`. Rodzina testów uszkodzeń przechodzi po `ProblemKind::ALL`, więc nowe przypadki nie mają własnych pozycji i nie są w niej pokryte (zob. claude-6).
- Reproduce: odczyt kodu.
- Expected: osobne rodzaje dla `.gitattributes` i CRLF, objęte rodziną uszkodzeń.

### claude-10 (P3) Na Uniksie `\` w nazwie pliku jest wyświetlany jako `/`

- Where: `src/store.rs:59` (`path_text`), `src/domain.rs:5`
- Problem: zamiana `\` na `/` działa na każdym systemie, choć na Uniksie `\` jest zwykłym znakiem nazwy pliku. `check` pokazuje wtedy ścieżkę, która nie istnieje.
- Reproduce: `printf 'x\n' > '.blt/open/a\b.md'; blt check` → `.blt/open/a/b.md: missing frontmatter fence`, JSON `"path":".blt/open/a/b.md"`.
- Expected: na Uniksie ścieżka bez zmian; zamiana separatora tylko na Windowsie.

### claude-11 (P3) Zamiana separatora jest zaimplementowana w kilku miejscach

- Where: `src/store.rs:59`, `src/domain.rs:5`, `src/integration.rs:27`, `src/integration.rs:38`, `src/integration.rs:51`
- Problem: dwie funkcje `path_text` i trzy ręczne kopie `to_string_lossy().replace('\\', "/")`. Poprawka claude-10 musiałaby trafić do każdego miejsca.
- Reproduce: `grep -n "replace('\\\\', \"/\")" src/*.rs`.
- Expected: jedna funkcja używana wszędzie.

### claude-12 (P3) Martwa gałąź w obsłudze błędów `install.ps1`

- Where: `install.ps1:66-71`
- Problem: `if ($created) { throw }` i następujące `throw` robią to samo; komentarz sugeruje logikę, której nie ma.
- Reproduce: odczyt kodu.
- Expected: jeden `throw` albo rzeczywiste rozróżnienie.

### claude-13 (P3) Dokumentacja nie nadąża za zmianą

- Where: `README.md:54`, `README.md` (akapit Windows), `SPEC.md`
- Problem: README nadal pisze „builds the four archives”, choć jest ich sześć, a jedna linia akapitu Windows ma ponad 80 znaków. SPEC opisuje zasady w „Platform and dependencies”, ale nie w sekcji Registry Check (nowe problemy `.gitattributes` i CRLF) ani w testach akceptacyjnych, i nie podaje katalogu stanu na Windowsie (`%LOCALAPPDATA%`, `state_dir` w `src/commands.rs`).
- Reproduce: odczyt plików.
- Expected: README i SPEC opisują aktualne zachowanie.

### claude-14 (P3) `ci.yml` używa niepiętrowanej akcji zewnętrznej

- Where: `.github/workflows/ci.yml:20`
- Problem: `dtolnay/rust-toolchain@stable` wskazuje gałąź zewnętrznego repozytorium, a `release.yml` korzysta z `rustup` dostępnego na runnerze. Dwa sposoby przygotowania Rusta w jednym projekcie i zależność od zmiennej gałęzi obcej akcji.
- Reproduce: odczyt plików.
- Expected: jeden sposób w obu workflow, bez niepiętrowanej akcji zewnętrznej.

## Verified claims

- `cargo test --locked` (11 + 38), `cargo fmt --check` i `cargo clippy --locked --all-targets -- -D warnings` przechodzą na Linuksie: uruchomione w kopii drzewa.
- CRLF w zgłoszeniu daje `CRLF line endings` z podpowiedzią `git add --renormalize .blt`, a `list` pomija plik z ostrzeżeniem: sonda na zbudowanej binarce.
- CRLF w `config.json` jest zgłaszany jako `CRLF line endings`, a komendy nadal działają: sonda.
- `blt init` zapisuje `.blt/.gitattributes` z `* text eol=lf`; mutanty M2 (pominięcie zapisu) i M8 (zła treść) zostały zabite przez istniejące testy.
- `install.ps1 -Version 9.9.9` instaluje z lokalnego wydania i weryfikuje sumę; podmieniona suma daje `checksum mismatch … nothing installed` i nie tworzy katalogu docelowego: PowerShell 7.6.4.
- Ścieżki w `check` i ostrzeżeniach przechodzą przez wspólną zamianę separatora, a w `src/` nie zostało żadne `.display()` w wyjściu: `grep`.
- Uprawnienia Unix w `atomic_write` i sól w `ident` są pod `cfg(unix)`, a zachowanie na Uniksie się nie zmieniło: test `permissions_preserved_on_rewrite` przechodzi.

## Not verified

- Kompilacja, testy i działanie binarki na Windowsie, w tym `BCryptGenRandom`, `File::lock` przez `LockFileEx` i błąd `rename` przy otwartym celu: potwierdzi to dopiero CI na `windows-latest` (claude-1).
- Build `aarch64-pc-windows-msvc` na `windows-latest`: zależy od narzędzi ARM64 na runnerze, potwierdzi przebieg `release`.
- `install.ps1` w Windows PowerShell 5.1 (domyślny `powershell` na Windowsie): zachowanie `-MaximumRedirection 0` jest tam inne niż w PowerShell 7; potwierdzi test na Windowsie.
- Że `crew_review_loop` i `release_scripts_trust_only_published_checksums` faktycznie padną na Windowsie (claude-8): potwierdzi pierwszy przebieg CI.
