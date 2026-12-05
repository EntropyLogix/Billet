## Question

B94 (Install blt-loop with the blt installers). The draft is in
`.blt/docs/0954eb/architecture.md`. Please decide these four points. You may
answer "all as recommended".

1. Windows (point 4 of the issue). blt-loop is POSIX shell; Git Bash has no
   `jq` by default, MSYS `ln -s` makes a copy (the `blt-loop` link breaks),
   and `irm … | iex` cannot pass a parameter.
   - A (recommended): no `-WithLoop`. `install.ps1` prints
     `blt-loop needs Git Bash or WSL; see https://github.com/EntropyLogix/Billet/blob/main/loop/README.md#install`.
     The `.zip` archives still have `loop/`.
   - B: `-WithLoop` runs `loop/install.sh` with the `sh.exe` of Git Bash.
     Not tested on Windows; the link problem stays.

2. Where `install.sh --with-loop` puts the `blt-loop` command, and the
   failure case.
   - A (recommended): in the `--dir` directory (default `~/.local/bin`),
     next to `blt`. If `loop/install.sh` fails (no `jq` or `git`), `blt`
     stays installed and `install.sh` exits 1.
   - B: like A, but check `jq` and `git` before the download, so that
     nothing is installed when they are missing.

3. Hint line without `--with-loop`:
   `to install the blt-loop skill as well, run this installer again with --with-loop`.
   It is printed on every successful run. Accept, or give your text.

4. Copy of `loop/` after `install.sh --with-loop`.
   - A (recommended): no copy is kept. To uninstall the skill or to pick
     agents, use `loop/install.sh` from a clone or from Homebrew.
   - B: keep a copy in `~/.local/share/blt/loop/`, so the person can run
     `~/.local/share/blt/loop/install.sh --uninstall` later.

## Answer

powinno byc tak samo jakby user zainstalowal recznie i tak btw - teraz w opisie na stronie mamy - git clone https://github.com/EntropyLogix/Billet
Billet/loop/install.sh; pytanie jak to podpiac pod brew itd - zeby jednak sie zawsze ladowalo domyslnie, bo mysle, ze to jest przewaga tego projektu a ja ukrywamy

## Question

Thank you. I read the answer so: `install.sh` installs blt-loop by default,
and the result is the same as `loop/install.sh` from a clone. This removes
"Out of scope: installing blt-loop by default" from the issue. The updated
draft is in `.blt/docs/0954eb/architecture.md`. Please confirm or change
these points. You may answer "all as recommended".

1. `install.sh` (D2). Recommended: by default it copies `loop/` to
   `~/.local/share/blt/loop/` (the "clone"), runs its `install.sh` for all
   agents, and links `blt-loop` next to `blt` (the `--dir` directory,
   default `~/.local/bin`). `--no-loop` installs only `blt`.

2. Missing `jq` or `git` (D4). Recommended: `blt` is installed, the
   installer says what is missing and the command to run later
   (`~/.local/share/blt/loop/install.sh`), and it exits 0. Other choice:
   exit 1.

3. Homebrew (D6). A formula cannot write to `~/.claude` or `~/.agents`
   (the issue says so; on macOS Homebrew runs `install` and
   `post_install` in a sandbox), so `brew install` alone cannot install
   the skill. Choices:
   - A (recommended for this issue): the formula puts `loop/` in
     `$(brew --prefix)/share/blt/loop/`; `brew install` prints (caveats)
     the one command `$(brew --prefix)/share/blt/loop/install.sh`, and the
     README and site show it next to `brew install`.
   - B: `blt` itself installs the skill, for example in `blt init` or a
     new command, from the files that Homebrew put in `share/blt/loop/`.
     Then the skill comes with no extra command. This changes the `blt`
     binary (now it does not depend on blt-loop), so I would add it as a
     separate proposal, not in B94.

4. Windows (D7). Recommended: no `-WithLoop`; `install.ps1` prints
   `blt-loop needs Git Bash or WSL; see https://github.com/EntropyLogix/Billet/blob/main/loop/README.md#install`.

5. Site and README (D8). Recommended: blt-loop is shown in the main
   install block as a part of Billet (not "Optional" with `git clone`);
   `git clone` stays as one more way.

## Answer

1 - ok, 2 - ok; 3 - A i najlepiej jakby homebrew pisal jak zainstalowac - cos w stylu next w blt; 4 - windows powinien dzialac analogicznie jak pozostale o ile sie da - czyli albo tak samo jak linux, albo jak brew (wypisuje co dale) 5 - tak - i poprawa strony to tez ten ticket
