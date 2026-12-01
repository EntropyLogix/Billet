# Handoff: B22, round 01

## Summary

Zaktualizowano artefakty wersji Billet do 1.2.0 zgodnie ze wzorcem wydania 1.1.0. Czynności wymagające uprawnień osoby prowadzącej wydanie pozostają niewykonane.

## Changes

- Wersja pakietu została podniesiona do 1.2.0 w `Cargo.toml` i `Cargo.lock`.
- Instrukcja instalacji ze źródeł wskazuje tag `v1.2.0` w `README.md`.
- Nie dodano osobnego pliku changelogu: repozytorium go nie zawiera, a workflow wydania generuje notatki GitHub przez `gh release create --generate-notes`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Bump package version | `cargo package --locked --allow-dirty` completed with `Packaging billet v1.2.0` and `Verifying billet v1.2.0`. |
| Keep lockfile in sync | `cargo test --locked` completed successfully; all 11 unit tests and 152 CLI tests passed. |
| Update source install reference | `rg -n 'cargo install --locked --git.*tag' README.md` shows the `v1.2.0` reference at README.md:103. |
| Validate release packaging | `cargo package --locked --allow-dirty` completed successfully and built the packaged crate. |
| Create tag | Niezweryfikowane; rola developer nie tworzy tagów bez osobnego polecenia osoby. |
| Seal closed issues | Niezweryfikowane; `blt release` jest czynnością osoby prowadzącej wydanie zgodnie z regułami roli. |

## Checks run

- `cargo fmt --check` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` — passed.
- `cargo test --locked` — passed: 11 unit tests, 152 CLI tests, 0 failures.
- `cargo package --locked --allow-dirty` — passed; package `billet v1.2.0` verified.

## Disputed

Kontrakt B22 wymaga utworzenia taga i wykonania `blt release 1.2.0`, ale instrukcje roli zabraniają developerowi tagowania oraz wydawania bez osobnego polecenia osoby. Te kroki wymagają wykonania przez osobę prowadzącą wydanie po akceptacji kodu.

## Unrelated problems recorded

Brak.

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD 98907804f3217372f494b5fce10bf9ae0243d5bf diff 39b647da69ce untracked e69de29bb2d1
