# Handoff: B22, round 02

## Summary

Dodano automatyczny test `release_metadata_matches_package_version_and_tag_check` w `tests/cli.rs` (realizacja punktu `D1` z decyzji rundy 01). Test sprawdza spójność wersji między `Cargo.toml`, `Cargo.lock` i kompilowaną wersją pakietu (`CARGO_PKG_VERSION`), weryfikuje tag `--tag v<version>` w `README.md` przy `cargo install --locked --git ...`, kontroluje obecność i strukturę kroku sprawdzającego tag w `.github/workflows/release.yml` (w tym uruchomienie skryptu bash z pasującym i błędnym `GITHUB_REF_NAME` na Unix) oraz potwierdza odrzucanie mutantów (przestarzałego taga w `README.md`, usuniętego lub osłabionego kroku sprawdzającego tag w `.github/workflows/release.yml` oraz rozbieżnej wersji w `Cargo.lock`). Wykonanie `git tag v1.2.0` i `blt release 1.2.0` (`lead-1`) pozostaje odłożone do momentu akceptacji zmian zgodnie z `decision.md`.

## Changes

- `tests/cli.rs:13570-13834` — dodano funkcje pomocnicze `extract_package_version`, `extract_lock_version`, `extract_release_tag_check_script`, `check_release_metadata` oraz międzyplatformowy test `release_metadata_matches_package_version_and_tag_check`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `D1`: weryfikacja metadanych wydania (`Cargo.toml`, `Cargo.lock`, `README.md`, `.github/workflows/release.yml`) | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13796`, wynik `ok`) |
| `D1`: wykrywanie rozbieżności taga w `README.md` (mutant `v1.2.0` -> `v1.1.0`) | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13805-13809`, wynik `ok`) |
| `D1`: wykrywanie usunięcia lub osłabienia kroku sprawdzającego tag w `.github/workflows/release.yml` | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13819-13825`, wynik `ok`) |
| `D1`: wykrywanie rozbieżności wersji w `Cargo.lock` | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13832-13833`, wynik `ok`) |
| `lead-1`: `git tag v1.2.0` i `blt release 1.2.0` | nie wykonane w tej rundzie (zgodnie z `decision.md`: wykonanie po akceptacji zmian przed zamknięciem `B22`) |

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
Fingerprint: HEAD bf47a871fce205d57fd994bd062c2723fc6b2c74 diff f50b32be5f93 untracked e69de29bb2d1
