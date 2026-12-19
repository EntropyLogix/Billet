#!/bin/sh
set -eu

SRC=$(cd "$(dirname "$0")" && pwd)
CLAUDE_SKILLS="${CLAUDE_CONFIG_DIR:-$HOME/.claude}/skills"
CODEX_SKILLS="$HOME/.agents/skills"
ANTIGRAVITY_CLI_SKILLS="$HOME/.gemini/antigravity-cli/skills"
ANTIGRAVITY_CONFIG_SKILLS="$HOME/.gemini/config/skills"
OPENCODE_CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
OPENCODE_SKILLS="$OPENCODE_CONFIG/opencode/skills"
case ${PI_CODING_AGENT_DIR:-} in
    "") PI_AGENT_DIR="$HOME/.pi/agent" ;;
    "~") PI_AGENT_DIR="$HOME" ;;
    "~/"*) PI_AGENT_DIR="$HOME/${PI_CODING_AGENT_DIR#"~/"}" ;;
    /* | [A-Za-z]:[\\/]* | \\\\*) PI_AGENT_DIR="$PI_CODING_AGENT_DIR" ;;
    *) PI_AGENT_DIR="$(pwd)/$PI_CODING_AGENT_DIR" ;;
esac
PI_SKILLS="$PI_AGENT_DIR/skills"
CLAUDE_SKILL="$CLAUDE_SKILLS/blt-loop"
CODEX_SKILL="$CODEX_SKILLS/blt-loop"
ANTIGRAVITY_CLI_SKILL="$ANTIGRAVITY_CLI_SKILLS/blt-loop"
ANTIGRAVITY_CONFIG_SKILL="$ANTIGRAVITY_CONFIG_SKILLS/blt-loop"
OPENCODE_SKILL="$OPENCODE_SKILLS/blt-loop"
PI_SKILL="$PI_SKILLS/blt-loop"
BIN_DIR="$HOME/.local/bin"

usage() {
    echo "usage: $0 [--claude | --codex | --agy | --opencode | --pi] [--bin=DIR] [--alias=NAME | --remove-alias] [--uninstall]"
    echo "Installs the blt-loop skill for Claude Code, Codex, Devin, Google Antigravity, OpenCode, and Pi (all by default)"
    echo "and the blt-loop command in DIR (default ~/.local/bin)."
    echo "With --alias=NAME, installs a second skill NAME that calls blt-loop with the same arguments."
    exit 1
}

display() {
    case $1 in
        "$HOME"/*) printf '~%s' "${1#"$HOME"}" ;;
        *) printf '%s' "$1" ;;
    esac
}

checkout_built() {
    [ -n "${checkout_root:-}" ] || return 1
    reported=$(BLT_LOOP_INTERNAL=1 "$1" __source 2>/dev/null) || return 1
    [ -n "$reported" ] || return 1
    reported=$(cd "$reported" 2>/dev/null && pwd -P) || return 1
    [ "$reported" = "$checkout_root" ]
}

checkout_pair() {
    checkout_root=$(cd "$SRC/.." && pwd -P) || return 1
    pair_binary=
    pair_name=loop
    found_binary=
    more=yes
    rest=$PATH
    while [ "$more" = yes ]; do
        case $rest in
            *:*) dir=${rest%%:*}; rest=${rest#*:} ;;
            *) dir=$rest; more=no ;;
        esac
        [ -n "$dir" ] || dir=.
        candidate=
        candidate_name=loop
        if [ -x "$dir/blt-loop.exe" ]; then
            candidate="$dir/blt-loop.exe"
            candidate_name=loop.exe
        elif [ -x "$dir/blt-loop" ]; then
            candidate="$dir/blt-loop"
        fi
        [ -n "$candidate" ] || continue
        [ -n "$found_binary" ] || found_binary="$candidate"
        [ -n "${version:-}" ] || continue
        blt_candidate=
        if [ -x "$dir/blt.exe" ]; then
            blt_candidate="$dir/blt.exe"
        elif [ -x "$dir/blt" ]; then
            blt_candidate="$dir/blt"
        fi
        [ -n "$blt_candidate" ] || continue
        blt_version=$("$blt_candidate" --version 2>/dev/null) || continue
        [ "$blt_version" = "blt $version" ] || continue
        loop_version=$(BLT_LOOP_INTERNAL=1 "$candidate" --version 2>/dev/null) || continue
        [ "$loop_version" = "blt-loop $version" ] || continue
        if checkout_built "$candidate"; then
            pair_binary="$candidate"
            pair_name="$candidate_name"
            return 0
        fi
    done
    return 1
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
    for dir in "$CLAUDE_SKILL" "$CODEX_SKILL" "$ANTIGRAVITY_CLI_SKILL" "$ANTIGRAVITY_CONFIG_SKILL" "$OPENCODE_SKILL" "$PI_SKILL"; do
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

resolve_binary() {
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
        if ! blt_path=$(command -v blt); then
            echo "blt-loop: blt is not on PATH"
            exit 1
        fi
        if checkout_pair; then
            binary="$pair_binary"
            name="$pair_name"
        else
            if [ -n "${found_binary:-}" ]; then
                echo "blt-loop: $found_binary is missing or has another version or was not built from this checkout"
                echo "Next: run cargo install --path . --locked in this checkout, then put its bin directory before $found_binary on PATH"
            else
                echo "blt-loop: the blt-loop next to $blt_path is missing or has another version"
                echo "Next: run cargo install --path . --locked in this checkout, then put its bin directory first on PATH"
            fi
            exit 1
        fi
    fi
    if [ -z "$binary" ]; then
        echo "blt-loop: $SRC has no bin/loop or bin/loop.exe to install"
        exit 1
    fi
}

installed_loop_binary() {
    for dir in "$CLAUDE_SKILL" "$CODEX_SKILL" "$ANTIGRAVITY_CLI_SKILL" "$ANTIGRAVITY_CONFIG_SKILL" "$OPENCODE_SKILL" "$PI_SKILL"; do
        for candidate in "$dir/bin/loop.exe" "$dir/bin/loop"; do
            if [ -f "$candidate" ]; then
                printf '%s\n' "$candidate"
                return 0
            fi
        done
    done
    return 1
}

remove_skill_without_binary() {
    if [ -L "$1" ]; then
        rm -f "$1"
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
    echo "removed blt-loop for $2: $1"
}

resolve_removal_binary() {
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
    else
        matched=no
        if [ -f "$SRC/../Cargo.toml" ] && checkout_pair; then
            binary="$pair_binary"
            name="$pair_name"
            matched=yes
        fi
        if [ "$matched" != yes ] && installed=$(installed_loop_binary); then
            binary="$installed"
            case $binary in
                *.exe) name=loop.exe ;;
                *) name=loop ;;
            esac
        fi
    fi
    [ -n "$binary" ]
}

claude=yes
codex=yes
antigravity=yes
opencode=yes
pi=yes
mode=install
alias_name=
alias_given=no
remove_alias=no
while [ $# -gt 0 ]; do
    case $1 in
        --claude) codex=no; antigravity=no; opencode=no; pi=no ;;
        --codex) claude=no; antigravity=no; opencode=no; pi=no ;;
        --agy | --antigravity) claude=no; codex=no; opencode=no; pi=no ;;
        --opencode) claude=no; codex=no; antigravity=no; pi=no ;;
        --pi) claude=no; codex=no; antigravity=no; opencode=no ;;
        --uninstall) mode=uninstall ;;
        --remove-alias) remove_alias=yes ;;
        --bin=?*) BIN_DIR=${1#--bin=} ;;
        --alias=*) alias_name=${1#--alias=}; alias_given=yes ;;
        --alias)
            [ $# -ge 2 ] || usage
            alias_name=$2
            alias_given=yes
            shift
            ;;
        *) usage ;;
    esac
    shift
done
[ "$claude" = no ] && [ "$codex" = no ] && [ "$antigravity" = no ] && [ "$opencode" = no ] && [ "$pi" = no ] && usage
if [ "$remove_alias" = yes ] && [ "$alias_given" = yes ]; then
    usage
fi

agents=
[ "$claude" = yes ] && agents=claude
[ "$codex" = yes ] && agents="${agents:+$agents,}codex"
[ "$antigravity" = yes ] && agents="${agents:+$agents,}agy"
[ "$opencode" = yes ] && agents="${agents:+$agents,}opencode"
[ "$pi" = yes ] && agents="${agents:+$agents,}pi"

if [ "$mode" = uninstall ]; then
    if resolve_removal_binary; then
        set -- __skill uninstall "--home=$HOME" "--claude-config-dir=${CLAUDE_CONFIG_DIR:-}" "--xdg-config-home=${XDG_CONFIG_HOME:-}" "--pi-agent-dir=$PI_AGENT_DIR" "--agents=$agents" "--source=$SRC"
        if [ "$alias_given" = yes ]; then
            set -- "$@" "--alias=$alias_name" "--next=$0 --alias NAME"
        fi
        BLT_LOOP_INTERNAL=1 "$binary" "$@"
        link_command
        exit 0
    fi
    if [ "$alias_given" = yes ]; then
        echo "blt-loop: no blt-loop program is available to uninstall"
        exit 1
    fi
    [ "$claude" = yes ] && remove_skill_without_binary "$CLAUDE_SKILL" "Claude Code"
    [ "$codex" = yes ] && remove_skill_without_binary "$CODEX_SKILL" "Codex and Devin"
    if [ "$antigravity" = yes ]; then
        remove_skill_without_binary "$ANTIGRAVITY_CLI_SKILL" "Google Antigravity CLI"
        remove_skill_without_binary "$ANTIGRAVITY_CONFIG_SKILL" "Antigravity 2.0"
    fi
    [ "$opencode" = yes ] && remove_skill_without_binary "$OPENCODE_SKILL" "OpenCode"
    [ "$pi" = yes ] && remove_skill_without_binary "$PI_SKILL" "Pi"
    link_command
    exit 0
fi

if [ "$remove_alias" = yes ]; then
    if ! resolve_removal_binary; then
        echo "blt-loop: no blt-loop program is available to uninstall"
        exit 1
    fi
    set -- __skill remove-alias "--home=$HOME" "--claude-config-dir=${CLAUDE_CONFIG_DIR:-}" "--xdg-config-home=${XDG_CONFIG_HOME:-}" "--pi-agent-dir=$PI_AGENT_DIR" "--agents=$agents"
    BLT_LOOP_INTERNAL=1 "$binary" "$@"
    exit 0
fi

missing=
for tool in blt git; do
    if [ "$tool" = blt ] && [ -n "${BLT_INSTALLED:-}" ] && [ -x "$BLT_INSTALLED" ]; then
        continue
    fi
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
resolve_binary
set -- __skill install \
    "--home=$HOME" \
    "--claude-config-dir=${CLAUDE_CONFIG_DIR:-}" \
    "--xdg-config-home=${XDG_CONFIG_HOME:-}" \
    "--pi-agent-dir=$PI_AGENT_DIR" \
    "--agents=$agents" \
    "--source=$SRC" \
    "--binary=$binary" \
    "--binary-name=$name" \
    "--version=${version:-unknown}" \
    "--source-installer=$SRC/install.sh" \
    "--display-claude=$(display "$CLAUDE_SKILL")" \
    "--display-codex=$(display "$CODEX_SKILL")" \
    "--display-antigravity-cli=$(display "$ANTIGRAVITY_CLI_SKILL")" \
    "--display-antigravity-config=$(display "$ANTIGRAVITY_CONFIG_SKILL")" \
    "--display-opencode=$(display "$OPENCODE_SKILL")" \
    "--display-pi=$(display "$PI_SKILL")" \
    "--bin-dir=$BIN_DIR"
if [ "$alias_given" = yes ]; then
    set -- "$@" "--alias=$alias_name" "--next=$0 --alias NAME"
fi
BLT_LOOP_INTERNAL=1 "$binary" "$@"
echo "start a role in a new session: /blt-loop ... (Claude Code or agy), \$blt-loop ... (Codex), @blt-loop ... (OpenCode), /skill:blt-loop ... (Pi), or /agents:blt-loop ... (Devin)"
command -v gh >/dev/null 2>&1 ||
    echo "blt-loop contribute and receive need gh: see https://cli.github.com, then run gh auth login"
