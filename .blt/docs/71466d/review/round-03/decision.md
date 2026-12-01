# Decision: B39, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Zabezpieczyć krok audytu kontraktu w teście przepływu

- Change: Dodaj w `tests/cli.rs` asercję, która wymaga wiersza `0c` dla opcjonalnego `blt-crew audit ID` na propozycji w przepływie README.
- Where: `tests/cli.rs:7243-7252`, przy asercjach `flow_prose`.
- Done when: `cargo test --locked crew_review_loop -- --exact` przechodzi dla bieżącego README i kończy się niepowodzeniem po usunięciu wiersza `0c` z `crew/README.md`.

### D2 (P2) Polecić rolom odpowiedź na findings audytu

- Change: Uzupełnij prompty projektanta i architekta o obowiązek przeczytania `contract-audit.md` oraz odpowiedzi na każde finding w ich dokumencie i w opisie issue. Dodaj test sprawdzający te instrukcje.
- Where: `crew/roles/designer.md`, `crew/roles/architect.md` oraz `tests/cli.rs` w `crew_review_loop`.
- Done when: Wygenerowane instrukcje obu ról zawierają ten obowiązek, a test kończy się niepowodzeniem po usunięciu go z któregokolwiek promptu.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Nie odrzucono żadnego punktu. |

## Decided by the person

Brak punktów wymagających decyzji osoby. D1 i D2 wynikają bezpośrednio z zatwierdzonego kontraktu B39.

## Sources

- Kontrakt B39 z `blt show B39`.
- `.blt/docs/71466d/review/round-03/handoff.md`.
- `.blt/docs/71466d/review/round-02/decision.md`.
- `.blt/docs/71466d/review/round-02/audit-lead.md`.
- `cargo fmt --all -- --check`.
- `cargo clippy --locked --all-targets -- -D warnings`.
- `cargo +1.89 test --locked`.
- Mutanty uruchomione w tymczasowej kopii repozytorium.
