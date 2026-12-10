#!/usr/bin/env bash
set -euo pipefail

BIN_NAME="windscribe-activator"

if [[ -t 1 && -z "${NO_COLOR:-}" ]]; then
    C_RESET=$'\033[0m'
    C_BOLD=$'\033[1m'
    C_BLUE=$'\033[1;34m'
    C_GREEN=$'\033[1;32m'
    C_CYAN=$'\033[1;36m'
    C_YELLOW=$'\033[1;33m'
    C_RED=$'\033[1;31m'
else
    C_RESET='' C_BOLD='' C_BLUE='' C_GREEN='' C_CYAN='' C_YELLOW='' C_RED=''
fi

msg()  { printf '%s::%s %s%s%s\n' "$C_BLUE" "$C_RESET" "$C_BOLD" "$*" "$C_RESET"; }
step() { printf '%s==>%s %s%s%s\n' "$C_GREEN" "$C_RESET" "$C_BOLD" "$*" "$C_RESET"; }
sub()  { printf '  %s->%s %s\n' "$C_CYAN" "$C_RESET" "$*"; }
warn() { printf '%s==> WARNING:%s %s\n' "$C_YELLOW" "$C_RESET" "$*" >&2; }
die()  { printf '%s==> ERROR:%s %s\n' "$C_RED" "$C_RESET" "$*" >&2; exit 1; }

usage() {
    cat <<'EOF'
Usage: uninstall.sh [OPTIONS]

Options:
  --prefix <dir>   Prefix used during tarball installation (default: checks /usr/local and ~/.local)
  --purge          Also remove saved language config (~/.config/WindscribeActivator)
  -h, --help       Show this help message
EOF
}

CUSTOM_PREFIX=""
PURGE=0

while [[ $# -gt 0 ]]; do
    case "$1" in
        --prefix)  [[ $# -ge 2 ]] || die "missing value for --prefix"; CUSTOM_PREFIX="$2"; shift 2 ;;
        --purge)   PURGE=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *)         die "unknown option: $1" ;;
    esac
done

run_priv() {
    if [[ "$EUID" -eq 0 ]]; then
        "$@"
    elif command -v sudo >/dev/null 2>&1; then
        sudo "$@"
    elif command -v doas >/dev/null 2>&1; then
        doas "$@"
    else
        die "root privileges required for '$*'"
    fi
}

remove_prefix_files() {
    local prefix="$1"
    local bin="$prefix/bin/$BIN_NAME"
    local doc_dir="$prefix/share/doc/$BIN_NAME"
    local lic_dir="$prefix/share/licenses/$BIN_NAME"
    local found=0

    for path in "$bin" "$doc_dir" "$lic_dir"; do
        if [[ -e "$path" || -L "$path" ]]; then
            found=1
            sub "Removing $path"
            if [[ -w "$(dirname "$path")" ]]; then
                rm -rf "$path"
            else
                run_priv rm -rf "$path"
            fi
        fi
    done

    return $((1 - found))
}

msg "Uninstalling $BIN_NAME"
REMOVED=0

if [[ -z "$CUSTOM_PREFIX" ]]; then
    if command -v pacman >/dev/null 2>&1 && pacman -Qi "$BIN_NAME" >/dev/null 2>&1; then
        step "Removing pacman package $BIN_NAME"
        run_priv pacman -Rns --noconfirm "$BIN_NAME"
        REMOVED=1
    fi

    if command -v dpkg-query >/dev/null 2>&1 && dpkg-query -W -f='${Status}' "$BIN_NAME" 2>/dev/null | grep -q "install ok installed"; then
        step "Removing Debian package $BIN_NAME"
        if [[ "$PURGE" -eq 1 ]]; then
            run_priv dpkg --purge "$BIN_NAME"
        else
            run_priv dpkg --remove "$BIN_NAME"
        fi
        REMOVED=1
    fi

    for p in "/usr/local" "${HOME}/.local"; do
        if [[ -e "$p/bin/$BIN_NAME" ]]; then
            step "Removing tarball installation from $p"
            remove_prefix_files "$p" && REMOVED=1
        fi
    done
else
    step "Removing installation from $CUSTOM_PREFIX"
    if remove_prefix_files "$CUSTOM_PREFIX"; then
        REMOVED=1
    fi
fi

if [[ "$PURGE" -eq 1 ]]; then
    CFG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/WindscribeActivator"
    if [[ -d "$CFG_DIR" ]]; then
        step "Purging saved configuration"
        sub "Removing $CFG_DIR"
        rm -rf "$CFG_DIR"
        REMOVED=1
    fi
fi

if [[ "$REMOVED" -eq 0 ]]; then
    warn "$BIN_NAME does not appear to be installed"
else
    msg "Uninstall complete"
fi
