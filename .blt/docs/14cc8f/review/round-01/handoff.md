# Handoff: B6, round 01

Developer: codex

## Summary

Obsługa natywnego Windows została dodana w kodzie, testach, CI, artefaktach wydań, instalatorze PowerShell i dokumentacji.

## Changes

- `store::atomic_write` kompiluje się z obsługą uprawnień wyłącznie pod `cfg(unix)`; Windows dziedziczy ACL. Generator soli używa `BCryptGenRandom` na Windows.
- `blt init` tworzy `.blt/.gitattributes` z `* text eol=lf`; `blt check` wykrywa brak lub zmianę pliku oraz CRLF w rejestrze. Odczyt pliku issue rozpoznaje CRLF przed dekoderem.
- Diagnostyka ścieżek używa `/` w komunikatach i JSON.
- Dodano macOS/Linux/Windows CI, Windowsowe targety w release workflow i archiwa ZIP z `blt.exe`, `LICENSE`, `licenses/` oraz wspólnym `SHA256SUMS`.
- Dodano `install.ps1` z wyborem architektury, weryfikacją SHA256, instalacją do `%LOCALAPPDATA%\Programs\blt` (lub `-Dir`) i aktualizacją użytkownika `PATH`.
- README i SPEC opisują instalację Windows, wymaganie POSIX shell dla crew oraz reguły CRLF i separatorów ścieżek. Testy Unix-only są oznaczone `cfg(unix)`; dodano test Windows dla CRLF i `.gitattributes`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Build targets | `cargo check --locked --target x86_64-pc-windows-msvc` — passed; `cargo check --locked --target aarch64-pc-windows-msvc` — passed. |
| Unix behavior and CLI suite | `cargo test --locked` — 11 unit tests and 38 CLI tests passed. |
| Windows test compilation and lint | `cargo check --locked --tests --target x86_64-pc-windows-msvc` — passed; `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` — passed. |
| Unix lint | `cargo clippy --locked --all-targets -- -D warnings` — passed. |
| CRLF and `.gitattributes` behavior | Manual CLI probe: `blt --json check` returned `CRLF line endings` with hint `git add --renormalize .blt`; removing `.blt/.gitattributes` returned the `blt init` hint. |
| PowerShell installer syntax | `pwsh ... Parser::ParseFile("install.ps1", ...)` — `PowerShell syntax ok`. |

## Checks run

- `cargo fmt --check`
- `cargo test --locked`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo check --locked --tests --target x86_64-pc-windows-msvc`
- `cargo check --locked --target aarch64-pc-windows-msvc`
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
- PowerShell parser check for `install.ps1`
- `git diff --check`

## Disputed

Brak.

## Unrelated problems recorded

Brak.

Fingerprint: HEAD c4f82f2c7f5588dd8ea55aa0795e7eb12e5b6d09 diff 8da2ffe30a4b untracked e13a001fe23e
