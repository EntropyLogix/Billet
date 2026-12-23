## Question

`blt-loop audit B268 --gate` odmówił (kod wyjścia 2):

```
blt-loop: round 01 already has the audit report .blt/docs/274d3dd1df/review/round-01/audit-2.md; the gate audit is the first audit of a round.
Next: blt-loop audit B268 (the lead; reports: 2)
```

Plik `.blt/docs/274d3dd1df/review/round-01/audit-2.md` (221 B, pusty szablon) powstał o `2026-12-23 08:56:35 +0100`, przed uruchomieniem polecenia w tej sesji. `blt-loop status B268` pokazuje: `report 2: in progress [by hand]`.

Jak mam postąpić?
- a) Zakończyć sesję gate bez raportu `audit-gate.md` i zostawić rundę 01 z `audit-2.md` (`Next: blt-loop audit B268 (the lead; reports: 2)`).
- b) Usuniesz lub wstrzymasz `audit-2.md` i mam ponownie uruchomić `blt-loop audit B268 --gate`.
- c) Inna decyzja (np. kontynuacja mimo odmowy).
