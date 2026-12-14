#!/bin/sh
set -eu

SRC=$(cd "$(dirname "$0")" && pwd)
CLAUDE_SKILL="${CLAUDE_CONFIG_DIR:-$HOME/.claude}/skills/blt-loop"
CODEX_SKILL="$HOME/.agents/skills/blt-loop"
ANTIGRAVITY_CLI_SKILL="$HOME/.gemini/antigravity-cli/skills/blt-loop"
ANTIGRAVITY_CONFIG_SKILL="$HOME/.gemini/config/skills/blt-loop"
BIN_DIR="$HOME/.local/bin"

usage() {
    echo "usage: $0 [--claude | --codex | --agy] [--bin=DIR] [--uninstall]"
    echo "Installs the blt-loop skill for Claude Code, Codex, Devin, and Google Antigravity (all by default)"
    echo "and the blt-loop command in DIR (default ~/.local/bin)."
    exit 1
}

display() {
    case $1 in
        "$HOME"/*) printf '~%s' "${1#"$HOME"}" ;;
        *) printf '%s' "$1" ;;
    esac
}

escape() {
    printf '%s' "$1" | sed 's/[\\|&]/\\&/g'
}

remove_skill() {
    if [ -L "$1" ]; then
        rm "$1"
    elif [ -d "$1" ]; then
        if [ "$(cd "$1" && pwd -P)" = "$(cd "$SRC" && pwd -P)" ]; then
            echo "refusing to remove $1: it is the source checkout"
            exit 1
        fi
        if [ ! -f "$1/bin/loop" ] && [ ! -f "$1/bin/loop.exe" ]; then
            echo "refusing to remove $1: it is not a blt-loop skill"
            exit 1
        fi
        rm -rf "$1"
    fi
}

install_skill() {
    remove_skill "$1"
    mkdir -p "$1/bin" "$1/agents"
    install -m 0755 "$binary" "$1/bin/$name"
    install -m 0644 "$SRC/agents/openai.yaml" "$1/agents/openai.yaml"
    install -m 0644 "$SRC/README.md" "$1/README.md"
    printf '%s\n' "${version:-unknown}" >"$1/VERSION"
    printf '%s\n' "$SRC/install.sh" >"$1/SOURCE"
    sed -e "s|~/.claude/skills/blt-loop|$(escape "$(display "$CLAUDE_SKILL")")|g" \
        -e "s|~/.agents/skills/blt-loop|$(escape "$(display "$CODEX_SKILL")")|g" \
        -e "s|~/.gemini/antigravity-cli/skills/blt-loop|$(escape "$(display "$ANTIGRAVITY_CLI_SKILL")")|g" \
        -e "s|~/.gemini/config/skills/blt-loop|$(escape "$(display "$ANTIGRAVITY_CONFIG_SKILL")")|g" \
        "$SRC/SKILL.md" >"$1/SKILL.md"
    echo "installed blt-loop for $2: $1"
}

ours() {
    [ -L "$1" ] || return 1
    case $(readlink "$1") in
        */skills/blt-loop/bin/loop | */skills/blt-loop/bin/loop.exe) return 0 ;;
    esac
    return 1
}

check_link() {
    link="$BIN_DIR/blt-loop"
    if [ -e "$link" ] || [ -L "$link" ]; then
        ours "$link" && return 0
        echo "refusing to replace $link: it is not a blt-loop link"
        exit 1
    fi
}

link_command() {
    link="$BIN_DIR/blt-loop"
    linked=no
    if ours "$link"; then
        rm "$link"
        linked=yes
    elif [ -e "$link" ] || [ -L "$link" ]; then
        return 0
    fi
    target=
    for dir in "$CLAUDE_SKILL" "$CODEX_SKILL" "$ANTIGRAVITY_CLI_SKILL" "$ANTIGRAVITY_CONFIG_SKILL"; do
        for candidate in "$dir/bin/loop.exe" "$dir/bin/loop"; do
            if [ -f "$candidate" ]; then
                target="$candidate"
                break 2
            fi
        done
    done
    if [ -z "$target" ]; then
        [ "$linked" = yes ] && echo "removed the blt-loop command: $link"
        return 0
    fi
    mkdir -p "$BIN_DIR"
    ln -s "$target" "$link"
    echo "installed the blt-loop command: $link"
    case ":$PATH:" in
        *":$BIN_DIR:"*) ;;
        *) echo "add $BIN_DIR to PATH so that blt-loop runs as a command" ;;
    esac
}

