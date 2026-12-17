# Project Memory

## probes
> Run probes that write in a new temporary dir, never on the project files. After a probe, check git status.

## stale-build
> If the blt-loop test build says a billet::store or billet::commands function is not found but the source has it, the target cache is old (seen after a rebase). Run cargo clean -p blt and build again.

## rust-only
> Write tools and loop logic in Rust. A shell script only when Rust is not possible or makes no sense (for example install.sh).
