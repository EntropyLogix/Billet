# Handoff: B22, round 03

## Summary

Zrealizowano `D1` z decyzji rundy 02: `extract_release_tag_check_script` w `tests/cli.rs` parsuje sekcję `jobs:` linia po linii przez `.lines()` zamiast `split_once("\njobs:\n")`, dzięki czemu obsługuje zarówno końce linii LF (`\n`), jak i CRLF (`\r\n`), oraz dodano w `release_metadata_matches_package_version_and_tag_check` bezpośrednie sprawdzenie wariantu `release_yml` z końcami linii `\r\n`.

## Changes

- `tests/cli.rs:13608-13630` — zastąpiono `split_once("\njobs:\n")` parsowaniem przez `.lines()` niezależnym od LF/CRLF.
- `tests/cli.rs:13803-13805` — dodano sprawdzenie `check_release_metadata` dla `crlf_release_yml` z końcami linii `\r\n` (`assert!(crlf_release_yml.contains("\r\njobs:\r\n"))`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `D1`: obsługa CRLF (`\r\n`) i LF (`\n`) w `extract_release_tag_check_script` | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13801-13805`, wynik `ok`) |
| `D1`: przypadek negatywny — przestarzały tag w `README.md` (`v1.1.0`) | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13814-13818`, wynik `ok`) |
| `D1`: przypadek negatywny — usunięty lub osłabiony krok sprawdzający tag w `.github/workflows/release.yml` | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13828-13834`, wynik `ok`) |
| `D1`: przypadek negatywny — rozbieżna wersja w `Cargo.lock` | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13841-13842`, wynik `ok`) |

## Checks run

- `cd /config/workspace/Billet-b22 && cargo fmt --check` -> exit 0
- `cd /config/workspace/Billet-b22 && cargo clippy --locked --all-targets -- -D warnings` -> exit 0
- `cd /config/workspace/Billet-b22 && cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` -> exit 0
- `cd /config/workspace/Billet-b22 && GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null cargo test --locked` -> exit 0 (`11 passed; 0 failed` unit w `src/lib.rs`, `153 passed; 0 failed` w `tests/cli.rs`, w tym `release_metadata_matches_package_version_and_tag_check`, `0` doc-tests)

## Disputed

Brak.

## Unrelated problems recorded

Brak.

Worktree: /config/workspace/Billet-b22
Branch: b22-release-metadata-check
Fingerprint: HEAD bf47a871fce205d57fd994bd062c2723fc6b2c74 diff fe40da561453 untracked e69de29bb2d1
