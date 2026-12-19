#!/bin/sh
set -eu

fail() {
    echo "release: $*" >&2
    exit 1
}

step() {
    echo
    echo "== $*"
}

ask() {
    true 2>/dev/null </dev/tty || fail "no terminal to confirm"
    saved=$(stty -g </dev/tty)
    stty -icanon min 0 time 0 </dev/tty
    cat </dev/tty >/dev/null
    stty "$saved" </dev/tty
    printf '%s [y/N] ' "$1"
    read -r answer </dev/tty || answer=
    [ "$answer" = y ] || [ "$answer" = Y ] || fail "${2:-stopped: $1 not confirmed}"
}

last_run() {
    gh run list --workflow "$1" --event "$2" --commit "$3" \
        --limit 1 --json databaseId --jq '.[0].databaseId // empty'
}

wait_run() {
    workflow=$1
    event=$2
    commit=$3
    old=${4-}
    id=
    tries=0
    while [ -z "$id" ]; do
        id=$(last_run "$workflow" "$event" "$commit")
        [ "$id" != "$old" ] || id=
        if [ -z "$id" ]; then
            tries=$((tries + 1))
            [ "$tries" -le 60 ] || fail "no $workflow run for $commit"
            sleep 5
        fi
    done
    watch_run "$workflow" "$id"
}

failed_jobs='.jobs[] | select(.conclusion != "" and .conclusion != "success" and .conclusion != "skipped" and .conclusion != "neutral") | if (.steps | length) == 0 then "no runner: " + .name else "failed: " + .name end'

watch_run() {
    workflow=$1
    id=$2
    reruns=0
    while ! gh run watch "$id" --exit-status; do
        jobs=$(gh run view "$id" --json jobs --jq "$failed_jobs") ||
            fail "cannot read the jobs of the $workflow run $id"
        [ -n "$jobs" ] || fail "the $workflow run $id failed"
        printf '%s\n' "$jobs" >&2
        if printf '%s\n' "$jobs" | grep -qv '^no runner: '; then
            fail "the $workflow run $id failed"
        fi
        [ "$reruns" -lt 3 ] ||
            fail "the $workflow run $id had no runner after 3 reruns; rerun it with: gh run rerun $id --failed"
        reruns=$((reruns + 1))
        echo "release: no runner for the $workflow run $id; rerun $reruns of 3"
        gh run rerun "$id" --failed || fail "cannot rerun the $workflow run $id"
        tries=0
        while [ "$(gh run view "$id" --json status --jq .status)" = completed ]; do
            tries=$((tries + 1))
            [ "$tries" -le 60 ] || fail "the rerun of the $workflow run $id did not start"
            sleep 5
        done
    done
}

if [ "$#" -ne 1 ]; then
    echo "usage: packaging/release.sh VERSION" >&2
    exit 2
fi
version=$1
tag=v$version
package_target=target/package-check

step "Check"
for tool in git cargo blt gh; do
    command -v "$tool" >/dev/null 2>&1 || fail "$tool is not installed"
done
root=$(git rev-parse --show-toplevel) || fail "not in a git repository"
cd "$root"
branch=$(git symbolic-ref --quiet --short HEAD) || branch=
[ "$branch" = main ] || fail "not on main"
[ -z "$(git status --porcelain)" ] || fail "the tree has changes"
sh packaging/check-release.sh "$version" "$tag" || fail "version $version does not match the package"
if git rev-parse --quiet --verify "refs/tags/$tag" >/dev/null; then
    fail "tag $tag exists"
fi
gh auth status >/dev/null 2>&1 || fail "gh is not logged in (gh auth login)"
[ -n "${CARGO_REGISTRY_TOKEN-}" ] || [ -f "${CARGO_HOME:-$HOME/.cargo}/credentials.toml" ] ||
    fail "no crates.io token (cargo login, or set CARGO_REGISTRY_TOKEN)"
git fetch --quiet origin main || fail "cannot fetch origin main"
[ "$(git rev-list --count main..origin/main)" = 0 ] || fail "main is behind origin/main"
status=0
git ls-remote --exit-code --tags origin "refs/tags/$tag" >/dev/null || status=$?
case $status in
0) fail "tag $tag exists on origin" ;;
2) ;;
*) fail "cannot list the tags on origin" ;;
esac

step "Gates"
cargo clean -p blt
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
windows_target=x86_64-pc-windows-msvc
windows_lib=
if command -v rustc >/dev/null 2>&1; then
    windows_lib=$(rustc --print target-libdir --target "$windows_target" 2>/dev/null) || windows_lib=
fi
if [ -n "$windows_lib" ] && [ -d "$windows_lib" ]; then
    cargo clippy --locked --all-targets --target "$windows_target" -- -D warnings
else
    echo "release: Rust target $windows_target is not installed; skip its clippy check"
fi
cargo test --locked
cargo package --locked --target-dir "$package_target"

step "Push main"
ask "Push main to origin?"
git push origin main
commit=$(git rev-parse HEAD)
wait_run ci.yml push "$commit"

step "Trial run of release.yml"
old=$(last_run release.yml workflow_dispatch "$commit")
gh workflow run release.yml --ref main
wait_run release.yml workflow_dispatch "$commit" "$old"

step "Seal and tag"
changed=$(git status --porcelain)
[ -z "$changed" ] || fail "the tree has changes:
$changed"
blt release "$version"
git add .blt
if ! git diff --cached --quiet; then
    git commit -m "Seal release $version"
fi
git tag -a "$tag" -m "Billet $tag"
commit=$(git rev-parse HEAD)

step "Push main and $tag"
ask "Push main and $tag to origin?"
old=$(last_run release.yml push "$commit")
git push --atomic origin main "refs/tags/$tag"
wait_run release.yml push "$commit" "$old"
gh release view "$tag"

step "Publish to crates.io"
ask "Publish $tag to crates.io?" \
    "not published; $tag and its release stay; on $tag, run later: cargo publish --locked --target-dir $package_target"
cargo publish --locked --target-dir "$package_target" ||
    fail "cargo publish failed; $tag and its release stay; on $tag, run again: cargo publish --locked --target-dir $package_target"

ids=$(blt list --release "$version" | awk '{print $1}' | tr '\n' ' ')
echo
echo "Next: blt-loop archive ${ids% }"
