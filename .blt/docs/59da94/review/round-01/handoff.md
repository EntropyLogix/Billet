# Handoff: B20, round 01

## Summary

Zatwierdzenie podzadania wynika teraz z zatwierdzenia rodzica: `add --parent` pod zatwierdzonym rodzicem tworzy `open`, `approve` zatwierdza `proposed` potomków, a `revise` cofa `open` potomków albo odmawia, gdy któryś jest `claimed`/`review`. SPEC, README, tekst `blt start` i role crew opisują nowe zasady; crew ma jedną wspólną wytyczną podziału (`crew/roles/splitting.md`).

Rozstrzygnięcia w miejscach, których kontrakt nie nazywa wprost (opisane w SPEC):
- rodzic `closed`: podzadanie startuje `proposed` (praca pod zamkniętym zgłoszeniem to nowy zakres, a kontrakt wymienia jako zatwierdzone tylko `open`/`claimed`/`review`);
- `approve` i `revise` odmawiają i nic nie zmieniają, gdy plik potomka jest nieużywalny (`unresolved subtask <path> (unusable)` z podpowiedzią `blt check`), bo nie da się ustalić jego statusu;
- potomkowie są zapisywani przed rodzicem, więc po przerwaniu ta sama komenda dokańcza resztę;
- jednoliniowe opisy `approve`/`revise` w ogólnym helpie zostały bez zmian (dalej prawdziwe dla samego zgłoszenia); strony helpa per komenda powstają w B18, na którym zostawiłem notatkę.

## Changes

- `src/commands.rs`: `cmd_add` dziedziczy zatwierdzenie (`approved via <parent>`); `cmd_approve`/`cmd_revise` z kaskadą przez wspólne `subtree` (odmowa przy nieużywalnym potomku, kolejność drzewa) i `cascade` (przejście przez `domain::transition`, wpis historii, zapis).
- `src/instructions.rs`: punkt o podzadaniach w tekście `blt start` — podzadanie dzieli zakres i dziedziczy zatwierdzenie, nowy zakres to osobna propozycja bez `--parent`.
- `SPEC.md`: reguły zatwierdzania podzadań, kaskady `approve`/`revise`, tekst `blt start`, scenariusz testowy; usunięte zdanie, że zatwierdzenie rodzica nie zatwierdza dzieci.
- `README.md`: akapit o zatwierdzaniu podzadań w „Subtasks and dependencies”, odsyłacz w „Workflow”, przykład podziału bez `--approved` na podzadaniach.
- `crew/roles/splitting.md` (nowy): wspólna wytyczna — dobra praktyka, nie obowiązek; kryterium, zakres, zatwierdzanie, sposób.
- `crew/bin/crew`: wytyczna dołączana do ról designer, architect, dev i lead (nie do audytora).
- `crew/roles/dev.md`: sprawdzenie wytycznej przy czytaniu kontraktu, przed kodem; propozycja podziału tylko gdy pasuje; po zgodzie osoby podzadania, notatka, `unclaim`.
- `crew/roles/architect.md`, `crew/roles/designer.md`: krok 5 odwołuje się do wytycznej; podzadania zatwierdzane razem z rodzicem.
- `crew/roles/lead.md`: nowy krok 4 — kontrola, czy podzadania mieszczą się w kontrakcie, i możliwość zaproponowania podziału zamiast kolejnej rundy.
- `crew/README.md`: akapit o wspólnej wytycznej.
- `tests/cli.rs`: nowy test generyczny `subtasks_inherit_their_parents_approval` i cztery testy dostosowane do nowego kontraktu. Zachowują to, co sprawdzały; tam, gdzie potrzebny był `proposed` potomek zatwierdzonego rodzica, powstaje on teraz przez `revise` samego potomka (tests/cli.rs:1394, :3540, :3558), a oczekiwania zmieniły się w tests/cli.rs:5942 i :6575.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `add --parent` pod `open`/`claimed`/`review` → `open` z `approved via <parent>` | `subtasks_inherit_their_parents_approval`: tests/cli.rs:537 (status) i :541 (historia), pętla po `every_status()` |
| pod `proposed` i `closed` → `proposed` bez historii; `--approved` zawsze `open` z `approved` | tests/cli.rs:537 i :541, te same wiersze macierzy |
| `approve` rodzica `proposed` zatwierdza `proposed` potomków na dwóch poziomach (także pod pośrednim `open`), wpis `approved via <ID>`, wyjście w kolejności drzewa; pozostali bez zmian | `cascade_case` wywołany w tests/cli.rs:567; asercja wyjścia tests/cli.rs:494, stan i historia każdego potomka tests/cli.rs:511 |
| `revise` cofa `open` potomków z `revised via <ID>: <reason>`; pozostali bez zmian | `cascade_case` w tests/cli.rs:594; asercje tests/cli.rs:494 i :511 |
| `revise` odmawia przy `claimed` i `review` (różne poziomy), wymienia je i nic nie zmienia | tests/cli.rs:581 (dokładny komunikat), tests/cli.rs:588 (bajty rejestru) |
| wpisy historii | tests/cli.rs:511 (pełna historia bez znaczników czasu) i :541 |
| `approve`/`revise` odmawiają przy nieużywalnym potomku i nic nie zmieniają | tests/cli.rs:612 (komunikat), tests/cli.rs:618 (bajty rejestru) |
| nowy zakres to osobna propozycja — tekst `blt start` | `src/instructions.rs:17` |
| SPEC, README i tekst `blt start` opisują nowe reguły; usunięte zdanie o braku kaskady | `git diff main -- SPEC.md README.md src/instructions.rs`; `grep -n "does not approve its children" SPEC.md` → brak wyniku |
| wspólna wytyczna dla designer/architect/dev/lead, nie dla audytora | `crew_review_loop`: tests/cli.rs:5811 |
| `approve` w pętli crew zatwierdza podzadanie razem z rodzicem | tests/cli.rs:5942 |
| test wykrywa błędy | mutanty na próbce: kaskada `approve` filtrowana po złym statusie → test FAILED; wyłączona odmowa `revise` → test FAILED |

## Checks run

- `cargo test` → 11 + 43 testy, wszystkie przechodzą.
- `cargo fmt --all -- --check` → czysto (po `cargo fmt --all`, który zmienił tylko nowe linie).
- `cargo clippy --locked --all-targets -- -D warnings` → bez ostrzeżeń.
- Test ręczny w katalogu tymczasowym: dziedziczenie, kaskada `approve` na trzech poziomach, odmowa i kaskada `revise`.

## Disputed

Brak.

## Unrelated problems recorded

- B21 „Make blt-crew work with linked worktrees” (propozycja w rejestrze checkoutu `main`): crew i `blt` czytają `.blt` z bieżącego katalogu, a reguła worktree z `AGENTS.md` nie mówi, gdzie uruchamiać role. Audyt B20 trzeba uruchomić w `/config/workspace/Billet-b20`.

Fingerprint: HEAD 8da731737ad7eef303ac0363d04019b4e67b7dcb diff 333addbf9a61 untracked 3896ead207a5
