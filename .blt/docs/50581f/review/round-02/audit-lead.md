# Audit: B22, round 02 (lead)

## Verdict

changes needed

## Code state

`Code:  matches the handoff (HEAD bf47a871fce205d57fd994bd062c2723fc6b2c74 diff f50b32be5f93 untracked e69de29bb2d1)` w `/config/workspace/Billet-b22` (`b22-release-metadata-check`).

## Findings

### lead-1 (P1) Test release_metadata_matches_package_version_and_tag_check nie działa na końcach linii CRLF (Windows CI)

- Where: `tests/cli.rs:13609-13611` (`extract_release_tag_check_script`)
- Problem: Funkcja dzieli `.github/workflows/release.yml` przez `split_once("\njobs:\n")`. Repozytorium nie ma głównego pliku `.gitattributes`, więc Git na `windows-latest` (`core.autocrlf=true`) pobiera `.github/workflows/release.yml` z końcami linii CRLF (`\r\n`). Wtedy `split_once("\njobs:\n")` zwraca `None` i test pada na Windows CI.
- Reproduce: W tymczasowej kopii `/config/workspace/Billet-b22` zamieniono w `.github/workflows/release.yml` końce linii `\n` na `\r\n` (`b.replace(b"\n", b"\r\n")`) i uruchomiono `cargo test --locked --test cli release_metadata_matches_package_version_and_tag_check`; test zakończył się błędem `called Result::unwrap() on an Err value: "release.yml lacks jobs section"` (`tests/cli.rs:13796`).
- Expected: `extract_release_tag_check_script` parsuje `.github/workflows/release.yml` niezależnie od końców linii (`\n` oraz `\r\n`), a `release_metadata_matches_package_version_and_tag_check` obejmuje przypadek CRLF.

## Verified claims

- **Zmiana w worktree:** `git status --short` i `git diff --stat main` w `/config/workspace/Billet-b22` potwierdziły zmianę wyłącznie w `tests/cli.rs` (+267 linii).
- **Bramki w `/config/workspace/Billet-b22`:**
  - `cargo fmt --check` -> exit 0
  - `cargo clippy --locked --all-targets -- -D warnings` -> exit 0
  - `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` -> exit 0
  - `GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null cargo test --locked --test cli release_metadata_matches_package_version_and_tag_check` -> exit 0 (`1 passed; 0 failed`)
- **Mutanty w tymczasowej kopii (`/config/workspace/Billet/tmp/b22-audit-probe`, usuniętej po próbach):**
  - Mutant 1 (`D1` — zmiana `--tag v1.2.0` na `--tag v1.1.0` w `README.md`): test `release_metadata_matches_package_version_and_tag_check` padł (`FAILED`) z błędem `"README install tag v1.1.0 does not match v1.2.0"` — **zabity**.
  - Mutant 2 (`D1` — usunięcie kroku `Check that the tag matches the package version` z `.github/workflows/release.yml`): test padł (`FAILED`) z błędem `"release.yml test job lacks tag-matching check step"` — **zabity**.
  - Mutant 3 (`D1` — osłabienie warunku `[ "v$version" = "$GITHUB_REF_NAME" ]` na `true` w `.github/workflows/release.yml`): test padł (`FAILED`) w uruchomieniu `bash` z błędem `"tag check script did not reject v0.0.0 as expected: "` — **zabity**.

## Not verified

- `lead-1` z rundy 01 (`git tag v1.2.0` i `blt release 1.2.0`) — odłożone do momentu akceptacji zmian zgodnie z decyzją z rundy 01.
- Rzeczywiste uruchomienie testu na runnerze `windows-latest` w GitHub Actions.
