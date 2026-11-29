# Decision: B6, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Zgłaszać każdy CRLF w `memory.md`

- Change: uprościć wykrywanie CRLF tak, aby każda para `\r\n` w pliku tworzyła problem `CRLF line endings`, niezależnie od tego, czy występuje w nagłówku, treści lub linii cytatu; nie uruchamiać parsera pamięci po wykryciu CRLF.
- Where: `src/check.rs:789-808`.
- Done when: dla `.blt/memory.md` zawierającego `# Project Memory\n\n## fact\n> value\r\n`, `blt check --json` zwraca problem z podpowiedzią `git add --renormalize .blt` i kodem błędu; `blt remember` zwraca ten sam rodzaj błędu. Test obejmuje mieszane LF/CRLF.

### D2 (P2) Użyć platformowej normalizacji ścieżek w walkerze dokumentów

- Change: zastąpić bezwarunkowe `to_string_lossy().replace('\\', "/")` w walkerze dokumentów funkcją normalizującą zależnie od platformy.
- Where: `src/commands.rs:1716-1763`.
- Done when: Unixowy plik `.blt/docs/<key>/a\\b.md` jest pokazywany przez `blt show` jako `a\\b.md`, a Windowsowe ścieżki w `Documents:` i ostrzeżeniach używają `/`; test Unix i istniejący test Windows pokrywają oba przypadki.

## Rejected points

| Point | Reason |
| --- | --- |
| Brak dodatkowych punktów | W round 02 nie ma innych raportów audytorów. Wszystkie D1, D3, D5, D6, D7 i D9 z poprzedniej decyzji zostały potwierdzone; D2/D4 są objęte D1, a D8 D2. |

## Decided by the person

Osoba potwierdziła, że audytorzy zakończyli pracę. Nie wybrano osobnego cross-check; decyzja korzysta z raportów dostępnych w `crew status B6`.

## Sources

- `blt show B6`.
- `.blt/docs/14cc8f/review/round-02/handoff.md`.
- `.blt/docs/14cc8f/review/round-01/decision.md`.
- `.blt/docs/14cc8f/review/round-02/audit-codex.md`.
