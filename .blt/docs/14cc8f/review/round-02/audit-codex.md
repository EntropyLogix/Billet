# Audit: B6, round 02 (codex)

## Verdict

changes needed

## Code state

Fingerprint zgodny z handoffem: `HEAD c4f82f2c7f5588dd8ea55aa0795e7eb12e5b6d09 diff 1178e549dd05 untracked 3cbf1ae96495`. Nie zmieniałem drzewa roboczego ani stanu Billet.

## Findings

### codex-1 (P2) `blt check` pomija CRLF w linii cytatu `memory.md`

- Where: `src/check.rs:789-801`
- Problem: `structural_crlf` odrzuca linie zaczynające się od `>`, a następnie `has_crlf` tylko blokuje parsowanie. Plik z poprawnym nagłówkiem LF i CRLF wyłącznie w linii cytatu przechodzi `check` jako czysty, mimo że kontrakt wymaga zgłoszenia każdego CRLF.
- Reproduce: po `blt init --no-hooks` zapisać do `.blt/memory.md` bajty `# Project Memory\n\n## fact\n> value\r\n`; `blt check --json` zwraca kod 0 i `[]`. `blt remember topic value` wykrywa ten sam CRLF, więc zachowanie komend jest niespójne.
- Expected: `check` zgłasza `.blt/memory.md: CRLF line endings` z podpowiedzią `git add --renormalize .blt` dla każdej pozycji CRLF, niezależnie od treści linii.

### codex-2 (P2) Lista `Documents:` nadal zamienia literalny backslash na separator na Unixie

- Where: `src/commands.rs:1722-1763`
- Problem: D8 ograniczył `store::path_text` do Windows, ale lokalny walker dokumentów zachował pięć bezwarunkowych `replace('\\', "/")`. Na Unixie backslash jest legalnym znakiem nazwy, więc wynik wskazuje inną, nieistniejącą ścieżkę.
- Reproduce: utworzyć issue, następnie `.blt/docs/<key>/a\\b.md`, i uruchomić `blt show B1`; wynik pokazuje `Documents: .../a/b.md` zamiast `.../a\\b.md`.
- Expected: na Unixie zachować literalny backslash w `Documents:` i ostrzeżeniach, a na Windowsie normalizować separatory do `/`.

Poprzednia decyzja została sprawdzona: D1, D3, D5, D6, D7 i D9 są zrealizowane; D2 i D4 pozostają niepełne przez `codex-1`, a D8 przez `codex-2`.

Nie ma innych raportów audytorów w round 02; `crew status B6` pokazuje tylko ten raport.

## Verified claims

- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` i `cargo test --locked` przechodzą; suite ma 11 testów jednostkowych i 40 CLI.
- `cargo check --locked --tests --target x86_64-pc-windows-msvc` oraz `aarch64-pc-windows-msvc` przechodzą.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` przechodzi.
- Probe PowerShell 7 z lokalnym HTTP fake release przechodzi bez `-Version` i z `-Version`; checksum mismatch kończy się kodem 1 i nie tworzy katalogu instalacji.
- `blt init` dopisuje `* text eol=lf` do zmienionego `.gitattributes`, zachowując istniejące reguły; `check` po naprawie jest czysty.
- Test `crlf_and_gitattributes_are_reported_and_repaired` obejmuje issue, config, memory, brakujący i zmieniony `.gitattributes`, podpowiedzi oraz naprawę. Mutacje wyłączające te cztery zgłoszenia zostały zabite przez `cargo test --locked` (`M1_issue_crlf`, `M2_config_crlf`, `M3_memory_crlf`, `M4_gitattributes_check`).
- Testy Windows separatorów i blokady podmiany są pod `#[cfg(windows)]`; testy POSIX i helpery są pod `#[cfg(unix)]`.
- Krok sprawdzania taga w `release.yml` ma `shell: bash`; README mówi o sześciu archiwach.
- Mutacje D5 (`M5_release_shell`), D6 (`M6_posix_gate`) i D8 w walkerze dokumentów (`M7_docs_path`) przeżyły Linuxowe `cargo test`, więc te warunki nie są chronione tym zestawem testów.

## Not verified

- Rzeczywiste uruchomienie CI na `windows-latest` i `macos-latest`, release z taga oraz ręczne testy Windows należą do B9.
- PowerShell 5.1, `BCryptGenRandom`, `File::lock`/`LockFileEx` i błąd `rename` przy otwartym celu nie zostały uruchomione w tym środowisku.
