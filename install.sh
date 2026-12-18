#!/bin/sh
set -eu

usage() {
    cat <<'EOF'
Installs blt, the Billet command, from a GitHub release.

Usage: install.sh [--version X.Y.Z] [--dir DIR] [--alias NAME] [--no-loop]

  --version X.Y.Z   install that release instead of the latest one
  --dir DIR         install into DIR instead of ~/.local/bin
  --alias NAME      install the blt-loop skill also as NAME (for example bl)
  --no-loop         install only blt, not blt-loop

By default it also installs blt-loop: the skill for your agents, and the
blt-loop command in DIR. It needs git. The receive command also
needs gh, logged in.

BLT_RELEASES_URL replaces https://github.com/EntropyLogix/Billet/releases,
for example to install from a mirror.
EOF
}

fail() {
    echo "install.sh: $1" >&2
    exit 1
}

saved_bin=no
saved_bash=no
saved_fish=no
saved_loop=no
rollback_pending=no
bash_file="$HOME/.local/share/bash-completion/completions/blt"
fish_file="$HOME/.config/fish/completions/blt.fish"
share="$HOME/.local/share/blt"

track_dir() {
    if [ "$alias_given" = yes ]; then
        current=$1
        while [ "$current" != "/" ] && [ "$current" != "." ] \
            && [ ! -e "$current" ] && [ ! -L "$current" ]; do
            printf '%s\n' "$current" >>"$created"
            parent=$(dirname "$current")
            [ "$parent" != "$current" ] || break
            current=$parent
        done
    fi
    mkdir -p "$1"
}

backup_path() {
    if [ "$alias_given" != yes ]; then
        return 1
    fi
    if [ -e "$1" ] || [ -L "$1" ]; then
        mkdir -p "$backup_dir" || fail "cannot back up $1"
        if [ -L "$1" ]; then
            cp -Pp "$1" "$2" || fail "cannot back up $1"
        elif [ -d "$1" ]; then
            cp -RpP "$1" "$2" || fail "cannot back up $1"
        else
            cp -p "$1" "$2" || fail "cannot back up $1"
        fi
        return 0
    fi
    return 1
}

restore_backup() {
    rm -rf "$2"
    if [ -L "$1" ]; then
        cp -Pp "$1" "$2"
    elif [ -d "$1" ]; then
        cp -RpP "$1" "$2"
    else
        cp -p "$1" "$2"
    fi
}

rollback_release() {
    if [ "$saved_bin" = yes ]; then
        restore_backup "$backup_dir/blt" "$dir/blt"
    else
        rm -rf "$dir/blt"
    fi
    if [ "$saved_bash" = yes ]; then
        restore_backup "$backup_dir/bash" "$bash_file"
    else
        rm -rf "$bash_file"
    fi
    if [ "$saved_fish" = yes ]; then
        restore_backup "$backup_dir/fish" "$fish_file"
    else
        rm -rf "$fish_file"
    fi
    if [ "$saved_loop" = yes ]; then
        restore_backup "$backup_dir/loop" "$share/loop"
    else
        rm -rf "$share/loop"
    fi
    if [ -s "$created" ]; then
        progress=yes
        while [ "$progress" = yes ]; do
            progress=no
            while IFS= read -r path; do
                if [ -d "$path" ] && rmdir "$path" 2>/dev/null; then
                    progress=yes
                fi
            done <"$created"
        done
    fi
}

cleanup() {
    status=$?
    if [ "${rollback_pending:-no}" = yes ] && [ "$status" -ne 0 ]; then
        rollback_release
    fi
    if [ -n "${staged:-}" ]; then
        rm -f "$staged"
    fi
    rm -rf "${work:-}"
}

releases=${BLT_RELEASES_URL:-https://github.com/EntropyLogix/Billet/releases}
version=
dir="$HOME/.local/bin"
dir_given=no
alias_name=
alias_given=no
loop=yes
while [ $# -gt 0 ]; do
    case $1 in
        --version)
            [ $# -ge 2 ] || fail "--version needs a value"
            version=${2#v}
            shift 2
            ;;
        --dir)
            [ $# -ge 2 ] || fail "--dir needs a value"
            dir=$2
            dir_given=yes
            shift 2
            ;;
        --alias)
            [ $# -ge 2 ] || fail "--alias needs a value"
            alias_name=$2
            alias_given=yes
            shift 2
            ;;
        --alias=*)
            alias_name=${1#--alias=}
            alias_given=yes
            shift
            ;;
        --no-loop)
            loop=no
            shift
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *)
            usage >&2
            exit 2
            ;;
    esac
done
if [ "$alias_given" = yes ] && [ "$loop" = no ]; then
    fail "--alias cannot be used with --no-loop"
fi

for tool in curl tar; do
    command -v "$tool" >/dev/null 2>&1 || fail "$tool is required but not installed"
done
if command -v sha256sum >/dev/null 2>&1; then
    digest() { sha256sum "$1" | cut -d ' ' -f 1; }
elif command -v shasum >/dev/null 2>&1; then
    digest() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
else
    fail "sha256sum or shasum is required but not installed"
fi

case "$(uname -s) $(uname -m)" in
    "Darwin arm64") target=aarch64-apple-darwin ;;
    "Darwin x86_64") target=x86_64-apple-darwin ;;
    "Linux x86_64" | "Linux amd64") target=x86_64-unknown-linux-musl ;;
    "Linux aarch64" | "Linux arm64") target=aarch64-unknown-linux-musl ;;
    *) fail "no release for $(uname -s) $(uname -m); build from source with cargo install" ;;
