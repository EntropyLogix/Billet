#!/bin/sh
set -eu

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    echo "usage: packaging/check-release.sh VERSION [TAG]" >&2
    exit 2
fi

version=$1
tag=${2-}
root=${BLT_RELEASE_ROOT:-.}

package_version=$(tr -d '\r' < "$root/Cargo.toml" | sed -n 's/^version = "\(.*\)"$/\1/p' | head -n 1)
[ "$package_version" = "$version" ] || {
    echo "release check: Cargo.toml has version $package_version, expected $version" >&2
    exit 1
}

lock_version=$(tr -d '\r' < "$root/Cargo.lock" | awk '
/^\[\[package\]\]$/{in_billet=0}
/^name = "billet"$/{in_billet=1; next}
in_billet && /^version = /{gsub(/"/, "", $3); print $3; exit}
')
[ "$lock_version" = "$version" ] || {
    echo "release check: Cargo.lock has version $lock_version, expected $version" >&2
    exit 1
}

tr -d '\r' < "$root/README.md" | grep -F "cargo install --locked --git https://github.com/EntropyLogix/Billet --tag v$version" >/dev/null || {
    echo "release check: README.md has no source install reference for v$version" >&2
    exit 1
}

if [ -n "$tag" ] && [ "$tag" != "v$version" ]; then
    echo "release check: tag $tag does not match v$version" >&2
    exit 1
fi

echo "release check: $version"
