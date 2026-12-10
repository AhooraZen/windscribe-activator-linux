#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="${DIST_DIR:-$ROOT_DIR/dist}"

if [[ -t 1 && -z "${NO_COLOR:-}" ]]; then
    C_RESET=$'\033[0m'
    C_BOLD=$'\033[1m'
    C_BLUE=$'\033[1;34m'
    C_GREEN=$'\033[1;32m'
    C_CYAN=$'\033[1;36m'
else
    C_RESET='' C_BOLD='' C_BLUE='' C_GREEN='' C_CYAN=''
fi

msg()  { printf '%s::%s %s%s%s\n' "$C_BLUE" "$C_RESET" "$C_BOLD" "$*" "$C_RESET"; }
step() { printf '%s==>%s %s%s%s\n' "$C_GREEN" "$C_RESET" "$C_BOLD" "$*" "$C_RESET"; }
sub()  { printf '  %s->%s %s\n' "$C_CYAN" "$C_RESET" "$*"; }

VERSION="$(sed -nE 's/^version = "([^"]+)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n1)"
NAME="windscribe-activator"
UNAME_ARCH="$(uname -m)"

case "$UNAME_ARCH" in
    x86_64|amd64)
        PAC_ARCH="x86_64"
        DEB_ARCH="amd64"
        ;;
    aarch64|arm64)
        PAC_ARCH="aarch64"
        DEB_ARCH="arm64"
        ;;
    *)
        printf 'error: unsupported architecture: %s\n' "$UNAME_ARCH" >&2
        exit 1
        ;;
esac

TARGET_BIN="${TARGET_BIN:-}"
if [[ -z "$TARGET_BIN" ]]; then
    step "Building release binary ($NAME $VERSION)"
    cargo build --release --manifest-path "$ROOT_DIR/Cargo.toml"
    TARGET_BIN="$ROOT_DIR/target/release/$NAME"
fi

if [[ ! -x "$TARGET_BIN" ]]; then
    printf 'error: binary not found or not executable: %s\n' "$TARGET_BIN" >&2
    exit 1
fi

WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

rm -rf "$DIST_DIR"
mkdir -p "$DIST_DIR"

BUILD_EPOCH="${SOURCE_DATE_EPOCH:-$(date +%s)}"

# 1. Generic .tar.zst bundle
TAR_STEM="${NAME}-${VERSION}-linux-${PAC_ARCH}"
TAR_STAGE="$WORK_DIR/tar/$TAR_STEM"
step "Packaging $TAR_STEM.tar.zst"
mkdir -p "$TAR_STAGE/bin"
install -m 0755 "$TARGET_BIN" "$TAR_STAGE/bin/$NAME"
install -m 0644 "$ROOT_DIR/LICENSE" "$TAR_STAGE/LICENSE"
install -m 0644 "$ROOT_DIR/README.md" "$TAR_STAGE/README.md"
install -m 0755 "$ROOT_DIR/uninstall.sh" "$TAR_STAGE/uninstall.sh"
LC_ALL=C tar -C "$WORK_DIR/tar" --sort=name --owner=0 --group=0 --numeric-owner \
    --mtime="@${BUILD_EPOCH}" -cf - "$TAR_STEM" \
    | zstd -q -19 -T0 -o "$DIST_DIR/${TAR_STEM}.tar.zst"
sub "$DIST_DIR/${TAR_STEM}.tar.zst"

# 2. Debian .deb package
DEB_FILE="${NAME}_${VERSION}_${DEB_ARCH}.deb"
DEB_STAGE="$WORK_DIR/deb"
step "Packaging $DEB_FILE"
mkdir -p "$DEB_STAGE/DEBIAN" "$DEB_STAGE/usr/bin" "$DEB_STAGE/usr/share/doc/$NAME"
install -m 0755 "$TARGET_BIN" "$DEB_STAGE/usr/bin/$NAME"
install -m 0644 "$ROOT_DIR/LICENSE" "$DEB_STAGE/usr/share/doc/$NAME/copyright"
install -m 0644 "$ROOT_DIR/README.md" "$DEB_STAGE/usr/share/doc/$NAME/README.md"
INSTALLED_KB="$(du -sk "$DEB_STAGE/usr" | awk '{print $1}')"
cat > "$DEB_STAGE/DEBIAN/control" <<EOF
Package: $NAME
Version: $VERSION
Section: utils
Priority: optional
Architecture: $DEB_ARCH
Maintainer: AhooraZen <ahoora935137@gmail.com>
Homepage: https://github.com/AhooraZen/windscribe-activator-linux
Installed-Size: $INSTALLED_KB
Description: Linux CLI port of WindscribeActivator
 Bilingual (English/Persian) Linux CLI tool for checking and removing
 Windscribe NetControlPort and Windscribe2 state entries.
EOF
dpkg-deb --build --root-owner-group "$DEB_STAGE" "$DIST_DIR/$DEB_FILE" >/dev/null
sub "$DIST_DIR/$DEB_FILE"

# 3. Arch/Parch .pkg.tar.zst package
PKG_FILE="${NAME}-${VERSION}-1-${PAC_ARCH}.pkg.tar.zst"
PKG_STAGE="$WORK_DIR/pkg"
step "Packaging $PKG_FILE"
mkdir -p "$PKG_STAGE/usr/bin" \
         "$PKG_STAGE/usr/share/licenses/$NAME" \
         "$PKG_STAGE/usr/share/doc/$NAME"
install -m 0755 "$TARGET_BIN" "$PKG_STAGE/usr/bin/$NAME"
install -m 0644 "$ROOT_DIR/LICENSE" "$PKG_STAGE/usr/share/licenses/$NAME/LICENSE"
install -m 0644 "$ROOT_DIR/README.md" "$PKG_STAGE/usr/share/doc/$NAME/README.md"
PKG_BYTES="$(du -sb "$PKG_STAGE/usr" | awk '{print $1}')"
cat > "$PKG_STAGE/.PKGINFO" <<EOF
pkgname = $NAME
pkgbase = $NAME
pkgver = ${VERSION}-1
pkgdesc = Linux CLI port of WindscribeActivator for resetting Windscribe config and activation state
url = https://github.com/AhooraZen/windscribe-activator-linux
builddate = $BUILD_EPOCH
packager = AhooraZen <ahoora935137@gmail.com>
size = $PKG_BYTES
arch = $PAC_ARCH
license = MIT
depend = glibc
EOF

PKG_ENTRIES=(.PKGINFO usr)
if command -v bsdtar >/dev/null 2>&1; then
    (
        cd "$PKG_STAGE"
        LC_ALL=C bsdtar -czf .MTREE --format=mtree \
            --options='!all,use-set,type,uid,gid,mode,time,size,md5,sha256,link' \
            .PKGINFO usr
    )
    PKG_ENTRIES=(.PKGINFO .MTREE usr)
fi

LC_ALL=C tar -C "$PKG_STAGE" --sort=name --owner=0 --group=0 --numeric-owner \
    --mtime="@${BUILD_EPOCH}" -cf - "${PKG_ENTRIES[@]}" \
    | zstd -q -19 -T0 -o "$DIST_DIR/$PKG_FILE"
sub "$DIST_DIR/$PKG_FILE"

# 4. Checksums
step "Generating SHA256SUMS.txt"
(
    cd "$DIST_DIR"
    sha256sum "${TAR_STEM}.tar.zst" "$DEB_FILE" "$PKG_FILE" > SHA256SUMS.txt
)
msg "Artifacts ready in $DIST_DIR"
