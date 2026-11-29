# Decision: B20, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Podpowiedź w odmowie `revise` ma działać dla każdego statusu

- Change: komunikat odmowy `revise` przy potomkach `claimed`/`review` kończy się teraz „unclaim or close them first”, ale `blt unclaim` odmawia dla `review`. Podpowiedź ma wskazywać działanie, które rzeczywiście przechodzi: dla `claimed` — `unclaim` albo `close`; dla `review` — `close` albo `rework`, a potem `unclaim`. Ten sam opis popraw w `SPEC.md` („they are unclaimed or closed first”). Lista potomków ze statusami zostaje bez zmian.
- Where: `src/commands.rs`, `cmd_revise` (komunikat odmowy); `SPEC.md`, akapit o `approve`/`revise`; asercja w `tests/cli.rs` w teście `subtasks_inherit_their_parents_approval` (obecnie tests/cli.rs:581).
- Done when: dla każdego statusu wymienionego w odmowie podpowiedziana komenda przechodzi na tym potomku (sprawdzone sondą: rodzic `open`, wnuk w `review`); test asercją na dokładnym komunikacie obejmuje potomka `claimed` i `review`; opis w SPEC jest zgodny z komunikatem.

### D2 (P3) Test na zasadę o podzadaniach w tekście `blt start`

- Change: dodaj asercję, że wyjście `blt start` zawiera zasadę, że podzadanie dzieli zakres zgłoszenia i dziedziczy jego zatwierdzenie, a nowy zakres to osobna propozycja bez `--parent`.
- Where: `tests/cli.rs` (istniejący test obejmujący `blt start` albo `subtasks_inherit_their_parents_approval`); tekst w `src/instructions.rs:17` bez zmian treści.
- Done when: mutant usuwający z `src/instructions.rs` fragment „, which divides the issue's scope and inherits its approval, so new scope is a separate proposal without `--parent`” powoduje niepowodzenie testu.

### D3 (P3) Zawijanie kroku 5 w `crew/roles/designer.md`

- Change: zawiń krok 5 („Split when it helps”) do pełnej szerokości jak sąsiednie akapity; treść bez zmian.
- Where: `crew/roles/designer.md`, krok 5 (linia „with {{ID}}. A subtask's design document” jest ucięta w połowie).
- Done when: `sed -n 30,34p crew/roles/designer.md` pokazuje akapit zawinięty jak pozostałe kroki, a `git diff main -- crew/roles/designer.md` różni się od rundy 01 tylko układem linii kroku 5.

## Rejected points

| Point | Reason |
| --- | --- |
| — | Raport 2 nie zawiera ustaleń; wszystkie punkty raportu prowadzącego potwierdzone. |

## Decided by the person

- Poczekać na raport 2 przed decyzją (zamiast decydować tylko na podstawie raportu prowadzącego, który powstał w sesji implementującej B20).

## Sources

- `.blt/docs/59da94/review/round-01/audit-lead.md` — lead-1 → D1, lead-2 → D2, lead-3 → D3 (wszystkie potwierdzone sondą lub mutantem).
- `.blt/docs/59da94/review/round-01/audit-2.md` — no findings.