esac

if [ -z "$version" ]; then
    latest=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$releases/latest") ||
        fail "cannot find the latest release at $releases"
    version=${latest##*/v}
    [ "$version" != "$latest" ] || fail "cannot find the latest release at $releases"
fi

archive="blt-$version-$target.tar.gz"
work=$(mktemp -d)
backup_dir="$work/backup"
created="$work/created-dirs"
: >"$created"
trap cleanup EXIT

curl -fsSL -o "$work/SHA256SUMS" "$releases/download/v$version/SHA256SUMS" ||
    fail "cannot download SHA256SUMS for $version"
curl -fsSL -o "$work/$archive" "$releases/download/v$version/$archive" ||
    fail "cannot download $archive"
expected=$(awk -v file="$archive" '$2 == file { print $1 }' "$work/SHA256SUMS")
[ -n "$expected" ] || fail "SHA256SUMS has no entry for $archive"
[ "$(digest "$work/$archive")" = "$expected" ] || fail "checksum mismatch for $archive; nothing installed"

tar -C "$work" -xzf "$work/$archive"
binary="$work/blt-$version-$target/blt"
[ -f "$binary" ] || fail "$archive does not contain blt"
if [ "$alias_given" = yes ]; then
    loop_binary="$work/blt-$version-$target/loop/bin/loop"
    [ -f "$loop_binary" ] || fail "$archive has no loop/bin/loop to check alias \"$alias_name\""
    BLT_LOOP_INTERNAL=1 "$loop_binary" __skill check \
        "--home=$HOME" \
        "--claude-config-dir=${CLAUDE_CONFIG_DIR:-}" \
        "--pi-agent-dir=${PI_CODING_AGENT_DIR:-}" \
        --agents=claude,codex,agy,opencode,pi \
        "--alias=$alias_name" \
        "--next=$0 --alias NAME" || exit 1
fi
"$binary" completion bash >"$work/blt.bash" || fail "cannot generate the bash completion script"
"$binary" completion fish >"$work/blt.fish" || fail "cannot generate the fish completion script"

if backup_path "$dir/blt" "$backup_dir/blt"; then saved_bin=yes; fi
if backup_path "$bash_file" "$backup_dir/bash"; then saved_bash=yes; fi
if backup_path "$fish_file" "$backup_dir/fish"; then saved_fish=yes; fi
if backup_path "$share/loop" "$backup_dir/loop"; then saved_loop=yes; fi
if [ "$alias_given" = yes ]; then rollback_pending=yes; fi
track_dir "$dir"
cp "$binary" "$dir/.blt.$$"
chmod 755 "$dir/.blt.$$"
mv "$dir/.blt.$$" "$dir/blt"
echo "installed blt $version to $dir/blt"

place() {
    staged="$(dirname "$2")/.blt-completion.$$"
    track_dir "$(dirname "$2")"
    cp "$1" "$staged"
    chmod 644 "$staged"
    if [ -L "$2" ]; then
        rm -f "$2"
    fi
    mv "$staged" "$2"
    echo "installed $3 completion to $2"
}
place "$work/blt.bash" "$bash_file" bash
place "$work/blt.fish" "$fish_file" fish
case ":$PATH:" in
    *":$dir:"*) ;;
    *) echo "add $dir to PATH to run blt" ;;
esac

[ "$loop" = yes ] || {
    rollback_pending=no
    exit 0
}
if [ ! -f "$work/blt-$version-$target/loop/install.sh" ]; then
    rollback_pending=no
    echo "blt $version has no blt-loop; install blt-loop from a newer release or from a clone"
    exit 0
fi
track_dir "$share"
rm -rf "$share/.loop.$$"
cp -R "$work/blt-$version-$target/loop" "$share/.loop.$$"
rm -rf "$share/loop"
mv "$share/.loop.$$" "$share/loop"
if [ "$alias_given" = yes ]; then
    BLT_INSTALLED="$dir/blt" PATH="$dir:$PATH" "$share/loop/install.sh" "--bin=$dir" "--alias=$alias_name" || loop_failed=yes
else
    BLT_INSTALLED="$dir/blt" PATH="$dir:$PATH" "$share/loop/install.sh" "--bin=$dir" || loop_failed=yes
fi
if [ "${loop_failed:-no}" = yes ]; then
    if [ "$alias_given" = yes ]; then
        rollback_pending=no
        rollback_release
    fi
    next='Next: ~/.local/share/blt/loop/install.sh'
    if [ "$dir_given" = yes ]; then
        quoted=$(printf '%s' "$dir" | sed "s/'/'\\\\''/g")
        next="$next --bin='$quoted'"
    fi
    if [ "$alias_given" = yes ]; then
        next="$next --alias='$alias_name'"
    fi
    echo "$next"
    if [ "$alias_given" = yes ]; then exit 1; fi
fi
rollback_pending=no
exit 0
