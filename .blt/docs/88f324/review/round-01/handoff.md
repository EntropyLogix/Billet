# Handoff: B45, round 01

## Summary

Zrealizowano B45: `blt-crew archive` działa wyłącznie lokalnie bez tworzenia commita, `blt-crew close ID...` zatwierdza niezatwierdzone archiwa jednym commitem `Archive issue documents`, dodano opcjonalny audyt archiwum (`blt-crew audit [ID...]` oraz `crew/roles/archive-audit.md`), zaktualizowano komunikaty `Next:` dla zamkniętych zgłoszeń oraz dokumentację i testy.

Decyzje osoby z tej sesji:
- developer kontynuuje bezpośrednio (bez wcześniejszego przeglądu przez `architect` lub `designer`);
- praca odbywa się w podłączonym worktree `/config/workspace/Billet-b45` na gałęzi `b45-archive-issue-documents-locally-without-a-commit` zgodnie z `AGENTS.md`.

## Changes

- `crew/bin/crew`:
  - `usage()` (`crew/bin/crew:34-67`): usunięto `archive --release NAME`, dodano `archive [ID...]`, `audit [ID...]` oraz `close ID...`.
  - `archive_state()`, `archive_last_note()`, `archive_next()`, `next_step()` (`crew/bin/crew:223-258`, `1390-1429`): rozpoznawanie stanów zamkniętego zgłoszenia (`full`, `uncommitted`, `committed`, `none`) na podstawie gita i ostatniej notatki `archivist`/`archive-auditor`.
  - `role_archive()` i `archive_finish_apply()` (`crew/bin/crew:1475-1735`, `2084-2182`): usunięto `--release` oraz sprawdzanie upstream/remote; dodano wybór wszystkich niearchiwalnych zamkniętych zgłoszeń bez ID; zachowano kontrolę pełnych dokumentów w `HEAD` i ponowne uruchomienie na niezatwierdzonym `summary.md`; `--finish` waliduje `summary.md`, usuwa pozostałe dokumenty z drzewa roboczego, dodaje notatkę `blt note ID --by archivist "archive: summary written"`, nie robi commita i wypisuje `Next:`.
  - `role_close()`, `close_archive()` i `archive_commit_apply()` (`crew/bin/crew:1173-1315`, `1744-1939`): obsługa `close ID...` dla zamkniętych zgłoszeń z niezatwierdzonym `summary.md`, ponowna walidacja każdego `summary.md`, jeden commit `Archive issue documents` wyłącznie z katalogami dokumentów i plikami tych zgłoszeń (z zachowaniem ochrony przed hookami i wycofywania przy błędzie) oraz ostrzeżenie gdy ostatnia notatka `archive-auditor` brzmi `changes needed`.
  - `role_archive_audit()` i dispatch `audit` (`crew/bin/crew:1941-2025`, `2782-2807`): obsługa `audit [ID...]` dla zamkniętych zgłoszeń z niezatwierdzonym `summary.md`, odmowa dla stanów mieszanych oraz zachowanie pojedynczego ID dla `proposed` i `review`.
  - `role_status()` oraz odmowy na zamkniętych zgłoszeniach (`role_dev`, `role_close`, `role_proposal`, `role_work`): wyświetlanie stanu archiwum i linii `Next:` zgodnej z punktem 4 kontraktu.
