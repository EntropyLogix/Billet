# Project Memory

## probes
> A probe that writes (a test registry, git, files) runs only under the project's tmp/, in a new directory. The script stops at the first failed step (set -eu) and checks that the directory exists. For blt, also set BLT_DIR to the test registry. After the probe, check git status of the main checkout; a change you did not make is a stop: say it in your report.
