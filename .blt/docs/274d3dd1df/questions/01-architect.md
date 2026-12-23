# Pytania architekta: B268

Projekt architektury jest w `.blt/docs/274d3dd1df/architecture.md` (D1–D12). Trzy decyzje czekają na Ciebie; przy każdej moja rekomendacja.

## Question

Adamie, potrzebuję trzech decyzji do B268 (kanał nawigatorów). Jeśli zgadzasz się ze wszystkimi rekomendacjami, wystarczy „tak”.

1. **Wiadomość osoby z terminala a własny nawigator (D7).** Gdy piszesz `blt-loop navigate say TEKST` w terminalu projektu A, wiadomość trafia do plików piszącego A (podpis `person`).
   - a) (rekomendacja) Nawigator projektu A też widzi ją jako nieprzeczytaną — piszesz do wszystkich nawigatorów, także do swojego.
   - b) Widzą ją tylko nawigatorzy innych projektów.
   Przy okazji: `say` z terminala nie wymaga `--allow` także przy `talk ask` (to Ty jesteś osobą). Zgoda?

2. **Rozróżnianie piszących o tej samej nazwie projektu (D6).**
   - a) (rekomendacja) Zwykle sama nazwa projektu; gdy dwa piszące mają tę samą nazwę: `Billet on laptop`; gdy także maszyna ta sama (dwa checkouty o tej samej nazwie katalogu): `Billet on laptop #a1b2c3` (6 znaków ID).
   - b) Inna forma — podaj jaką.

3. **Start, gdy kanał nie jest ustawiony (D9).**
   - a) (rekomendacja) Start i load piszą linię `Channel: not set; ask the person (blt-loop navigate channel DIR or blt-loop navigate channel --no; other projects: ...)`, tak jak dziś dla shared notes. Nawigator zapyta Cię raz, potem `--no` ją wycisza.
   - b) Bez tej linii; kanał ustawiasz sam, gdy chcesz.

## Answer

Agreed with Adam:

1. D7: (a). A message from the terminal is also not read for the navigator of that project. No `--allow` is needed there, also with `talk ask`.
2. D6: other form. Usually `Billet`. Two writers with the same project name: `Billet (Mac)`, the machine name in brackets. Still the same: `Billet (Mac, a1b)`, with a short part that tells them apart.
3. D9: show the line only when another project in the loop file uses a channel, or when this project has shared notes set. Otherwise start and load print nothing about it. `--no` turns it off.
4. D2 changes: the random ID belongs to the machine, not to the checkout: a short label and three random characters (for example `linux-k4p`), made once, one for all projects of the machine, kept in one file under `STATE/blt-loop/` (`~/.local/state/blt-loop/`; not in `~/.config`, since people copy that between machines). A writer is this machine ID and the checkout; choose the file name so that two checkouts of the same name on one machine differ. blt-loop does not change the ID when the machine gets a new name; if the person removes the file, a new ID is made and the old writer stays in the list.
5. No code checks if a file is in Git, warns about it or guards it: not for the ID, not for the channel. Where the files go is the person's choice. Say so in the contract.

Why 4: later the same machine ID numbers decisions and threads (`linux-k4p.12`), for two navigators of one project that write at the same time on two machines. Only the channel is in this issue.

The rest of the plan is good; keep it that small. B283 is closed now: `main` has the local loop file `.blt/loop.json`; the channel settings stay in the person's loop file, as `shared` and `talk`. Now rewrite the contract and finish.
