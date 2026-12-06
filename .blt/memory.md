# Project Memory

## probes
> A probe that writes: under set -eu, make its dir on its own line, d=$(mktemp -d tmp/probe.XXXXXX), and work only in $d; for blt, set BLT_DIR=$d/.blt. Then run git status: a change you did not make is a stop; report it.
