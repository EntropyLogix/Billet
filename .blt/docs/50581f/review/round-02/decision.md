# Decision: B22, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Obsługa końców linii CRLF w extract_release_tag_check_script

- Change: Zmień parsowanie sekcji `jobs:` w `extract_release_tag_check_script`, aby działało zarówno dla końców linii LF (`\n`), jak i CRLF (`\r\n`), oraz dodaj w `release_metadata_matches_package_version_and_tag_check` sprawdzenie dla `release_yml` z końcami linii `\r\n`.
- Where: `tests/cli.rs:13608-13614` oraz `tests/cli.rs:13789-13834`.
- Done when: `check_release_metadata` zwraca `Ok(())` dla `release_yml` z `\r\n`, wszystkie dotychczasowe przypadki negatywne (mutanty `README.md`, usunięcia/osłabienia kroku w `.github/workflows/release.yml`, `Cargo.lock`) nadal zwracają `Err`, a bramki (`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, `GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null cargo test --locked`) przechodzą z kodem `0`.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

- Decyzja z rundy 01 pozostaje w mocy: wykonanie `git tag v1.2.0` oraz `blt release 1.2.0` (`lead-1`) nastąpi po akceptacji zmian przed zamknięciem `B22`.

## Sources

- `.blt/docs/50581f/review/round-02/audit-lead.md` (`changes needed`, `lead-1`). W momencie podjęcia decyzji nie było innych raportów audytorskich (`blt-crew` nie widzi audytorów, którzy jeszcze nie rozpoczęli pracy).
