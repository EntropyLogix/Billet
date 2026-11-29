# Handoff: B6, round 03

Developer: codex

## Summary

Wdrożono obie poprawki z decyzji round-02.

## Changes

- D1: każde wystąpienie `\r\n` w `memory.md` tworzy problem `CRLF line endings` z podpowiedzią `git add --renormalize .blt`; parser pamięci nie jest uruchamiany po wykryciu CRLF, a `blt remember` zwraca ten sam błąd.
- D2: walker dokumentów korzysta z platformowej funkcji `store::path_text`; Unix zachowuje backslash w nazwach, Windows emituje `/`.
- Dodano test Unix dla nazw dokumentów zawierających backslash i rozszerzono test CRLF o przypadek pojedynczej pary mieszanej.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `cargo test --locked` — 11 testów jednostkowych i 41 testów CLI zaliczonych; `crlf_and_gitattributes_are_reported_and_repaired` obejmuje wiele i pojedyncze CRLF oraz odmowę `remember`. |
| D2 | `unix_document_paths_preserve_backslashes` i `unix_output_preserves_backslashes_in_filenames` zaliczone; Windowsowe testy są za `cfg(windows)`. |
| Targety Windows | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` — passed; `cargo check --locked --tests --target aarch64-pc-windows-msvc` — passed. |
| Pozostała walidacja | `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --check`, parser PowerShell i `git diff --check` — passed. |

## Checks run

- `cargo fmt --check`
- `cargo test --locked`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
- `cargo check --locked --tests --target aarch64-pc-windows-msvc`
- PowerShell parser check for `install.ps1`
- `git diff --check`

## Disputed

Brak.

## Unrelated problems recorded

Brak.

Fingerprint: HEAD c4f82f2c7f5588dd8ea55aa0795e7eb12e5b6d09 diff 27353ae13ead untracked 3cbf1ae96495
