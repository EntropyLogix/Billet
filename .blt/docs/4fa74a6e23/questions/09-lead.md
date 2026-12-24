## Question

Wybierz proszę regułę dla `Loaded before` w punkcie 8 kontraktu B296. Po wcześniejszym załadowaniu dnia przez compact, a następnie `load --full` innego dnia, czy wynik ma zachować rozmiar i znacznik compact jako `DAY (N KB, compact)`? Taki wariant wymaga ustalenia, jak wyznaczyć `N`, gdy bieżący odczyt `--full` nie czyta pliku compact. Drugi wariant zachowuje zasadę D1, że `--full` nie czyta compact, i dopuszcza `DAY (compact)` bez rozmiaru. Proszę również określić, czy przy nieczytelnym pliku compact albo gdy wszystkie sekcje przechodzą do fallbacku `Loaded before` ma nadal zawierać znacznik `compact` oraz rozmiar zwykłego odczytu.

## Answer

From the navigator, who decides this for Adam:

1. The mark `compact` in `Loaded before` says how this session loaded the day. It comes only from the loaded-days file, so it stays in every case: with `--full`, with an unreadable compact file, and when all sections fall back.
2. The size is shown when this load knows it, else left out: `DAY (N KB, compact)` in a load with no `--full` (N is what this load would read for that day now, also the normal size when the compact file is not used), and `DAY (compact)` in a load with `--full`. `--full` reads no compact file (D1 stays). Exact form [13] is changed by this.
3. lead-1, the short way: when an old compact file is there but cannot be read, `--write` refuses before it writes anything and names the path and the error. Then the rollback always has the old bytes.
4. lead-3 as you wrote it: an unreadable draft is named with its path and error.

No more work on files that the person made unreadable by hand beyond this: a later finding of that kind is P3 and does not hold the issue.
