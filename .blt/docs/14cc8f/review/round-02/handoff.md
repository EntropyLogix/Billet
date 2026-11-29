# Handoff: B6, round 02

Developer: codex

## Summary

Zrealizowano wszystkie decyzje D1–D9 z rundy 01.

## Changes

- D1: `install.ps1` używa `HttpWebRequest` bez automatycznego przekierowania, więc `/latest` działa w PowerShell 5.1 i 7; checksum mismatch nie tworzy katalogu instalacji.
- D2: `memory.md` z CRLF jest zgłaszany jako `CRLF line endings`, a `blt remember` odmawia przed parsowaniem.
- D3: `blt init` dopisuje dokładną regułę `* text eol=lf` do istniejącego `.gitattributes`, zachowując pozostałe reguły.
- D4: dodano testy CRLF dla issue, konfiguracji i pamięci oraz test brakującego/zmienionego `.gitattributes` i jego naprawy.
- D5: krok sprawdzania taga w release workflow ma jawne `shell: bash`.
- D6: helpery crew, `crew_review_loop` i test skryptów release są ograniczone do `cfg(unix)`.
- D7: dodano testy Windows dla separatorów `/` i nieudanej podmiany pliku trzymanego otwartego.
- D8: separatory są normalizowane tylko na Windowsie; Unix zachowuje backslash w nazwie pliku.
- D9: README mówi o sześciu archiwach (cztery Unix, dwa Windows).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 latest, `-Version`, checksum | Linux probe with local HTTP server and PowerShell: latest and explicit version both returned exit 0 and installed `blt.exe`; checksum mismatch returned exit 1 and `dir=False`. |
| D2/D3/D4 | `cargo test --locked` — 11 unit tests and 40 CLI tests passed, including `crlf_and_gitattributes_are_reported_and_repaired`. |
| D5/D6 | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` — passed; Windows test compilation passed for x86_64 and aarch64 targets. |
| D7 | `cargo check --locked --tests --target x86_64-pc-windows-msvc` and `...aarch64-pc-windows-msvc` — passed; Windows-only tests are gated with `cfg(windows)`. |
| D8 | `unix_output_preserves_backslashes_in_filenames` passed on Linux; Windows output test is gated with `cfg(windows)`. |
| D9 | README release paragraph states “six archives (four Unix and two Windows)”. |

## Checks run

- `cargo fmt --check`
- `cargo test --locked`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
- `cargo check --locked --tests --target x86_64-pc-windows-msvc`
- `cargo check --locked --tests --target aarch64-pc-windows-msvc`
- PowerShell parser check for `install.ps1`
- Local fake HTTP release probe in PowerShell for latest, `-Version`, and checksum mismatch
- `git diff --check`

## Disputed

Brak.

## Unrelated problems recorded

Brak.

Fingerprint: HEAD c4f82f2c7f5588dd8ea55aa0795e7eb12e5b6d09 diff 1178e549dd05 untracked 3cbf1ae96495
