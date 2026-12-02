# Handoff: B46, round 01

## Summary

Designer, architekt i audyt kontraktu działają teraz na zgłoszeniach `open` (lub zajętych przez inną rolę crew), zajmują je `blt claim --by ROLE`, a na końcu zostawiają notatkę i robią `blt unclaim`. Ścieżka `designer first:` / `architect first:` idzie przez notatki zamiast `blt revise`; `blt revise` nie ma już specjalnego wpisu. Linie `Next:` liczone są z ostatniej notatki roli. Supervisor uruchamia designera i architekta na `open` bez czekania na zatwierdzenie.

Decyzje osoby w tej sesji: architekt nie idzie pierwszy (dev implementuje od razu); praca w linked worktree `../Billet-b46` zgodnie z AGENTS.md, a nie w głównym checkoucie, który zapisał crew.

## Changes

- `crew/bin/crew`: nowe funkcje `open_next`, `contract_holder`, `contract_verdict`, `pending_first`, `last_step`, `contract_gate`, `contract_claim`; usunięte `first_role` (oparte na historii revise); `role_proposal` → `role_contract` (bramka statusu + claim, linia `Claim:`); `role_contract_audit` z bramką i claimem `contract-auditor`; dispatch `audit ID` kieruje do audytu kontraktu dla `proposed`/`open`/claimed przez designer|architect|contract-auditor; `role_dev` odmawia, gdy claim ma rola kontraktowa lub gdy notatka `X first:` nie ma późniejszej notatki gotowości; `session start designer|architect` używa tej samej bramki; `status` pokazuje blok audytu kontraktu przed pierwszą rundą w każdym statusie; tekst usage `audit`.
- `src/commands.rs` (`cmd_revise`): usunięty komentarz `<!-- notes before revise: N -->` dla powodów `architect first:` / `designer first:`.
- `crew/roles/designer.md`, `architect.md`: zgłoszenie jest już chciane (nie propozycja); koniec: notatka, potem `blt unclaim`; `unclaim` na liście dozwolonych komend.
- `crew/roles/contract-audit.md`: audyt kontraktu przed developmentem; przy `design.md` sprawdza stany widoków, teksty, interakcje i dostępność; kończy `blt note --by contract-auditor "contract audit: <verdict>"`; `no findings` → `unclaim`, `changes needed` → zostawia claim.
- `crew/roles/dev.md`: zamiast `unclaim` + `revise` tylko notatka `--by dev "<role> first: ..."` i `status`; claim zostaje.
- `crew/roles/lead.md`: notatka `--by lead "<role> first: ..."` przed `blt rework`; skrócony tekst (limit < 250 słów; usunięta ostatnia linia powtarzająca regułę z `common.md`).
- `crew/roles/supervisor.md`: propozycja czeka na zatwierdzenie; na `open` supervisor decyduje, notuje i uruchamia designera/architekta, potem idzie do kroku 2; w rework sprawdza `Next:` i najpierw uruchamia wskazaną rolę.
- `crew/README.md`: wstęp, tabela pętli (0a–0d), sekcja Supervisor, Role details (claim, przejęcie, audyt kontraktu, tabela `Next:`, ścieżka `first:` z notatek), usunięty akapit o kolejności w tej samej sekundzie po `blt revise`.
- `README.md`: jedno zdanie w „Optional: blt-crew”.
- `tests/cli.rs`: zaktualizowane `crew_review_loop`, przepisany `crew_roles_act_on_the_person_s_contract_decisions`, `crew_linked_worktree` (zatwierdza propozycję), `crew_sessions_run_the_agents`, `crew_work_without_a_crew_file` (asercje tekstu supervisora).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Role kontraktowe odmawiają na `proposed` z `Next: a person approves it (blt approve ID)` | tests/cli.rs:7494 (designer, architect, contract auditor), tests/cli.rs:10392 (session start designer) |
| 1. Odmowa na `review` | tests/cli.rs:8479 |
| 1. Odmowa przy claimie spoza crew | tests/cli.rs:8466 |
| 1. Claim na starcie (`--by designer/architect/contract-auditor`) | tests/cli.rs:7516, 7522 (assignee), 7638 (contract-auditor); architect: assercja `Claim: claimed {proposal} as architect` w crew_review_loop |
| 1. Przejęcie claimu od innej roli crew | tests/cli.rs:7732 (od contract-auditor), 8379 i 8517 (od dev) |
| 1. Ponowne uruchomienie tej samej roli zachowuje claim | tests/cli.rs:7697, assercja `Claim: kept: claimed by designer` w crew_review_loop |
| 1. Na końcu notatka i `blt unclaim` (instrukcje) | designer: assercja `finish` w crew_review_loop; contract auditor: tests/cli.rs:7631 i następna reguła |
| 1. `changes needed` zostawia claim; zgłoszenie poza `blt ready` | tests/cli.rs:7715–7727 |
| 1. Notatka `first:` od dev/lead; claim zostaje; nazwana rola go przejmuje | tests/cli.rs:8350 (prompt dev), 8503 (prompt lead), 8379, 8517 |
| 1. `dev` odmawia przy claimie roli kontraktowej | tests/cli.rs:7527, assercja dev przy `changes needed` (contract-auditor) |
| 1. `dev` odmawia przy oczekującej notatce `first:` (też w tej samej sekundzie, wg kolejności notatek) | tests/cli.rs:8337 (before_ready), 8419, 8427 |
| 1. Usunięta ścieżka `first:` w `blt revise` | tests/cli.rs:8453; `src/commands.rs` cmd_revise |
| 2. `contract-audit.md` zapisany ponownie z nowym werdyktem | assercja `Write: {contract_audit} (existing, verdict: in progress)` w crew_review_loop (dwa razy) |
| 2. Kontrola widoków/tekstów/interakcji/dostępności przy `design.md`; notatka `contract audit: <verdict>` | tests/cli.rs:7631 i następna reguła |
| 3. `Next:` dla `proposed` | tests/cli.rs:7494 (approve_next) |
| 3. `open` bez notatki roli | tests/cli.rs:7345 (open_next) i jej użycia; status po zatwierdzeniu w crew_review_loop |
| 3. `open`, ostatnia notatka designera | tests/cli.rs:7561, 7762 |
| 3. `open`, ostatnia notatka architekta | tests/cli.rs:7615 |
| 3. Audyt kontraktu w toku | tests/cli.rs:7627 |
| 3. Audyt kontraktu `changes needed` | tests/cli.rs:7715 |
| 3. Audyt kontraktu `no findings` | tests/cli.rs:7783 |
| 3. Ostatnia notatka `first:` bez późniejszej notatki gotowości | tests/cli.rs:8337 i wywołania before_ready |
| 3. `claimed` przez dev, `review` bez zmian | istniejące asercje w crew_review_loop (np. `Next: blt-crew dev {id}` po rework, lead_first) |
| 4. `work` uruchamia designera/architekta na `open`, nie czeka na zatwierdzenie | tests/cli.rs:10274 (tekst supervisora), tests/cli.rs:10392 i następny start designera po `approve` |
| 5. Dokumentacja i testy | README: tests/cli.rs:7438 i lista reguł README w crew_review_loop; `crew_shows_people_only_the_usage_forms` przechodzi |

