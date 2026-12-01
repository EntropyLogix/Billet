# Decision: B22, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Obsługa CRLF w Cargo.toml w kroku sprawdzającym tag w release.yml i w teście

- Change: W `.github/workflows/release.yml:21` usuń znak `\r` przy czytaniu `Cargo.toml` (np. `tr -d '\r' < Cargo.toml | sed -n 's/^version = "\(.*\)"$/\1/p' | head -n 1`), aby krok działał także przy CRLF na `windows-latest`, oraz w `release_metadata_matches_package_version_and_tag_check` dodaj sprawdzenie uruchomienia skryptu dla tymczasowego katalogu z `Cargo.toml` zapisanym z końcami linii `\r\n`.
- Where: `.github/workflows/release.yml:21` oraz `tests/cli.rs:13789-13843`.
- Done when: `release_metadata_matches_package_version_and_tag_check` przechodzi zarówno dla LF, jak i dla CRLF (`release.yml` oraz tymczasowego `Cargo.toml`), wszystkie mutanty (w tym usunięcie `tr -d '\r'` dla CRLF `Cargo.toml`) są zabijane, a bramki (`cargo fmt --check`, natywny i Windows `clippy`, `cargo test --locked`) przechodzą z kodem `0`.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

- Decyzja z rundy 01 pozostaje w mocy: wykonanie `git tag v1.2.0` oraz `blt release 1.2.0` (`lead-1`) nastąpi po akceptacji zmian przed zamknięciem `B22`.

## Sources

- `.blt/docs/50581f/review/round-03/audit-lead.md` (`changes needed`, `lead-1`). Brak innych raportów audytorskich (`blt-crew` nie widzi audytorów, którzy jeszcze nie rozpoczęli pracy).