- `crew/roles/archive-audit.md`: nowa krótka rola audytora archiwum w prostym Basic English.
- `crew/roles/archivist.md`: zaktualizowana rola w prostym Basic English (czytanie dokumentów przez `git show` z `HEAD`, brak commita w `--finish`, zakończenie linią `Next:` z `--finish`).
- `crew/roles/closer-main.md`, `crew/roles/closer-branch.md`: usunięto nieaktualne zdanie, że `status` nie daje `Next:` dla zamkniętego zgłoszenia.
- `crew/SKILL.md`, `crew/README.md`, `README.md`: zaktualizowana składnia, opis roli `archive auditor`, przepływ w `## The loop` (`blt-crew flow`) i opis archiwizacji jako osobnego lokalnego kroku bez powiązania z wydaniem; lista kontrolna wydania w `README.md` bez zmian.
- `tests/cli.rs`: zaktualizowane istniejące testy i dodane nowe testy dla wszystkich wymagań B45.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1a. `archive ID...` i `archive` bez ID | `crew/bin/crew:2084-2156`; `tests/cli.rs:11933` (`crew_archives_closed_issue_documents`), `tests/cli.rs:13213` (`crew_archive_refusal_names_issues_left`) — `cargo test --locked -q`: ok |
| 1b. Usunięcie `archive --release NAME` | `crew/bin/crew:2084-2104`; `tests/cli.rs:12658` (`crew_archive_refuses_release_flag`) — `cargo test --locked -q`: ok |
| 1c. Usunięcie sprawdzania upstream/remote | `crew/bin/crew:1475-1495`; `grep -rn "upstream\|@{u}" crew/` (brak wyników); `tests/cli.rs:12404` (`crew_archive_ignores_upstream_and_remotes`) — `cargo test --locked -q`: ok |
| 1d. Sprawdzenie pełnych dokumentów w `HEAD` | `crew/bin/crew:1383-1388`, `1475-1565`; `tests/cli.rs:12376`, `12438`, `12465`, `12531`, `12716`, `13281`, `13350` — `cargo test --locked -q`: ok |
| 1e. `archive --finish ID...` bez commita, usuwa pozostałe pliki i dodaje notatkę `archivist` | `crew/bin/crew:1680-1735`, `2164-2181`; `tests/cli.rs:11933` (`crew_archives_closed_issue_documents`), `tests/cli.rs:12182` (`crew_archives_closed_issue_without_documents`), `tests/cli.rs:12225` (`crew_archive_finish_refuses_bad_summaries`) — `cargo test --locked -q`: ok |
| 1f. Ponowne uruchomienie `archive ID` przy niezatwierdzonym `summary.md` i pełnych dokumentach w `HEAD` | `crew/bin/crew:1475-1495`, `1670-1678`; `tests/cli.rs:13281` (`crew_archive_start_refuses_edited_committed_summary_and_reruns_uncommitted`) — `cargo test --locked -q`: ok |
| 2a. `close ID...` sprawdza `summary.md` i robi jeden commit `Archive issue documents` tylko z katalogami dokumentów i plikami zgłoszeń | `crew/bin/crew:1173-1202`, `1855-1939`; `tests/cli.rs:11933`, `12182`, `12577`, `12800`, `13002`, `13654` (`crew_close_archive_validates_summaries_and_warns_on_changes_needed`) — `cargo test --locked -q`: ok |
| 2b. Ostrzeżenie `close` przy ostatniej notatce audytu `changes needed` i kontynuacja commita | `crew/bin/crew:1927-1934`; `tests/cli.rs:13654` (`crew_close_archive_validates_summaries_and_warns_on_changes_needed`) — `cargo test --locked -q`: ok |
| 2c. Ręczny commit archiwum rozpoznawany z gita | `crew/bin/crew:1390-1402`; `tests/cli.rs:13533` (`crew_closed_next_steps_follow_archive_and_audit_state`) — `cargo test --locked -q`: ok |
| 3a. `audit ID...` i `audit` bez ID dla niezatwierdzonych archiwów, odmowa stanów mieszanych, jedno ID dla `proposed`/`review` | `crew/bin/crew:1941-2025`, `2782-2807`; `tests/cli.rs:7249` (`crew_review_loop`), `tests/cli.rs:13394` (`crew_archive_audit_checks_uncommitted_summaries_and_refuses_mixed_states`) — `cargo test --locked -q`: ok |
| 3b–d. `crew/roles/archive-audit.md`, brak zapisu plików, notatka `--by archive-auditor`, `AA1`, ostatnia notatka się liczy, bez zmiany statusu | `crew/roles/archive-audit.md:1-27`; `tests/cli.rs:13394`, `tests/cli.rs:13533`, `tests/cli.rs:13654` — `cargo test --locked -q`: ok |
| 4. Wszystkie 5 przypadków `Next:` dla zamkniętych zgłoszeń (`status`, koniec `archive --finish`, koniec audytu archiwum, odmowy) | `crew/bin/crew:1411-1429`, `2179-2181`, `2209-2223`; `crew/roles/archive-audit.md:25-27`; `tests/cli.rs:10773` (`crew_closer`), `tests/cli.rs:13533` (`crew_closed_next_steps_follow_archive_and_audit_state`) — `cargo test --locked -q`: ok |
| 5. Usunięcie archiwizacji z tekstów o wydaniach; lista kontrolna wydania bez zmian | `README.md:488-499` (bez zmian w diff), `README.md:577-584`, `crew/README.md:23-28`, `424-465`; `grep -rn -i "release" crew/` pokazuje tylko `crew/roles/dev.md:9`; `tests/cli.rs:7431-7438` — `cargo test --locked -q`: ok |
| 6. Aktualizacja `crew/SKILL.md`, `crew/README.md`, `README.md`, `usage()` i `tests/cli.rs` | `crew/SKILL.md:3-4`, `34-37`; `crew/bin/crew:37-47`; `tests/cli.rs:11680` (`crew_shows_people_only_the_usage_forms`), `tests/cli.rs:7249` (`crew_review_loop`) — `cargo test --locked -q`: ok |

## Checks run

- `sh -n /config/workspace/Billet-b45/crew/bin/crew` — ok
- `cargo fmt --all -- --check` — ok
- `cargo clippy --locked --all-targets -- -D warnings` — ok
- `cargo test --locked -q` — ok (11 unit tests, 156 CLI tests, 0 failed)
- `cargo +1.89 test --locked -q` — ok (11 unit tests, 156 CLI tests, 0 failed)
- `cd /config/workspace/Billet && blt check` — `registry is clean`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b45
Branch: b45-archive-issue-documents-locally-without-a-commit
Fingerprint: HEAD 26b362600dd318865c7dd81fdb6f0b2d41c3ca39 diff f7135a0cd7c4 untracked b0b94c814307
