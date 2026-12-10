#!/usr/bin/env bash
set -euo pipefail

REPO="AhooraZen/windscribe-activator-linux"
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
Usage: install.sh [OPTIONS]

Options:
  --from <path>        Install from a local .deb, .pkg.tar.zst, or .tar.zst file
  --version <tag>      Release tag to fetch from GitHub (default: latest)
  --method <mode>      Package format: auto, pacman, deb, or tarball (default: auto)
  --prefix <dir>       Install prefix for tarball mode (default: /usr/local)
  --skip-verify        Skip SHA-256 verification for downloaded artifacts
  -h, --help           Show this help message
EOF
}

FROM_FILE=""
VERSION=""
METHOD="auto"
PREFIX="/usr/local"
SKIP_VERIFY=0

while [[ $# -gt 0 ]]; do
    case "$1" in
        --from)        [[ $# -ge 2 ]] || die "missing value for --from"; FROM_FILE="$2"; shift 2 ;;
        --version)     [[ $# -ge 2 ]] || die "missing value for --version"; VERSION="$2"; shift 2 ;;
        --method)      [[ $# -ge 2 ]] || die "missing value for --method"; METHOD="$2"; shift 2 ;;
        --prefix)      [[ $# -ge 2 ]] || die "missing value for --prefix"; PREFIX="$2"; METHOD="tarball"; shift 2 ;;
        --skip-verify) SKIP_VERIFY=1; shift ;;
        -h|--help)     usage; exit 0 ;;
        *)             die "unknown option: $1" ;;
    esac
done

case "$METHOD" in
    auto|pacman|deb|tarball) ;;
    *) die "invalid --method '$METHOD' (expected auto, pacman, deb, or tarball)" ;;
esac

detect_arch() {
    case "$(uname -m)" in
        x86_64|amd64)  PAC_ARCH="x86_64";  DEB_ARCH="amd64" ;;
        aarch64|arm64) PAC_ARCH="aarch64"; DEB_ARCH="arm64" ;;
        *) die "unsupported architecture: $(uname -m)" ;;
    esac
}

detect_method() {
    if [[ "$METHOD" != "auto" ]]; then
        return
    fi
    if command -v pacman >/dev/null 2>&1; then
        METHOD="pacman"
    elif command -v dpkg-deb >/dev/null 2>&1 || command -v apt-get >/dev/null 2>&1; then
        METHOD="deb"
    else
        METHOD="tarball"
    fi
}

run_priv() {
    if [[ "$EUID" -eq 0 ]]; then
        "$@"
    elif command -v sudo >/dev/null 2>&1; then
        sudo "$@"
    elif command -v doas >/dev/null 2>&1; then
        doas "$@"
    else
        die "root privileges required for '$*' (or rerun with --prefix ~/.local)"
    fi
}

CLEANUP_DIRS=()
cleanup() {
    local d
    for d in "${CLEANUP_DIRS[@]:-}"; do
        if [[ -n "$d" ]]; then
            rm -rf "$d"
        fi
    done
}
trap cleanup EXIT

install_pkg_file() {
    local file="$1"
    [[ -f "$file" ]] || die "package file not found: $file"
    local abs_file
    abs_file="$(cd "$(dirname "$file")" && pwd)/$(basename "$file")"

    case "$file" in
        *.pkg.tar.zst)
            command -v pacman >/dev/null 2>&1 || die "pacman not found; use --method tarball"
            step "Installing Arch package via pacman"
            sub "$abs_file"
            run_priv pacman -U --noconfirm "$abs_file"
            ;;
        *.deb)
            step "Installing Debian package"
            sub "$abs_file"
            if command -v apt-get >/dev/null 2>&1; then
                run_priv apt-get install -y "$abs_file"
            else
                run_priv dpkg -i "$abs_file"
            fi
            ;;
        *.tar.zst)
            command -v zstd >/dev/null 2>&1 || die "zstd is required to extract $file"
            step "Extracting tarball to $PREFIX"
            sub "$abs_file"
            local stage
            stage="$(mktemp -d)"
            CLEANUP_DIRS+=("$stage")
            tar --zstd -xf "$abs_file" -C "$stage"
            local bin_found
            bin_found="$(find "$stage" -type f -name "$BIN_NAME" | head -n1)"
            [[ -n "$bin_found" ]] || die "binary '$BIN_NAME' not found inside $file"

            local bin_dir="$PREFIX/bin"
            local doc_dir="$PREFIX/share/doc/$BIN_NAME"
            local lic_dir="$PREFIX/share/licenses/$BIN_NAME"
            local pkg_root
            pkg_root="$(dirname "$(dirname "$bin_found")")"

            if [[ -w "$PREFIX" || ( ! -e "$PREFIX" && -w "$(dirname "$PREFIX")" ) ]]; then
                install -Dm755 "$bin_found" "$bin_dir/$BIN_NAME"
                if [[ -f "$pkg_root/README.md" ]]; then
                    install -Dm644 "$pkg_root/README.md" "$doc_dir/README.md"
                fi
                if [[ -f "$pkg_root/LICENSE" ]]; then
                    install -Dm644 "$pkg_root/LICENSE" "$lic_dir/LICENSE"
                fi
            else
                run_priv install -Dm755 "$bin_found" "$bin_dir/$BIN_NAME"
                if [[ -f "$pkg_root/README.md" ]]; then
                    run_priv install -Dm644 "$pkg_root/README.md" "$doc_dir/README.md"
                fi
                if [[ -f "$pkg_root/LICENSE" ]]; then
                    run_priv install -Dm644 "$pkg_root/LICENSE" "$lic_dir/LICENSE"
                fi
            fi
            ;;
        *)
            die "unsupported package format: $file"
            ;;
    esac
}

