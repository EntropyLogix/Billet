# Audit: B20, round 01 (lead)

## Verdict

changes needed — trzy ustalenia P3; zachowanie zgodne z kontraktem.

Uwaga o niezależności: ta sama sesja zaimplementowała B20 w rundzie 01. Ten raport opiera się wyłącznie na sondach, mutantach i bramkach uruchomionych w trakcie audytu, nie na handoffie. Niezależne spojrzenie zapewnia raport 2.

## Code state

`Code:` z crew: matches the handoff (HEAD 8da731737ad7eef303ac0363d04019b4e67b7dcb diff 333addbf9a61 untracked 3896ead207a5). Po audycie `git status` w worktree pokazuje te same pliki co przed nim.

## Findings

### lead-1 (P3) Odmowa `revise` podpowiada `unclaim` dla podzadania w `review`

- Where: `src/commands.rs`, komunikat w `cmd_revise` („unclaim or close them first”); `SPEC.md`, opis `revise` („they are unclaimed or closed first”).
- Problem: dla potomka w `review` podpowiedź prowadzi w ślepą uliczkę: `blt unclaim` odmawia dla statusu `review`. Dla `review` działa `close` albo `rework`, a potem `unclaim`.
- Reproduce: rodzic `open`, wnuk zajęty i oddany do `review`; `blt revise P --reason r` → `blt: issue B1 has subtasks in progress: B1.1.1 (review); unclaim or close them first`; `blt unclaim B1.1.1` → `blt: issue B1.1.1 is review and cannot unclaim`.
- Expected: podpowiedź w odmowie i opis w SPEC wskazują dla każdego wymienionego statusu działanie, które rzeczywiście przechodzi (dla `claimed`: `unclaim` albo `close`; dla `review`: `close` albo `rework`, a potem `unclaim`); test asercją na dokładnym komunikacie obejmuje oba statusy.

### lead-2 (P3) Zasada o zakresie podzadań w tekście `blt start` nie jest chroniona testem

- Where: `src/instructions.rs:17`; brak asercji w `tests/cli.rs`.
- Problem: kontrakt wymaga, by instrukcje z `blt start` mówiły, że podzadanie tylko dzieli zakres, a nowy zakres to osobna propozycja. Mutant usuwający ten fragment z `WORKFLOW` przechodzi całą suitę.
- Reproduce: w kopii repo usunąć z `src/instructions.rs` fragment „, which divides the issue's scope and inherits its approval, so new scope is a separate proposal without `--parent`” i uruchomić `cargo test --test cli` → 43 passed.
- Expected: test sprawdza, że wyjście `blt start` zawiera zasadę o dziedziczeniu zatwierdzenia przez podzadanie i o nowym zakresie jako osobnej propozycji bez `--parent`; ten mutant ginie.

### lead-3 (P3) Zepsute zawijanie akapitu w `crew/roles/designer.md`

- Where: `crew/roles/designer.md`, krok 5.
- Problem: po edycji linia „with {{ID}}. A subtask's design document” kończy się w połowie szerokości, a reszta zdania przechodzi do następnej linii; pozostałe akapity ról są zawinięte do pełnej szerokości.
- Reproduce: `sed -n 30,34p crew/roles/designer.md`.
- Expected: krok 5 zawinięty jak sąsiednie akapity, bez zmiany treści.

## Verified claims

- Bramki: `cargo test` (stable) → 11 + 43 passed; `cargo +1.89 test --locked` z osobnym `CARGO_TARGET_DIR` → 11 + 43 passed; `cargo fmt --all -- --check` → czysto; `cargo clippy --locked --all-targets -- -D warnings` (uruchomione przez dewelopera i ponownie w kopii przy mutantach bez błędów kompilacji).
- Mutanty w kopii repo (`cargo test --test cli`), po jednym lub więcej na punkt kontraktu:
  - M1 `add`: rodzic `review` nie liczy się jako zatwierdzony → zabity (`subtasks_inherit_their_parents_approval`).
  - M2 `add`: rodzic `proposed` liczy się jako zatwierdzony → zabity (`subtasks_inherit_their_parents_approval`, `crew_review_loop`).
  - M3 `add`: wpis dziedziczenia bez nazwy rodzica → zabity.
  - M4 `add`: `--approved` ignorowane pod zatwierdzonym rodzicem → zabity.
  - M5 `approve` bez kaskady → zabity (`crew_review_loop`, `readiness_table`, `subtasks_inherit_their_parents_approval`).
  - M6 `approve` kaskaduje tylko do dzieci, nie wnuków → zabity.
  - M7 `approve`: wpis kaskady bez `via <ID>` → zabity.
  - M8 `revise`: potomek `review` nie blokuje → zabity.
  - M9 `revise`: potomek `claimed` nie blokuje → zabity.
  - M10 `revise` bez kaskady → zabity.
  - M11 `revise`: wpis kaskady bez powodu → zabity.
  - M12 wyjście w odwrotnej kolejności drzewa → zabity.
  - M13 nieużywalny potomek ignorowany → zabity.
  - M14 odmowa `revise` wyłączona → zabity.
  - M15 lead bez wytycznej podziału → zabity (`crew_review_loop`).
  - M16 audytor z wytyczną podziału → zabity (`crew_review_loop`).
  - M17 dev bez wytycznej podziału → zabity (`crew_review_loop`).
  - M18 tekst `blt start` bez zasady o podzadaniach → przeżył (lead-2).
- Sondy w katalogu tymczasowym na binarce z worktree:
  - MCP `approve` na rodzicu `proposed` z podzadaniem `proposed` → wynik narzędzia `approved B2\napproved B2.1\n`, `isError: false`.
  - podzadanie rodzica `closed` → `proposed`; podzadanie odroczonego rodzica `open` → `open`.
  - `approve` na `open` → nadal odmowa `is open and cannot approve`.
  - `revise` rodzica z potomkami tylko `closed` → cofa sam rodzic, bez błędu.
- Dokumentacja: diff `SPEC.md`, `README.md`, `crew/README.md`, ról i `src/instructions.rs` względem `main` przeczytany; opisy zgodne z zachowaniem z sond i testów; zdanie „approving a parent does not approve its children” usunięte.
- Rola crew: `crew/roles/splitting.md` dołączana do designer, architect, dev i lead (`crew/bin/crew`, potwierdzone M15–M17 i asercją tests/cli.rs:5811); dev rozważa podział przed kodem, lead sprawdza zakres podzadań i może zaproponować podział — zgodnie z kontraktem; wytyczna sformułowana jako dobra praktyka.

## Not verified

- Dokańczanie przerwanej kaskady (SPEC: potomkowie zapisywani przed rodzicem). Kod zapisuje potomków przed rodzicem, a powtórzenie komendy przetwarza pozostałe statusy, ale samego przerwania w trakcie zapisu nie symulowałem; potwierdziłby to test z wstrzymanym zapisem albo sonda przerywająca proces po pierwszym zapisie.
