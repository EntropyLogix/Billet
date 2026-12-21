# Decision: B246, round 01

## Verdict

accepted

## Changes

### D1 Remove the two comments from install.ps1

- Place: `install.ps1`, immediately before the `HttpWebRequest` creation.
- Exact change: delete `# HttpWebRequest is available in Windows PowerShell 5.1 and PowerShell 7.` and `# Disable automatic redirects so both versions expose the tag URL.`
- Proof: `git diff --numstat` reports `0 2 install.ps1`; the current file has no comment lines.

### D2 Preserve install.ps1 behavior

- Place: all non-comment content in `install.ps1`.
- Exact change: no executable line changed.
- Proof: a probe removed the two comment lines from `HEAD:install.ps1` and `cmp` reported the result identical to the worktree file.

### D3 Keep tracked code and scripts free of comment lines

- Place: tracked `*.sh`, `*.ps1`, `.githooks/*`, `*.rs`, and `*.c` files.
- Exact change: no other file changed.
- Proof: the shell and PowerShell scan finds only six shebang lines, and the Rust/C comment-start scan finds no lines.

### D4 Pass the README gates

- Place: the repository gates.
- Exact change: no gate configuration changed.
- Proof: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, and `cargo +1.89 test --locked` all passed.

All contract points above were checked. No contract text changed, and no contract note was listed in the handoff.

## Rejected points

None.

## Sources

- `.blt/docs/8150f3f53a/review/round-01/handoff.md`
- `install.ps1` diff and tracked-file comment scans
- README gate command output
