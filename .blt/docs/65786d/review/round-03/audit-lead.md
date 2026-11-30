# Audit: B19, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-crew audit B19` reported `Code: WARNING: CHANGED since the handoff.`
(handoff `diff b20afc04edca untracked 276efa290c03`, now `diff 1420436c0c42
untracked e69de29bb2d1`, same HEAD `85142e9`). Crew computes the fingerprint
in the main checkout `/config/workspace/Billet`. The B19 code is not there: it
lives uncommitted in the linked worktree `/config/workspace/Billet-b19`
(branch `b19-shell-completion`, HEAD `85142e9`). The main checkout's diff now
holds other issues' work in progress (for example `redirection` and
`store::refuse_init_in_worktree` in `src/commands.rs`, 285 new lines in
`src/store.rs`, the B23 worktree-registry change), so the mismatch comes
from concurrent work on other issues. `git -C /config/workspace/Billet diff
-- install.sh src tests README.md SPEC.md | grep -ic complet` prints `0`.

I audited the worktree as it is now. Its `git status --short` lists exactly
README.md, SPEC.md, install.sh, src/commands.rs, src/lib.rs, tests/cli.rs and
the new src/completion.rs. Modification times (UTC): `tests/cli.rs` 07:46:50
and `src/completion.rs` 07:48:35, the rest 07:29-07:33. The 07:48 time on
`src/completion.rs` matches the handoff's report of applying and restoring
mutants with `sed`. The line numbers the round-02 audit cited
(`src/completion.rs:152-155`, `:162`) still point at the same code.

## Findings

### lead-1 (P1) The fish probe fails once fish is installed, so the test gate is broken

- Where: `tests/cli.rs:7914` (the `echo '['(string join ' ' (complete --do-complete '{line}' | ...))']'` line in `fish_completion_script_completes_in_fish`); the assertion fails at `tests/cli.rs:7842`.
- Problem: During this audit the person installed zsh 5.9 (`/usr/bin/zsh`) and fish 3.7.0 (`/usr/bin/fish`). The zsh probe passes. The fish probe fails: `assertion left == right failed: fish: [[...commands...], ["B1", "B1.1", "B2"], ["add", "rm"]]`, `left: 3`, `right: 4`. The cause is in the probe, not in the fish script. In fish, `'['(...)']'` is a cartesian product, so when the inner command substitution yields no elements, the whole argument expands to nothing. `echo` then prints an empty line instead of `[]`, and `bracketed_results` drops it. That happens for `blt note B1 `, which correctly completes to nothing. The full suite fails with fish installed: `cargo test --locked` → `54 passed; 1 failed`, exit 101.
- Reproduce: In a registry with B1 and B2, with the worktree's `blt` first on PATH: `fish --no-config -c "blt completion fish | source; echo A:'['(string join ' ' (complete --do-complete 'blt note B1 '))']'"` prints an empty line (even `A:` disappears). `set r (complete --do-complete 'blt note B1 '); count $r` → `0`. The same line for `blt show ` prints `[B1 B2]`. Then run `cargo test --locked --test cli -- --nocapture zsh_completion fish_completion` → `fish_completion_script_completes_in_fish ... FAILED`.
- Expected: The fish probe emits one bracketed line per completed line, including `[]` for an empty result. `cargo test --locked` passes with zsh and fish installed. In a scratch copy, I replaced the line with a form that keeps the brackets for an empty list. The probe then passed unmutated and failed C18 (`tests/cli.rs:7843`). So the round-02 D2 criterion is reachable once the probe is fixed.

### lead-2 (P3) Option completion after `--` is not protected

- Where: `src/completion.rs:194` (`if !literal && current.starts_with('-')`); `tests/cli.rs:7572-7652` (`completion_offers_ids_only_for_id_arguments`).
- Problem: The parser treats every word after `--` as a positional (`blt add --dep B1 -- Three` creates an issue titled `Three` with `depends_on: [B1]`). The engine follows this and offers no options after `--`. Mutant C13 drops the `!literal` condition. It then offers options after `--`, and every test still passes.
- Reproduce: In a registry with B1 and B2, the unmutated `blt __complete 2 show -- -` prints nothing. With C13 it prints `--json`, `--help`, `-h`. With C13 applied, `cargo test --locked` → exit 0.
- Expected: An engine case where the current word starts with `-` after `--`, for example `show -- -` and `add -- -` give nothing. C13 must fail it.

### lead-3 (P2) The B19 branch is not integrated

- Where: worktree `/config/workspace/Billet-b19`, branch `b19-shell-completion`; main checkout `/config/workspace/Billet`.
- Problem: D4 also asks to integrate the branch (commit, `git rebase main`, `git merge --ff-only`). The work is still uncommitted on `85142e9`. AGENTS.md allows a commit only when a person asks for it, and nobody has. The main checkout also has uncommitted changes from other issues in `README.md`, `SPEC.md`, `src/commands.rs` and `tests/cli.rs`, the same files the B19 branch changes. As long as they stay uncommitted, git refuses the ff-merge.
- Reproduce: `git -C /config/workspace/Billet-b19 status --short` lists the uncommitted B19 files. `git -C /config/workspace/Billet status --short` lists `M README.md`, `M SPEC.md`, `M src/commands.rs`, `M tests/cli.rs`.
- Expected: A person allows the commit on `b19-shell-completion` and decides when the other issues' changes in the main checkout are committed, so that the ff-merge can go through. The person decided this during the audit: commit and `git rebase main` in round 04, with the ff-merge done later, once the main checkout is clean.

