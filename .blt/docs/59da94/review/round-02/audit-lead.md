# Audit: B20, round 02 (lead)

## Verdict

changes needed — dwa ustalenia P3; zachowanie zgodne z kontraktem, D1–D3 z rundy 01 wykonane.

## Code state

`Code:` z crew: matches the handoff (HEAD 8da731737ad7eef303ac0363d04019b4e67b7dcb diff 7d4e08a0ef87 untracked 3896ead207a5).

## Findings

### lead-1 (P3) Kolejność kaskady przy ≥10 podzadaniach nie jest chroniona testem

- Where: `src/commands.rs:2475`–`2480` (`subtree`, sortowanie numeryczne po segmentach ID); `tests/cli.rs`, `subtasks_inherit_their_parents_approval`.
- Problem: `check::scan(...).descendants` zwraca potomków posortowanych leksykograficznie po ID (`src/check.rs:206`), a `subtree` przestawia ich na kolejność drzewa przez numeryczny klucz. SPEC (akapit o `approve`/`revise` i plan testów: „output line in tree order”) wymaga kolejności drzewa. Kod działa poprawnie, ale test buduje najwyżej 4 dzieci na poziomie, więc kolejność leksykograficzna i numeryczna się pokrywają, a regresja do porządku leksykograficznego (`B1.10` przed `B1.2`) przechodzi testy.
- Reproduce: w kopii repozytorium zamień w `subtree` `.map(|n| n.parse::<u64>().unwrap_or(u64::MAX))` na `.map(|n| n.to_string())` i uruchom `cargo test` → wszystkie testy przechodzą (mutant M11b przeżył). Sonda na obecnym kodzie: rodzic z 11 podzadaniami `proposed`, `blt approve` → `approved B1`, `B1.1` … `B1.9`, `B1.10`, `B1.11` (poprawnie).
- Expected: test kaskady obejmuje poziom z co najmniej 10 rodzeństwem i sprawdza dokładne wyjście w kolejności drzewa; mutant M11b jest zabity.

### lead-2 (P3) Ucięta linia w akapicie SPEC o `approve`/`revise`

- Where: `SPEC.md:136` (`  unchanged. Both`).
- Problem: akapit dodany w tej zmianie ma w środku linię z dwoma słowami, po której tekst przechodzi do następnej linii; sąsiednie linie są zawinięte do pełnej szerokości. Ten sam rodzaj usterki co D3 w rundzie 01.
- Reproduce: `sed -n 134,138p SPEC.md`.
- Expected: akapit zawinięty jak sąsiednie; treść bez zmian.

## Verified claims

- Gates (uruchomione w worktree): `cargo fmt --all -- --check` → kod 0; `cargo clippy --locked --all-targets -- -D warnings` → bez ostrzeżeń; `cargo test` → 11 + 43 passed.
- D1 (rundy 01): komunikat odmowy w `src/commands.rs:2428`–`2434` zależy od statusów. Asercje na dokładnym komunikacie: tests/cli.rs:581 (`claimed` + `review`), 595 (sam `review`), 604 (sam `claimed`); między nimi `unclaim` (`claimed`), `rework` (tests/cli.rs:599) i `unclaim` przechodzą. Sonda: rodzic `open`, dziecko `open`, wnuki w `review` i `claimed` → odmowa wymienia oba wnuki z obiema podpowiedziami; `close` na obu przechodzi, potem `revise` zwraca rodzica i dziecko. `SPEC.md:132`–`135` zgodne z komunikatem. Mutanty M13 (podpowiedź dla `review` zawsze) — zabity.
- D2: frazy w `start_covers_workflow_rules_in_order` (tests/cli.rs:1626–1628); mutant M14 (usunięcie fragmentu z `src/instructions.rs`) → zabity przez `start_covers_workflow_rules_in_order`.
- D3: `sed -n 30,34p crew/roles/designer.md` — krok 5 zawinięty jak sąsiednie.
- Kontrakt, `add`: sonda — wnuk pod `open` dzieckiem ma `approved via B1.1` (nazywa bezpośredniego rodzica). Mutanty: M1 (dziedziczy tylko `open`), M2 (dziedziczy też `closed`), M3 (wpis bez rodzica) → zabite przez `subtasks_inherit_their_parents_approval`.
- Kontrakt, `approve`: M4 (brak kaskady) → zabity przez `readiness_table`, `crew_review_loop`, `subtasks_inherit_their_parents_approval`; M5 (wpis `approved` zamiast `approved via`) → zabity.
- Kontrakt, `revise`: M6 (brak kaskady), M7 (`review` nie blokuje), M8 (`claimed` nie blokuje), M9 (odmowa wymienia tylko pierwszego), M10 (wpis bez powodu), M12 (pominięcie nieużywalnego pliku potomka) → zabite przez `subtasks_inherit_their_parents_approval`. „Nothing changes” sprawdzane `tree_bytes` w teście. M11a (odwrócona kolejność) → zabity; M11b → lead-1.
- Kontrakt, tekst `blt start` / blok AGENTS: oba z tego samego makra `text!` w `src/instructions.rs`; zasada o nowym zakresie obecna (M14).
- Kontrakt, dokumentacja: `grep` po README.md, SPEC.md, src, crew nie znajduje stwierdzenia, że zatwierdzenie rodzica nie zatwierdza dzieci; README i SPEC opisują nowe reguły.
- Kontrakt, crew: `crew/roles/splitting.md` zawiera kryteria z kontraktu (własne kryteria akceptacji, osobny review i integracja, `main` przechodzi bramki; nie dzielić kolejnych kroków; w razie wątpliwości nie dzielić) jako dobrą praktykę. Developer rozważa podział przy czytaniu kontraktu, przed kodem (`crew/roles/dev.md`); lead może zaproponować podział zamiast kolejnej rundy i sprawdza zakres podzadań (`crew/roles/lead.md`, krok 4). Wytyczna dołączana do designera, architekta, developera i leada, nie do audytora: mutanty M15, M16, M17 → zabite przez `crew_review_loop`. „Subtasks start as proposals” w rolach designera i architekta jest prawdziwe, bo `crew/bin/crew` (`role_proposal`) uruchamia je tylko dla `proposed`.
- SPEC: „They write the descendants before the issue itself” — potwierdzone czytaniem kodu (`cascade` przed `store::write_issue` rodzica w `cmd_approve` i `cmd_revise`); ponowne uruchomienie po przerwaniu dokończy resztę, bo rodzic pozostaje w stanie wyjściowym.

## Not verified

- Zachowanie po rzeczywistym przerwaniu w połowie kaskady (SPEC) — brak testu; potwierdziłoby je wstrzyknięcie błędu zapisu po pierwszym potomku i ponowne uruchomienie komendy. Poza kontraktem B20, więc bez ustalenia.