claude=yes
codex=yes
antigravity=yes
mode=install
for arg in "$@"; do
    case $arg in
        --claude) codex=no; antigravity=no ;;
        --codex) claude=no; antigravity=no ;;
        --agy|--antigravity) claude=no; codex=no ;;
        --uninstall) mode=uninstall ;;
        --bin=?*) BIN_DIR=${arg#--bin=} ;;
        *) usage ;;
    esac
done
[ "$claude" = no ] && [ "$codex" = no ] && [ "$antigravity" = no ] && usage

if [ "$mode" = uninstall ]; then
    [ "$claude" = yes ] && remove_skill "$CLAUDE_SKILL" && echo "removed blt-loop for Claude Code: $CLAUDE_SKILL"
    [ "$codex" = yes ] && remove_skill "$CODEX_SKILL" && echo "removed blt-loop for Codex and Devin: $CODEX_SKILL"
    if [ "$antigravity" = yes ]; then
        remove_skill "$ANTIGRAVITY_CLI_SKILL"
        echo "removed blt-loop for Google Antigravity CLI: $ANTIGRAVITY_CLI_SKILL"
        remove_skill "$ANTIGRAVITY_CONFIG_SKILL"
        echo "removed blt-loop for Antigravity 2.0: $ANTIGRAVITY_CONFIG_SKILL"
    fi
    link_command
    exit 0
fi

missing=
for tool in blt git; do
    command -v "$tool" >/dev/null 2>&1 || missing="$missing $tool"
done
if [ -n "$missing" ]; then
    echo "blt-loop needs on PATH:$missing"
    for tool in $missing; do
        case $tool in
            blt) echo "  blt: brew install entropylogix/tap/blt, or see https://github.com/EntropyLogix/Billet#install" ;;
            git) echo "  git: install it with your system's package manager" ;;
        esac
    done
    exit 1
fi

check_link
version=
if [ -f "$SRC/VERSION" ]; then
    version=$(cat "$SRC/VERSION")
elif [ -f "$SRC/../Cargo.toml" ]; then
    version=$(tr -d '\r' <"$SRC/../Cargo.toml" | sed -n 's/^version = "\(.*\)"$/\1/p' | head -n 1)
fi
binary=
name=loop
if [ -f "$SRC/bin/loop.exe" ]; then
    binary="$SRC/bin/loop.exe"
    name=loop.exe
elif [ -f "$SRC/bin/loop" ]; then
    binary="$SRC/bin/loop"
elif [ -f "$SRC/../Cargo.toml" ]; then
    blt_path=$(command -v blt)
    sibling=$(dirname "$blt_path")/blt-loop
    if [ -x "$sibling.exe" ]; then
        binary="$sibling.exe"
        name=loop.exe
    elif [ -x "$sibling" ]; then
        binary="$sibling"
    fi
    matched=no
    if [ -n "$binary" ] && [ -n "$version" ] \
        && blt_version=$("$blt_path" --version 2>/dev/null) \
        && loop_version=$(BLT_LOOP_INTERNAL=1 "$binary" --version 2>/dev/null) \
        && [ "$blt_version" = "blt $version" ] \
        && [ "$loop_version" = "blt-loop $version" ]; then
        matched=yes
    fi
    if [ "$matched" != yes ]; then
        echo "blt-loop: the blt-loop next to $blt_path is missing or has another version"
        echo "install it first: cargo install --path . --locked"
        exit 1
    fi
fi
if [ -z "$binary" ]; then
    echo "blt-loop: $SRC has no bin/loop or bin/loop.exe to install"
    exit 1
fi
[ "$claude" = yes ] && install_skill "$CLAUDE_SKILL" "Claude Code"
[ "$codex" = yes ] && install_skill "$CODEX_SKILL" "Codex and Devin"
if [ "$antigravity" = yes ]; then
    install_skill "$ANTIGRAVITY_CLI_SKILL" "Google Antigravity CLI"
    install_skill "$ANTIGRAVITY_CONFIG_SKILL" "Antigravity 2.0"
fi
link_command
echo "start a role in a new session: /blt-loop ... (Claude Code or agy), \$blt-loop ... (Codex), or /agents:blt-loop ... (Devin)"
command -v gh >/dev/null 2>&1 ||
    echo "blt-loop contribute and receive need gh: see https://cli.github.com, then run gh auth login"
