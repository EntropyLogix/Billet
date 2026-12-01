# Audit: B39, round 03 (lead)

## Verdict

changes needed

## Code state

WARNING: CHANGED since the handoff.
  handoff: HEAD f49d7ff7518b14b4063d7342c23bedaa178f473e diff e9c762c64311 untracked 622f4c78e691
  now:     HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff e9c762c64311 untracked 622f4c78e691

Zmiana HEAD pochodzi z niezależnego commita dotyczącego innego issue. Diff i zbiór plików nieśledzonych są takie same jak w przekazaniu. Audyt wykonałem na bieżącym drzewie.

## Findings

### lead-1 (P2) Przepływ nie ma testu dla kroku audytu kontraktu

- Where: `crew/README.md:17`, `tests/cli.rs:7243-7252`
- Problem: Wiersz `0c` wymaga pokazania opcjonalnego audytu kontraktu w przepływie. Test buduje oczekiwany przepływ z tego samego README i nie sprawdza obecności wiersza audytu. Mutant usuwający wiersz `0c` przechodzi `cargo test --locked crew_review_loop -- --exact` z kodem 0.
- Reproduce: W tymczasowej kopii usuń wiersz `| 0c | optional: `/blt-crew audit ID` on a proposal | ... |` z `crew/README.md`, a następnie uruchom `cargo test --locked crew_review_loop -- --exact`.
- Expected: Test powinien wymagać wiersza `0c` lub równoważnego tekstu w przepływie i zakończyć się niepowodzeniem po usunięciu kroku audytu.

### lead-2 (P2) Role projektanta i architekta nie instruują odpowiedzi na findings audytu

- Where: `crew/roles/designer.md:10-32`, `crew/roles/architect.md:8-36`
- Problem: `collect` przekazuje `contract-audit.md` pod `Read:`, ale oba prompty nie mówią rolom, aby przeczytały ten raport i odpowiedziały na jego findings w dokumencie oraz opisie issue. Kontrakt wymaga obu działań. Test z `tests/cli.rs:7419-7431` sprawdza tylko obecność ścieżki w `Read:`.
- Reproduce: Uruchom `blt-crew designer ID` i `blt-crew architect ID` dla propozycji z `contract-audit.md`, a następnie przeczytaj wygenerowane instrukcje. Zawierają ścieżkę raportu, lecz nie zawierają polecenia odpowiedzi na jego findings.
- Expected: Instrukcje obu ról powinny wymagać przeczytania `contract-audit.md` oraz odpowiedzi na każde finding w odpowiednim dokumencie i w opisie issue.

## Verified claims

- Punkt 1 kontraktu jest chroniony. Mutant kierujący propozycję do lead auditora zamiast contract auditora zakończył `crew_review_loop` kodem 101.
- Punkt 2 kontraktu jest chroniony. Mutant zmieniający `ambiguous rules` na `ambiguous contracts` zakończył `crew_review_loop` kodem 101.
- Punkt 3 kontraktu jest chroniony. Mutant zmieniający `- Expected:` na `- Result:` zakończył `crew_review_loop` kodem 101.
- Punkt 4 ma ochronę dla przekazywania raportu. Mutant usuwający linię `collect` dla `contract-audit.md` zakończył `crew_review_loop` kodem 101. Mutant pomijający renderowanie istniejącego raportu również zakończył test kodem 101.
- Punkt 5 kontraktu jest chroniony. Mutant usuwający sekcję raportu z `status` zakończył `crew_review_loop` kodem 101.
- Punkt 6 ma testy dokumentacji, lecz mutant usuwający wiersz `0c` z README przeszedł `crew_review_loop` kodem 0. To jest finding `lead-1`.
- `cargo fmt --all -- --check` zakończyło się kodem 0.
- `cargo clippy --locked --all-targets -- -D warnings` zakończyło się kodem 0.
- `cargo +1.89 test --locked` zakończyło się kodem 0. Przeszło 11 testów jednostkowych, 112 testów CLI i 0 testów dokumentacji.
- Wszystkie pięć zmian z decyzji rundy 02 jest obecne i ma działającą weryfikację, poza brakującą ochroną przepływu opisaną w `lead-1`.

## Not verified

Brak.