msg "Installing $BIN_NAME"
detect_arch

if [[ -n "$FROM_FILE" ]]; then
    install_pkg_file "$FROM_FILE"
    msg "Done. Run '$BIN_NAME --help' to get started."
    exit 0
fi

detect_method
sub "Target architecture: $PAC_ARCH ($METHOD)"

SCRIPT_DIR=""
if [[ -n "${BASH_SOURCE[0]:-}" ]]; then
    SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fi
if [[ -n "$SCRIPT_DIR" && -d "$SCRIPT_DIR/dist" ]]; then
    case "$METHOD" in
        pacman)  local_match="$(find "$SCRIPT_DIR/dist" -maxdepth 1 -name "${BIN_NAME}-*-${PAC_ARCH}.pkg.tar.zst" | head -n1)" ;;
        deb)     local_match="$(find "$SCRIPT_DIR/dist" -maxdepth 1 -name "${BIN_NAME}_*_${DEB_ARCH}.deb" | head -n1)" ;;
        tarball) local_match="$(find "$SCRIPT_DIR/dist" -maxdepth 1 -name "${BIN_NAME}-*-linux-${PAC_ARCH}.tar.zst" | head -n1)" ;;
    esac
    if [[ -n "${local_match:-}" ]]; then
        sub "Found local package in dist/"
        install_pkg_file "$local_match"
        msg "Done. Run '$BIN_NAME --help' to get started."
        exit 0
    fi
fi

command -v curl >/dev/null 2>&1 || die "curl is required to download release packages"

TMP_DIR="$(mktemp -d)"
CLEANUP_DIRS+=("$TMP_DIR")

if [[ -z "$VERSION" ]]; then
    step "Resolving latest release tag"
    VERSION="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
        | sed -nE 's/^[[:space:]]*"tag_name":[[:space:]]*"([^"]+)".*/\1/p' | head -n1)"
    [[ -n "$VERSION" ]] || die "failed to resolve latest release from GitHub (pass --version or --from)"
fi
VER_NUM="${VERSION#v}"
sub "Release: $VERSION"

case "$METHOD" in
    pacman)  ASSET="${BIN_NAME}-${VER_NUM}-1-${PAC_ARCH}.pkg.tar.zst" ;;
    deb)     ASSET="${BIN_NAME}_${VER_NUM}_${DEB_ARCH}.deb" ;;
    tarball) ASSET="${BIN_NAME}-${VER_NUM}-linux-${PAC_ARCH}.tar.zst" ;;
esac

BASE_URL="https://github.com/$REPO/releases/download/$VERSION"
step "Downloading $ASSET"
curl -fL --progress-bar "$BASE_URL/$ASSET" -o "$TMP_DIR/$ASSET"

if [[ "$SKIP_VERIFY" -eq 0 ]]; then
    step "Verifying SHA-256 checksum"
    if curl -fsSL "$BASE_URL/SHA256SUMS.txt" -o "$TMP_DIR/SHA256SUMS.txt"; then
        (
            cd "$TMP_DIR"
            grep -F "  $ASSET" SHA256SUMS.txt | sha256sum -c - >/dev/null
        ) || die "checksum verification failed for $ASSET"
        sub "Checksum OK"
    else
        warn "SHA256SUMS.txt unavailable for $VERSION; skipping verification"
    fi
fi

install_pkg_file "$TMP_DIR/$ASSET"
msg "Done. Run '$BIN_NAME --help' to get started."