## Checks run

- `cargo fmt --all -- --check`: bez różnic.
- `cargo clippy --locked --all-targets -- -D warnings`: bez ostrzeżeń.
- `cargo test --locked`: 11 + 154 testy, 0 błędów.

## Disputed

- `crew/SKILL.md`: kontrakt (pkt 5) każe go zaktualizować, ale nie ma w nim nic o propozycjach ani o kolejności ról; nic nie zmieniłem. Not verified, że to wystarczy — do decyzji lead.
- Przypadki spoza tabeli kontraktu, dodane przeze mnie: claimed przez designera/architekta → `blt-crew designer ID (the designer continues)`; `open` z ostatnią notatką contract-auditor i werdyktem innym niż `no findings` (osoba poprawiła kontrakt i zrobiła `unclaim`) → `blt-crew dev ID, optionally after blt-crew audit ID`; claim kogoś spoza crew → odmowa.
- Przejęcie claimu robi `blt unclaim` + `blt claim` (blt nie pozwala zająć zajętego zgłoszenia, także z `--force`). Gdy drugi krok się nie uda (np. nowy blocker), claim poprzedniej roli jest zwolniony, a crew to mówi.
- Audyt kontraktu nie przejmuje claimu od `dev` (kontrakt: „open lub zajęte przez rolę kontraktową”); `audit ID` na zgłoszeniu dev daje dotychczasową odmowę lead.
- Supervisor: dla zgłoszenia `claimed` bez linii `Preparation:` notatka brzmi teraz „preparation: the issue was already claimed” (wcześniej „...already open”).

## Unrelated problems recorded

Brak.

Worktree: /config/workspace/Billet-b46
Branch: b46-run-designer-and-architect-on-open-issues
Fingerprint: HEAD e66d2528d53e8e5ba50d3f34b241513ce5749ca2 diff a986d2ddedfe untracked e69de29bb2d1
