# Decision: B22, round 01

## Verdict

changes needed | accepted

## Changes

### D1 (P?) Title

- Change:
- Where:
- Done when:

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

## Sources
# Decision: B22, round 01

## Verdict

changes needed

## Changes

- **D1** — Dodaj automatyczną kontrolę metadanych wydania. Kontrola ma wykrywać rozbieżność taga instalacji ze źródeł w `README.md` oraz brak lub usunięcie kroku sprawdzającego zgodność taga z wersją pakietu w `.github/workflows/release.yml`. Kryterium akceptacji: mutant zmieniający `README.md:103` z `v1.2.0` na `v1.1.0` i mutant usuwający workflowowy krok sprawdzający tag nie mogą przejść kontroli.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Brak odrzuconych punktów. |

## Decided by the person

- **lead-2 i lead-3** — osoba zdecydowała, że należy wymagać testu lub skryptu chroniącego README i workflow przed opisanymi mutantami.
- **lead-1** — osoba potwierdziła wykonanie taga `v1.2.0` i `blt release 1.2.0` po akceptacji zmian. Rekomendacja audytu: wykonać oba polecenia przed zamknięciem B22.

## Sources

- `blt show B22`
- `.blt/docs/50581f/review/round-01/handoff.md`
- `.blt/docs/50581f/review/round-01/audit-lead.md`
- `Cargo.toml:3`
- `Cargo.lock:7`
- `README.md:103`
- `.github/workflows/release.yml:18-25`