## Verified claims

Gates, all run by me in `/config/workspace/Billet-b19`: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `sh -n install.sh` exit 0. `cargo test --locked`: exit 0 (`11 passed`, `55 passed`) before zsh and fish were installed. After the install it exits 101 (`54 passed; 1 failed`, lead-1).

Previous decision:

- D1: done. The cases `add --dep B1 B2 ""` and `add Title --dep B1 B2 B1.1 ""` are at `tests/cli.rs:7580-7584`, compared at `:7616`. The option assertion for `add Title --dep B1 B2 -` is at `:7627-7634`. C09 (`Arity::Many if values == 0 =>`) is killed by `completion_offers_ids_only_for_id_arguments`.
- D3: done. The cases `dep -- add ""` and `show -- B1 ""` are at `tests/cli.rs:7613-7614`. C12 (no `taken += 1;` after `--`) is killed by the same test.
- D2: tests exist (`tests/cli.rs:7839`, `:7859`, `:7904`). With zsh and fish installed, the zsh probe passes and kills C17. The fish probe fails unmutated (lead-1).
- D4 cleanup: done. The main checkout's diff of `install.sh src tests README.md SPEC.md` has no `complet` line, and `git diff --stat -- install.sh` is empty. I cannot check byte-for-byte that the other issues' hunks are unchanged, because there is no pre-edit copy. Integration: not done (lead-3).

Contract mutants. I ran them in a scratch copy of the worktree with the full `cargo test --locked`, then restored and checked the copy with `diff -r`/`cmp`:

| Mutant | Contract point | Result |
| --- | --- | --- |
| C01 `mcp` dropped from command names | command names | killed (engine table, bash, pwsh) |
| C02 `--help`/`-h` dropped | options per command | killed |
| C03 enum values without `all` | `--status` values | killed |
| C04 no IDs | IDs | killed |
| C05 no IDs for `TextList(Id)` | IDs for `--dep` | killed |
| C06 IDs for every text argument | IDs only at ID arguments | killed |
| C07 closed issues hidden | IDs from the registry | killed |
| C08 registry from the parent directory | registry of the current project | killed |
| C09 `--dep` takes one value | IDs for `--dep` (D1) | killed |
| C10 no options after `--dep` values | options per command (D1) | killed |
| C11 drop `word != "--"` from the `Arity::Many` guard | `--dep` ends at `--` | survived, equivalent: `is_option("--")` is already true, and the probe output is identical |
| C12 words after `--` not counted | positionals (D3) | killed |
| C13 options offered after `--` | options per command | survived (lead-2) |
| C14 `--help` does not stop completion | options per command | killed |
| C15 leading `--json` not skipped | command names | killed |
| C16 no prefix filter | candidates | killed |
| C17 zsh `compadd candidates` | zsh script (D2) | survived while zsh was absent; with zsh 5.9 installed, killed by `zsh_completion_script_completes_in_zsh` (`tests/cli.rs:7843`) |
| C18 fish keeps the `blt` token | fish script (D2) | survived while fish was absent; with fish 3.7.0 the unmutated probe already fails (lead-1); with the probe line fixed in a scratch copy, killed (`tests/cli.rs:7843`) |
| C19 zsh index off by one | zsh script | killed (text check only) |
| C20 bash index off by one | bash script | killed (text and bash probe) |
| C21 PowerShell counts the current word | PowerShell script | killed (pwsh probe) |
| C22 zsh gets the bash script | script per shell | killed |
| C23 installer: wrong fish path | installer | killed |
| C24 installer: bash file holds the fish script | installer | killed |
| C25 installer appends to `~/.bashrc` | no startup file edits | killed |
| C26 installer skips the bash file | installer | killed |
| C27 README without the PowerShell line | README | killed |
| C28 README without the zsh line | README | killed |
| C29 `completion` help details line removed | not a B19 contract point (B18 help text) | survived; no finding |

Other probes, run with the worktree build: `blt add --dep B1 -- Three` creates `Three` with `depends_on: [B1]`; `blt __complete 4 add --dep B1 -- ""` prints nothing (the title slot); `blt __complete 2 show -- ""` prints `B1 B2`.

## Not verified

- Interactive zsh behaviour. The zsh probe stubs `compdef` and `compadd`, so it does not show real `compinit` registration or the `#compdef` fpath use carried over from round 02. To confirm: complete `blt ` in an interactive zsh after `source <(blt completion zsh)`.
- The handoff gives the probe command as `cargo test --locked --test cli zsh_completion fish_completion`. Cargo rejects that (`unexpected argument 'fish_completion'`). The working form is `cargo test --locked --test cli -- zsh_completion fish_completion`. This is a documentation slip in the handoff, not in the code.
- The handoff's claim that the engine, scripts, installer, README and SPEC are byte-for-byte unchanged since round 02. Modification times and cited line numbers agree with it, but there is no round-02 snapshot to compare against.
