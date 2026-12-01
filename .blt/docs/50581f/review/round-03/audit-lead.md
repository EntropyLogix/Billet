# Audit: B22, round 03 (lead)

## Verdict

changes needed

## Code state

`Code:  matches the handoff (HEAD bf47a871fce205d57fd994bd062c2723fc6b2c74 diff fe40da561453 untracked e69de29bb2d1)` w `/config/workspace/Billet-b22` (`b22-release-metadata-check`).

## Findings

### lead-1 (P1) Krok sprawdzający tag w .github/workflows/release.yml nie radzi sobie z Cargo.toml w CRLF (Windows)

- Where: `.github/workflows/release.yml:21` oraz `tests/cli.rs:13803-13805`
- Problem: `sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml` nie dopasowuje linii zakończonych `\r\n` (CRLF). Repozytorium nie ma głównego `.gitattributes`, więc `actions/checkout` na `windows-latest` (`core.autocrlf=true`) pobiera `Cargo.toml` z CRLF, przez co `version` jest puste i zadanie `test (windows-latest)` w workflowie wydania `v1.2.0` zakończy się błędem. Obecny test CRLF konwertuje tylko `release_yml`, nie sprawdza `Cargo.toml` z CRLF.
- Reproduce: W tymczasowej kopii `/config/workspace/Billet-b22` (`/config/workspace/Billet/tmp/b22-audit-r3`) zamieniono końce linii w `Cargo.toml` z `\n` na `\r\n` i uruchomiono `cargo test --locked --test cli release_metadata_matches_package_version_and_tag_check`; test padł błędem `called Result::unwrap() on an Err value: "tag check script rejected v1.2.0: tag v1.2.0 does not match Cargo.toml version \n"`.
- Expected: Krok w `.github/workflows/release.yml:21` usuwa `\r` przed dopasowaniem wersji (np. przez `tr -d '\r' < Cargo.toml | sed -n ...`), a test `release_metadata_matches_package_version_and_tag_check` sprawdza wykonanie skryptu także dla tymczasowego `Cargo.toml` z końcami linii `\r\n`.

## Verified claims

- **Zmiana w worktree:** `git status --short` i `git diff --stat main` w `/config/workspace/Billet-b22` potwierdziły zmianę wyłącznie w `tests/cli.rs` (+276 linii).
- **Bramki w `/config/workspace/Billet-b22`:**
  - `cargo fmt --check` -> exit 0
  - `cargo clippy --locked --all-targets -- -D warnings` -> exit 0
  - `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` -> exit 0
  - `GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null cargo test --locked --test cli release_metadata_matches_package_version_and_tag_check` -> exit 0 (`1 passed; 0 failed`)
- **Sonda CRLF dla `release.yml` w tymczasowej kopii (`/config/workspace/Billet/tmp/b22-audit-r3`, usuniętej po próbach):**
  - Konwersja wyłącznie `.github/workflows/release.yml` z `\n` na `\r\n`: test `release_metadata_matches_package_version_and_tag_check` przeszedł (`1 passed; 0 failed`), co potwierdza naprawienie `extract_release_tag_check_script`.
- **Mutanty w tymczasowej kopii (`/config/workspace/Billet/tmp/b22-audit-r3`):**
  - Mutant 1 (`D1` runda 01 — zmiana `--tag v1.2.0` na `--tag v1.1.0` w `README.md`): test padł (`FAILED`) z błędem `"README install tag v1.1.0 does not match v1.2.0"` — **zabity**.
  - Mutant 2 (`D1` runda 01 — usunięcie kroku `Check that the tag matches the package version` z `.github/workflows/release.yml`): test padł (`FAILED`) z błędem `"release.yml test job lacks tag-matching check step"` — **zabity**.
  - Mutant 3 (`D1` runda 02 — przywrócenie `split_once("\njobs:\n")` w `tests/cli.rs`): test padł (`FAILED`) z błędem `"release.yml lacks jobs section"` — **zabity**.

## Not verified

- `lead-1` z rundy 01 (`git tag v1.2.0` i `blt release 1.2.0`) — odłożone do momentu akceptacji zmian zgodnie z decyzją z rundy 01.
- Rzeczywiste uruchomienie workflowu na runnerze `windows-latest` w GitHub Actions.
