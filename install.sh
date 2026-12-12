#!/bin/sh
# RustKey universal installer for Linux and macOS.
#
# One-line install:
#   curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh
#
# Update / uninstall:
#   curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- update
#   curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- uninstall
#
# POSIX sh on purpose: when piped, this file is executed by `sh`.
set -eu
umask 022

REPO="TuanNam102/RustKey"
RELEASES_BASE="https://github.com/${REPO}/releases"
RAW_BASE="https://raw.githubusercontent.com/${REPO}/main"

MODE="install"
VERSION="${RUSTKEY_VERSION:-latest}"
PREFIX=""
APP_DIR=""
SCOPE="auto"              # auto | user | system
AUTOSTART="ask"           # ask | yes | no | keep
INSTALL_UDEV="ask"        # ask | yes | no | keep
INSTALL_DEPS="no"
NO_DESKTOP="no"
NO_PATH="no"
NO_LAUNCH="no"
ASSUME_YES="no"
DRY_RUN="no"
VERBOSE="no"
PURGE="no"
OPEN_PERMISSIONS="no"

TMP_DIR=""
WAS_RUNNING="0"
NEEDS_RELOGIN="0"
OS=""
ARCH=""
DISTRO=""
DISTRO_LIKE=""
DISTRO_NAME=""
TARGET_USER=""
TARGET_HOME=""
SUDO=""

# ─────────────────────────────── output ───────────────────────────────
if [ -t 1 ] && [ "${TERM:-}" != "dumb" ]; then
    C_RESET=$(printf '\033[0m')
    C_BOLD=$(printf '\033[1m')
    C_DIM=$(printf '\033[2m')
    C_RED=$(printf '\033[31m')
    C_GREEN=$(printf '\033[32m')
    C_YELLOW=$(printf '\033[33m')
    C_BLUE=$(printf '\033[34m')
else
    C_RESET=""
    C_BOLD=""
    C_DIM=""
    C_RED=""
    C_GREEN=""
    C_YELLOW=""
    C_BLUE=""
fi

info() { printf '%s\n' "$*"; }
ok() { printf '  %s✓%s %s\n' "$C_GREEN" "$C_RESET" "$*"; }
warn() { printf '%sWarning:%s %s\n' "$C_YELLOW" "$C_RESET" "$*" >&2; }
die() { printf '%sError:%s %s\n' "$C_RED" "$C_RESET" "$*" >&2; exit 1; }
section() { printf '\n%s%s%s\n' "$C_BOLD" "$*" "$C_RESET"; }
have() { command -v "$1" >/dev/null 2>&1; }

cleanup() {
    if [ -n "${TMP_DIR:-}" ] && [ -d "$TMP_DIR" ]; then
        rm -rf "$TMP_DIR"
    fi
}
trap cleanup EXIT HUP INT TERM

usage() {
    cat <<'EOF'
RustKey installer — Linux and macOS

Install:
  curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh

Update / uninstall:
  curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- update
  curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- uninstall

Options:
  --autostart          start RustKey when you log in
  --no-autostart       do not start RustKey when you log in
  --system             install system-wide (/usr/local or /Applications; may use sudo)
  --user               install for the current user (~/.local or ~/Applications)
  --prefix DIR         Linux: install prefix; macOS: app parent directory
  --app-dir DIR        macOS: install RustKey.app into DIR
  --release VERSION    install a specific release (default: latest)
  --version VERSION    alias for --release
  --install-deps       Linux: install missing X11/Xft runtime packages
  --no-desktop         Linux: do not create the Applications-menu entry
  --no-path            Linux: do not edit shell profiles to add ~/.local/bin
  --no-udev            Linux: do not install the udev rule for keyboard access
  --no-launch          do not launch RustKey after installing
  --open-permissions   macOS: open Privacy & Security settings after installing
  --purge              uninstall: also delete settings (config.ini, shortcuts.ini)
  --yes, -y            non-interactive; accept defaults
  --dry-run            download and verify, but change nothing
  --verbose, -v        verbose downloads
  -h, --help           show this help

Environment overrides (mirrors/testing):
  RUSTKEY_BASE_URL     use a directory/HTTP server instead of GitHub Releases
  RUSTKEY_VERSION      same as --release
  RUSTKEY_OS           linux | macos
  RUSTKEY_ARCH         x64 | arm64

Examples:
  curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- --autostart
  curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- update
  curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- uninstall
EOF
}

# ─────────────────────────────── arguments ───────────────────────────────
while [ "$#" -gt 0 ]; do
    case "$1" in
        install|update|uninstall)
            MODE="$1"
            ;;
        --install|--update|--uninstall)
            MODE=${1#--}
            ;;
        --release|--version)
            [ "$#" -ge 2 ] || die "$1 needs a value"
            VERSION="$2"
            shift
            ;;
        --release=*|--version=*)
            VERSION=${1#*=}
            ;;
        --prefix)
            [ "$#" -ge 2 ] || die "$1 needs a value"
            PREFIX="$2"
            shift
            ;;
        --prefix=*)
            PREFIX=${1#*=}
            ;;
        --app-dir)
            [ "$#" -ge 2 ] || die "$1 needs a value"
            APP_DIR="$2"
            shift
            ;;
        --app-dir=*)
            APP_DIR=${1#*=}
            ;;
        --system)
            SCOPE="system"
            ;;
        --user)
            SCOPE="user"
            ;;
        --autostart)
            AUTOSTART="yes"
            ;;
        --no-autostart)
            AUTOSTART="no"
            ;;
        --udev)
            INSTALL_UDEV="yes"
            ;;
        --no-udev)
            INSTALL_UDEV="no"
            ;;
        --install-deps)
            INSTALL_DEPS="yes"
            ;;
        --no-desktop)
            NO_DESKTOP="yes"
            ;;
        --no-path)
            NO_PATH="yes"
            ;;
        --no-launch)
            NO_LAUNCH="yes"
            ;;
        --launch)
            NO_LAUNCH="no"
            ;;
        --open-permissions)
            OPEN_PERMISSIONS="yes"
            ;;
        --purge)
            PURGE="yes"
            ;;
        --yes|-y)
            ASSUME_YES="yes"
            ;;
        --dry-run)
            DRY_RUN="yes"
            ;;
        --verbose|-v)
            VERBOSE="yes"
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            die "unknown argument: $1 (try --help)"
            ;;
    esac
    shift
done

case "$VERSION" in
    latest|"") VERSION="latest" ;;
    v*) ;;
    *) VERSION="v$VERSION" ;;
esac

if [ "$MODE" = "update" ]; then
    [ "$AUTOSTART" = "ask" ] && AUTOSTART="keep"
    [ "$INSTALL_UDEV" = "ask" ] && INSTALL_UDEV="keep"
fi

# ─────────────────────────────── environment ───────────────────────────────
home_for_user() {
    user=$1
    if have getent; then
        getent passwd "$user" 2>/dev/null | cut -d: -f6
    elif [ "$user" = "$(id -un)" ]; then
        printf '%s\n' "$HOME"
    else
        # Usernames are restricted by the OS; this only expands a tilde.
        eval "printf '%s\n' ~$user"
    fi
}

detect_identity() {
    TARGET_USER=$(id -un)
    TARGET_HOME=${HOME:-/}
    if [ "$(id -u)" -eq 0 ] && [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != "root" ]; then
        TARGET_USER=$SUDO_USER
        h=$(home_for_user "$SUDO_USER" 2>/dev/null || true)
        [ -n "$h" ] && TARGET_HOME=$h
    fi

    SUDO=""
    if [ "$(id -u)" -ne 0 ] && have sudo; then
        if [ "$ASSUME_YES" = "yes" ] && ! sudo -n true 2>/dev/null; then
            SUDO=""
        else
            SUDO="sudo"
        fi
    fi
}

can_priv() {
    [ "$(id -u)" -eq 0 ] || [ -n "$SUDO" ]
}

run_priv() {
    if [ -n "$SUDO" ]; then
        $SUDO "$@"
    else
        "$@"
    fi
}

detect_platform() {
    os=${RUSTKEY_OS:-$(uname -s)}
    case "$os" in
        Linux|linux) OS="linux" ;;
        Darwin|darwin|macos|macOS) OS="macos" ;;
        *)
            die "unsupported operating system: $os. This installer supports Linux and macOS. Windows users should download RustKey.exe from https://github.com/${REPO}/releases/latest"
            ;;
    esac

    machine=${RUSTKEY_ARCH:-$(uname -m)}
    case "$OS" in
        linux)
            case "$machine" in
                x86_64|amd64|x64) ARCH="x64" ;;
                aarch64|arm64) ARCH="arm64" ;;
                *) die "unsupported Linux CPU architecture: $machine (supported: x86_64, aarch64)" ;;
            esac
            ;;
        macos)
            if [ -n "${RUSTKEY_ARCH:-}" ]; then
                case "$machine" in
                    x86_64|amd64|x64) ARCH="x64" ;;
                    aarch64|arm64) ARCH="arm64" ;;
                    *) die "unsupported macOS CPU architecture: $machine (supported: x86_64, arm64)" ;;
                esac
            elif [ "$(sysctl -n hw.optional.arm64 2>/dev/null || printf '0')" = "1" ]; then
                # A Rosetta shell reports x86_64; the Mac itself is still Apple Silicon.
                ARCH="arm64"
            else
                case "$(uname -m)" in
                    arm64|aarch64) ARCH="arm64" ;;
                    x86_64|amd64) ARCH="x64" ;;
                    *) die "unsupported macOS CPU architecture: $(uname -m)" ;;
                esac
            fi
            ;;
    esac
}

detect_distro() {
    DISTRO=""
    DISTRO_LIKE=""
    if [ "$OS" = "macos" ]; then
        DISTRO_NAME="macOS"
    else
        DISTRO_NAME="Linux"
        if [ -r /etc/os-release ]; then
            # shellcheck disable=SC1091
            . /etc/os-release
            DISTRO=${ID:-}
            DISTRO_LIKE=${ID_LIKE:-}
            DISTRO_NAME=${PRETTY_NAME:-${NAME:-Linux}}
        fi
    fi
}

setup_paths() {
    if [ "$OS" = "linux" ]; then
        if [ -z "$PREFIX" ]; then
            if [ "$SCOPE" = "system" ] || [ "$(id -u)" -eq 0 ]; then
                PREFIX="/usr/local"
            else
                PREFIX="$TARGET_HOME/.local"
            fi
        fi

        if [ "$SCOPE" = "system" ] || [ "$(id -u)" -eq 0 ] || [ "$PREFIX" = "/usr" ] || [ "$PREFIX" = "/usr/local" ]; then
            SYSTEM_INSTALL="yes"
        else
            SYSTEM_INSTALL="no"
        fi

        BIN_DIR="$PREFIX/bin"
        if [ "$SYSTEM_INSTALL" = "yes" ]; then
            DATA_DIR="$PREFIX/share"
        else
            DATA_DIR="${XDG_DATA_HOME:-$TARGET_HOME/.local/share}"
        fi
        APPS_DIR="$DATA_DIR/applications"
        ICON_DIR="$DATA_DIR/icons/hicolor/scalable/apps"
        AUTOSTART_FILE="${XDG_CONFIG_HOME:-$TARGET_HOME/.config}/autostart/rustkey.desktop"
        CONFIG_DIR="${XDG_CONFIG_HOME:-$TARGET_HOME/.config}/rustkey"
        APP_PATH=""
        LAUNCH_AGENT=""
    else
        SYSTEM_INSTALL="no"
        if [ -n "$APP_DIR" ]; then
            :
        elif [ -n "$PREFIX" ]; then
            APP_DIR="$PREFIX"
        elif [ "$SCOPE" = "user" ]; then
            APP_DIR="$TARGET_HOME/Applications"
        else
            APP_DIR="/Applications"
        fi
        APP_PATH="$APP_DIR/RustKey.app"
        LAUNCH_AGENT="$TARGET_HOME/Library/LaunchAgents/com.rustkey.ime.plist"
        CONFIG_DIR="$TARGET_HOME/Library/Application Support/rustkey"
        BIN_DIR=""
        APPS_DIR=""
        ICON_DIR=""
        AUTOSTART_FILE=""
    fi
}

# ─────────────────────────────── prompts ───────────────────────────────
confirm() {
    prompt=$1
    default=${2:-no}

    if [ "$ASSUME_YES" = "yes" ]; then
        [ "$default" = "yes" ]
        return
    fi

    if [ ! -r /dev/tty ]; then
        [ "$default" = "yes" ]
        return
    fi

    while :; do
        printf '%s ' "$prompt" > /dev/tty
        answer=""
        IFS= read -r answer < /dev/tty || answer=""
        case "$answer" in
            "") [ "$default" = "yes" ]; return ;;
            y|Y|yes|YES|Yes) return 0 ;;
            n|N|no|NO|No) return 1 ;;
            *) printf 'Please answer yes or no.\n' > /dev/tty ;;
        esac
    done
}

# ─────────────────────────────── download / verify ───────────────────────────────
fetch() {
    url=$1
    dest=$2

    # Local file:// URL or plain path: used by CI smoke tests and offline mirrors.
    case "$url" in
        file://*)
            src=${url#file://}
            if [ -f "$src" ]; then
                cp "$src" "$dest"
                return 0
            fi
            return 1
            ;;
        http://*|https://*) : ;;
        *)
            if [ -f "$url" ]; then
                cp "$url" "$dest"
                return 0
            fi
            return 1
            ;;
    esac

    if have curl; then
        if [ "$VERBOSE" = "yes" ]; then
            curl -fL --retry 3 --retry-delay 1 --connect-timeout 15 -o "$dest" "$url"
        else
            curl -fsSL --retry 3 --retry-delay 1 --connect-timeout 15 -o "$dest" "$url"
        fi
    elif have wget; then
        wget -q -O "$dest" "$url"
    else
        die "curl or wget is required"
    fi
}

sha256_of() {
    file=$1
    if have sha256sum; then
        sha256sum "$file" | awk '{print $1}'
    elif have shasum; then
        shasum -a 256 "$file" | awk '{print $1}'
    elif have openssl; then
        openssl dgst -sha256 "$file" | awk '{print $NF}'
    else
        die "no SHA-256 tool found (sha256sum, shasum, or openssl)"
    fi
}

asset_name() {
    case "${OS}-${ARCH}" in
        linux-x64) printf '%s\n' "RustKey-linux-x64.tar.gz" ;;
        linux-arm64) printf '%s\n' "RustKey-linux-arm64.tar.gz" ;;
        macos-arm64) printf '%s\n' "RustKey-macos-arm64.tar.gz" ;;
        macos-x64) printf '%s\n' "RustKey-macos-x64.tar.gz" ;;
        *) die "no release asset for ${OS}-${ARCH}" ;;
    esac
}

release_base_url() {
    if [ -n "${RUSTKEY_BASE_URL:-}" ]; then
        printf '%s\n' "${RUSTKEY_BASE_URL%/}"
    elif [ "$VERSION" = "latest" ]; then
        printf '%s\n' "$RELEASES_BASE/latest/download"
    else
        printf '%s\n' "$RELEASES_BASE/download/$VERSION"
    fi
}

verify_checksum() {
    sums=$1
    file=$2
    name=$3

    expected=$(tr -d '\r' < "$sums" | awk -v n="$name" '
        {
            f=$2
            sub(/^\*/, "", f)
            sub(/^\.\//, "", f)
            if (f == n) { print tolower($1); exit }
        }
    ')
    [ -n "$expected" ] || die "checksum for $name is missing from SHA256SUMS"
    actual=$(sha256_of "$file" | tr 'A-F' 'a-f')
    if [ "$expected" != "$actual" ]; then
        die "checksum mismatch for $name
  expected: $expected
  actual:   $actual
The download may be incomplete or corrupted. Nothing was installed."
    fi
    ok "SHA-256 verified: $name"
}

download_release() {
    asset=$(asset_name)
    base=$(release_base_url)
    TMP_DIR=$(mktemp -d "${TMPDIR:-/tmp}/rustkey.XXXXXX" 2>/dev/null) || die "cannot create a temporary directory"
    ASSET_PATH="$TMP_DIR/$asset"
    SUMS_PATH="$TMP_DIR/SHA256SUMS"
    EXTRACT_DIR="$TMP_DIR/extract"
    mkdir -p "$EXTRACT_DIR"

    section "Downloading RustKey"
    info "  Platform: ${DISTRO_NAME} (${OS}-${ARCH})"
    info "  Release:  ${VERSION}"
    info "  Asset:    ${asset}"
    if ! fetch "$base/$asset" "$ASSET_PATH"; then
        die "cannot download $base/$asset
The release may not include this platform yet. See https://github.com/${REPO}/releases"
    fi
    if ! fetch "$base/SHA256SUMS" "$SUMS_PATH"; then
        die "cannot download $base/SHA256SUMS
This release predates SHA-256 checksums. Install a newer RustKey release or download the package manually."
    fi
    verify_checksum "$SUMS_PATH" "$ASSET_PATH" "$asset"
}

# ─────────────────────────────── file helpers ───────────────────────────────
make_user_dir() {
    dir=$1
    created=""
    probe=$dir
    while [ ! -d "$probe" ]; do
        created="$probe
$created"
        parent=$(dirname "$probe")
        [ "$parent" = "$probe" ] && break
        probe=$parent
    done
    mkdir -p "$dir"
    if [ "$(id -u)" -eq 0 ] && [ "$TARGET_USER" != "root" ]; then
        printf '%s\n' "$created" | while IFS= read -r path; do
            [ -n "$path" ] && chown "$TARGET_USER" "$path" 2>/dev/null || true
        done
    fi
}

write_user_file() {
    dest=$1
    make_user_dir "$(dirname "$dest")"
    cat > "$dest"
    if [ "$(id -u)" -eq 0 ] && [ "$TARGET_USER" != "root" ]; then
        chown "$TARGET_USER" "$dest" 2>/dev/null || true
    fi
}

write_priv_file() {
    dest=$1
    tmp=$(mktemp "${TMPDIR:-/tmp}/rustkey.file.XXXXXX" 2>/dev/null) || die "cannot create temporary file"
    cat > "$tmp"
    run_priv mkdir -p "$(dirname "$dest")"
    run_priv cp "$tmp" "$dest"
    run_priv chmod 0644 "$dest"
    rm -f "$tmp"
}

ensure_dir_for() {
    dir=$1
    if [ "$SYSTEM_INSTALL" = "yes" ] && [ ! -w "$dir" ]; then
        run_priv mkdir -p "$dir"
    else
        mkdir -p "$dir"
    fi
}

install_bin() {
    src=$1
    dest_dir=$2
    name=$3
    tmp="$dest_dir/.$name.tmp.$$"

    if [ "$SYSTEM_INSTALL" = "yes" ] && [ ! -w "$dest_dir" ]; then
        run_priv mkdir -p "$dest_dir"
        run_priv cp "$src" "$tmp"
        run_priv chmod 0755 "$tmp"
        run_priv mv -f "$tmp" "$dest_dir/$name"
    else
        mkdir -p "$dest_dir"
        cp "$src" "$tmp"
        chmod 0755 "$tmp"
        mv -f "$tmp" "$dest_dir/$name"
    fi
}

remove_user_path() {
    path=$1
    if [ ! -e "$path" ] && [ ! -L "$path" ]; then
        return 0
    fi
    rm -rf "$path" 2>/dev/null || {
        if can_priv; then
            run_priv rm -rf "$path"
        else
            warn "cannot remove $path (permission denied)"
            return 1
        fi
    }
}

remove_system_path() {
    path=$1
    if [ ! -e "$path" ] && [ ! -L "$path" ]; then
        return 0
    fi
    if [ -w "$(dirname "$path")" ]; then
        rm -rf "$path"
    elif can_priv; then
        run_priv rm -rf "$path"
    else
        warn "cannot remove $path (permission denied)"
        return 1
    fi
}

desktop_quote() {
    printf '"%s"' "$(printf '%s' "$1" | sed 's/[\\"]/\\&/g')"
}

# ─────────────────────────────── Linux install ───────────────────────────────
extract_linux() {
    tar -xzf "$ASSET_PATH" -C "$EXTRACT_DIR" || die "cannot extract $ASSET_PATH"
    src=$(find "$EXTRACT_DIR" -type f -name rustkey | sed -n '1p')
    [ -n "$src" ] || die "the downloaded archive does not contain the rustkey binary"
    SRC_BIN_DIR=$(dirname "$src")
}

install_linux_bins() {
    section "Installing files"
    ensure_dir_for "$BIN_DIR"
    install_bin "$SRC_BIN_DIR/rustkey" "$BIN_DIR" "rustkey"
    ok "binary: $BIN_DIR/rustkey"

    for name in rustkey-console rustkey-cli; do
        if [ -f "$SRC_BIN_DIR/$name" ]; then
            install_bin "$SRC_BIN_DIR/$name" "$BIN_DIR" "$name"
            ok "binary: $BIN_DIR/$name"
        fi
    done
}

install_linux_desktop() {
    [ "$NO_DESKTOP" = "yes" ] && return 0

    section "Applications menu"
    ensure_dir_for "$APPS_DIR"
    ensure_dir_for "$ICON_DIR"

    exec_line=$(desktop_quote "$BIN_DIR/rustkey")
    tmp=$(mktemp "${TMPDIR:-/tmp}/rustkey.desktop.XXXXXX" 2>/dev/null) || die "cannot create temporary file"
    cat > "$tmp" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=RustKey
GenericName=Vietnamese Input Method
Comment=Telex/VNI Vietnamese input method
Exec=$exec_line
TryExec=$BIN_DIR/rustkey
Icon=rustkey
Terminal=false
Categories=Utility;InputMethod;
Keywords=vietnamese;ime;telex;vni;rustkey;
StartupNotify=false
EOF

    tmp_icon=$(mktemp "${TMPDIR:-/tmp}/rustkey.svg.XXXXXX" 2>/dev/null) || die "cannot create temporary file"
    cat > "$tmp_icon" <<'EOF'
<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">
  <rect width="256" height="256" rx="56" fill="#F2502C"/>
  <path d="M52 62h46l30 70 30-70h46l-58 132h-36z" fill="#FFFFFF"/>
</svg>
EOF

    if [ "$SYSTEM_INSTALL" = "yes" ] && [ ! -w "$APPS_DIR" ]; then
        run_priv cp "$tmp" "$APPS_DIR/rustkey.desktop"
        run_priv chmod 0644 "$APPS_DIR/rustkey.desktop"
        run_priv cp "$tmp_icon" "$ICON_DIR/rustkey.svg"
        run_priv chmod 0644 "$ICON_DIR/rustkey.svg"
    else
        cp "$tmp" "$APPS_DIR/rustkey.desktop"
        chmod 0644 "$APPS_DIR/rustkey.desktop"
        cp "$tmp_icon" "$ICON_DIR/rustkey.svg"
        chmod 0644 "$ICON_DIR/rustkey.svg"
        if [ "$(id -u)" -eq 0 ] && [ "$TARGET_USER" != "root" ]; then
            chown "$TARGET_USER" "$APPS_DIR/rustkey.desktop" "$ICON_DIR/rustkey.svg" 2>/dev/null || true
        fi
    fi
    rm -f "$tmp" "$tmp_icon"
    ok "$APPS_DIR/rustkey.desktop"

    if have update-desktop-database; then
        update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
    fi
    if have gtk-update-icon-cache && [ -d "$DATA_DIR/icons/hicolor" ]; then
        gtk-update-icon-cache -f -t "$DATA_DIR/icons/hicolor" >/dev/null 2>&1 || true
    fi
}

install_linux_autostart() {
    autostart_write="no"

    case "$AUTOSTART" in
        keep)
            [ -f "$AUTOSTART_FILE" ] && autostart_write="yes"
            ;;
        no)
            if remove_user_path "$AUTOSTART_FILE"; then
                ok "autostart disabled"
            fi
            return 0
            ;;
        yes)
            autostart_write="yes"
            ;;
        ask)
            if [ -f "$AUTOSTART_FILE" ]; then
                autostart_write="yes"
            elif confirm "Start RustKey automatically when you log in? [y/N]" no; then
                autostart_write="yes"
            fi
            ;;
    esac

    [ "$autostart_write" = "yes" ] || return 0

    exec_line=$(desktop_quote "$BIN_DIR/rustkey")
    write_user_file "$AUTOSTART_FILE" <<EOF
[Desktop Entry]
Type=Application
Name=RustKey
Comment=Telex/VNI Vietnamese input method
Exec=$exec_line
X-GNOME-Autostart-enabled=true
Terminal=false
Hidden=false
EOF
    ok "autostart: $AUTOSTART_FILE"
}

install_udev_rule() {
    [ "$OS" = "linux" ] || return 0
    [ "$INSTALL_UDEV" = "no" ] && return 0

    rule=/etc/udev/rules.d/60-rustkey.rules
    case "$INSTALL_UDEV" in
        keep)
            [ -f "$rule" ] || return 0
            ;;
        ask)
            if [ -f "$rule" ]; then
                return 0
            fi
            if ! confirm "Install the udev rule so RustKey can read the keyboard without sudo? [Y/n]" yes; then
                warn "skipping udev rule; run RustKey with sudo if typing does not work"
                return 0
            fi
            ;;
    esac

    if [ ! -d /etc/udev/rules.d ]; then
        warn "udev is not available; skipping keyboard permission setup"
        return 0
    fi
    if [ "$(id -u)" -ne 0 ] && [ -z "$SUDO" ]; then
        warn "cannot install the udev rule without root/sudo"
        info "  Run these commands manually:"
        info "    curl -fsSL $RAW_BASE/packaging/60-rustkey.rules | sudo tee /etc/udev/rules.d/60-rustkey.rules >/dev/null"
        info "    sudo udevadm control --reload-rules && sudo udevadm trigger"
        info "    sudo usermod -aG input \"\$USER\"   # then log out and back in"
        return 0
    fi

    tmp=$(mktemp "${TMPDIR:-/tmp}/rustkey.rules.XXXXXX" 2>/dev/null) || die "cannot create temporary file"
    cat > "$tmp" <<'EOF'
# RustKey — allow the desktop user to read input devices and create uinput devices.
KERNEL=="uinput", SUBSYSTEM=="misc", MODE="0660", GROUP="input", OPTIONS+="static_node=uinput"
SUBSYSTEM=="input", KERNEL=="event*", MODE="0660", GROUP="input"
EOF
    run_priv cp "$tmp" "$rule"
    run_priv chmod 0644 "$rule"
    rm -f "$tmp"

    if [ ! -e /dev/uinput ] && have modprobe; then
        run_priv modprobe uinput >/dev/null 2>&1 || warn "could not load the uinput kernel module"
        if [ -d /etc/modules-load.d ]; then
            printf '%s\n' "uinput" | run_priv tee /etc/modules-load.d/rustkey.conf >/dev/null 2>&1 || true
        fi
    fi

    if have udevadm; then
        run_priv udevadm control --reload-rules >/dev/null 2>&1 || true
        run_priv udevadm trigger >/dev/null 2>&1 || true
    fi

    add_input_group
    ok "udev rule: $rule"
}

add_input_group() {
    if id -nG "$TARGET_USER" 2>/dev/null | tr ' ' '\n' | grep -qx input; then
        return 0
    fi

    if have usermod; then
        if run_priv usermod -aG input "$TARGET_USER" >/dev/null 2>&1; then
            NEEDS_RELOGIN="1"
            ok "added $TARGET_USER to the input group"
        else
            warn "could not add $TARGET_USER to the input group"
        fi
    elif have gpasswd; then
        if run_priv gpasswd -a "$TARGET_USER" input >/dev/null 2>&1; then
            NEEDS_RELOGIN="1"
            ok "added $TARGET_USER to the input group"
        else
            warn "could not add $TARGET_USER to the input group"
        fi
    else
        warn "add $TARGET_USER to the input group manually: sudo usermod -aG input $TARGET_USER"
    fi
}

path_block_linux() {
    cat <<EOF
# >>> rustkey installer >>>
# Added by the RustKey installer. Removed by \`install.sh uninstall\`.
case ":\$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) PATH="$BIN_DIR:\$PATH" ;;
esac
export PATH
# <<< rustkey installer <<<
EOF
}

remove_marked_block() {
    file=$1
    [ -f "$file" ] || return 0
    grep -q '^# >>> rustkey installer >>>$' "$file" 2>/dev/null || return 0
    tmp="$file.rustkey.$$"
    awk '
        /^# >>> rustkey installer >>>$/ { skip=1; next }
        /^# <<< rustkey installer <<<$/ { skip=0; next }
        !skip { print }
    ' "$file" > "$tmp" 2>/dev/null || {
        rm -f "$tmp"
        return 0
    }
    mv -f "$tmp" "$file"
}

append_path_block() {
    file=$1
    [ -f "$file" ] || return 0
    remove_marked_block "$file"
    path_block_linux >> "$file"
    if [ "$(id -u)" -eq 0 ] && [ "$TARGET_USER" != "root" ]; then
        chown "$TARGET_USER" "$file" 2>/dev/null || true
    fi
}

install_linux_path() {
    [ "$NO_PATH" = "yes" ] && return 0
    case ":$PATH:" in
        *":$BIN_DIR:"*) return 0 ;;
    esac

    changed="no"
    for rc in "$TARGET_HOME/.profile" "$TARGET_HOME/.bashrc" "$TARGET_HOME/.zshrc" "$TARGET_HOME/.bash_profile" "$TARGET_HOME/.zprofile"; do
        if [ -f "$rc" ]; then
            append_path_block "$rc"
            changed="yes"
        fi
    done
    if [ "$changed" = "no" ]; then
        : > "$TARGET_HOME/.profile"
        if [ "$(id -u)" -eq 0 ] && [ "$TARGET_USER" != "root" ]; then
            chown "$TARGET_USER" "$TARGET_HOME/.profile" 2>/dev/null || true
        fi
        append_path_block "$TARGET_HOME/.profile"
        changed="yes"
    fi

    fish_dir="${XDG_CONFIG_HOME:-$TARGET_HOME/.config}/fish"
    if [ -d "$fish_dir" ]; then
        fish_rc="$fish_dir/config.fish"
        [ -f "$fish_rc" ] || : > "$fish_rc"
        remove_marked_block "$fish_rc"
        {
            printf '%s\n' '# >>> rustkey installer >>>'
            printf '%s\n' "# Added by the RustKey installer. Removed by \`install.sh uninstall\`."
            printf 'fish_add_path -g "%s" 2>/dev/null; or set -gx PATH "%s" $PATH\n' "$BIN_DIR" "$BIN_DIR"
            printf '%s\n' '# <<< rustkey installer <<<'
        } >> "$fish_rc"
        if [ "$(id -u)" -eq 0 ] && [ "$TARGET_USER" != "root" ]; then
            chown "$TARGET_USER" "$fish_rc" 2>/dev/null || true
        fi
    fi

    if [ "$changed" = "yes" ]; then
        ok "added $BIN_DIR to PATH in your shell profile"
        info "  Open a new terminal (or run: export PATH=\"$BIN_DIR:\$PATH\")"
    fi
}

glibc_version() {
    getconf GNU_LIBC_VERSION 2>/dev/null | awk '{print $2}'
}

version_lt() {
    [ "$(printf '%s\n%s\n' "$1" "$2" | sort -t. -k1,1n -k2,2n | sed -n '1p')" = "$1" ] && [ "$1" != "$2" ]
}

check_linux_runtime() {
    section "Checking Linux runtime"
    if [ -n "${XDG_SESSION_TYPE:-}" ] && [ "$XDG_SESSION_TYPE" = "wayland" ]; then
        warn "Wayland session detected. RustKey's Linux backend is designed for X11; XWayland may work, pure Wayland is not supported."
    elif [ -z "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
        warn "no graphical display detected; RustKey will need an X11 session"
    fi

    libc=$(glibc_version || true)
    if [ -z "$libc" ]; then
        if have ldd && ldd --version 2>&1 | grep -qi musl; then
            warn "musl libc detected. The Linux release is built against glibc; use a glibc distribution or build from source."
        fi
    elif version_lt "$libc" "2.35"; then
        warn "this build targets glibc 2.35 or newer; your system has $libc. If RustKey does not start, build it from source."
    fi

    missing=""
    for lib in libX11.so.6 libXtst.so.6; do
        if have ldconfig; then
            if ! ldconfig -p 2>/dev/null | grep -q "$lib"; then
                missing="$missing $lib"
            fi
        else
            found="no"
            for candidate in /usr/lib/*/"$lib" /usr/lib/"$lib" /lib/*/"$lib" /lib/"$lib"; do
                if [ -e "$candidate" ]; then found="yes"; break; fi
            done
            [ "$found" = "yes" ] || missing="$missing $lib"
        fi
    done

    if [ -n "$missing" ]; then
        warn "missing X11 runtime libraries:$missing"
        case " ${DISTRO} ${DISTRO_LIKE} " in
            *" debian "*|*" ubuntu "*)
                dep_cmd="apt-get update && apt-get install -y libx11-6 libxtst6 libxft2"
                hint="sudo apt-get update && sudo apt-get install -y libx11-6 libxtst6 libxft2"
                ;;
            *" fedora "*|*" rhel "*|*" centos "*)
                dep_cmd="dnf install -y libX11 libXtst libXft"
                hint="sudo dnf install -y libX11 libXtst libXft"
                ;;
            *" arch "*)
                dep_cmd="pacman -S --needed --noconfirm libx11 libxtst libxft"
                hint="sudo pacman -S --needed libx11 libxtst libxft"
                ;;
            *" suse "*|*" opensuse "*)
                dep_cmd="zypper --non-interactive install libX11-6 libXtst6 libXft2"
                hint="sudo zypper install libX11-6 libXtst6 libXft2"
                ;;
            *)
                dep_cmd=""
                hint="install the X11, XTest and Xft runtime libraries for your distribution"
                ;;
        esac
        info "  $hint"
        if [ "$INSTALL_DEPS" = "yes" ] && [ -n "$dep_cmd" ] && can_priv; then
            run_priv sh -c "$dep_cmd" || warn "automatic dependency installation failed; run the command above manually"
        fi
    fi
}

# ─────────────────────────────── macOS install ───────────────────────────────
xml_escape() {
    printf '%s' "$1" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g' -e 's/"/\&quot;/g'
}

extract_macos() {
    tar -xzf "$ASSET_PATH" -C "$EXTRACT_DIR" || die "cannot extract $ASSET_PATH"
    SRC_APP=$(find "$EXTRACT_DIR" -type d -name "RustKey.app" | sed -n '1p')
    [ -n "$SRC_APP" ] || die "the downloaded archive does not contain RustKey.app"
}

install_macos_app() {
    section "Installing RustKey.app"

    if [ "$APP_DIR" = "/Applications" ] && [ ! -w "$APP_DIR" ] && [ "$(id -u)" -ne 0 ]; then
        if can_priv; then
            :
        elif [ "$SCOPE" = "system" ]; then
            die "cannot write to /Applications; run with sudo or use --user"
        else
            APP_DIR="$TARGET_HOME/Applications"
            APP_PATH="$APP_DIR/RustKey.app"
            warn "cannot write to /Applications; installing to $APP_PATH instead"
        fi
    fi

    if [ ! -d "$APP_DIR" ]; then
        if ! mkdir -p "$APP_DIR" 2>/dev/null; then
            if can_priv; then
                run_priv mkdir -p "$APP_DIR"
            else
                die "cannot create $APP_DIR; choose a writable --app-dir or run with sudo"
            fi
        fi
    fi

    if [ ! -w "$APP_DIR" ] && [ "$(id -u)" -ne 0 ] && ! can_priv; then
        die "cannot write to $APP_DIR; choose a writable --app-dir or run with sudo"
    fi

    if [ -w "$APP_DIR" ] || [ "$(id -u)" -eq 0 ]; then
        mkdir -p "$APP_DIR"
        rm -rf "$APP_PATH"
        cp -R "$SRC_APP" "$APP_PATH"
    else
        run_priv mkdir -p "$APP_DIR"
        run_priv rm -rf "$APP_PATH"
        run_priv cp -R "$SRC_APP" "$APP_PATH"
    fi

    if [ "$(id -u)" -eq 0 ] && [ "$TARGET_USER" != "root" ] && [ "$APP_DIR" != "/Applications" ]; then
        chown -R "$TARGET_USER" "$APP_PATH" 2>/dev/null || true
    elif [ "$APP_DIR" = "/Applications" ] && [ "$(id -u)" -eq 0 ]; then
        chown -R root:wheel "$APP_PATH" 2>/dev/null || true
    fi

    chmod -R u+rwX,go+rX,go-w "$APP_PATH" 2>/dev/null || true

    if have xattr; then
        if [ -w "$APP_PATH" ] || [ "$(id -u)" -eq 0 ]; then
            xattr -dr com.apple.quarantine "$APP_PATH" >/dev/null 2>&1 || true
        else
            run_priv xattr -dr com.apple.quarantine "$APP_PATH" >/dev/null 2>&1 || true
        fi
    fi

    if have codesign; then
        if ! codesign --verify --deep --strict "$APP_PATH" >/dev/null 2>&1; then
            if [ -w "$APP_PATH" ] || [ "$(id -u)" -eq 0 ]; then
                codesign --force --deep --sign - "$APP_PATH" >/dev/null 2>&1 || warn "ad-hoc code signing failed"
            else
                run_priv codesign --force --deep --sign - "$APP_PATH" >/dev/null 2>&1 || warn "ad-hoc code signing failed"
            fi
        fi
    fi

    if have plutil; then
        plutil -lint "$APP_PATH/Contents/Info.plist" >/dev/null 2>&1 || warn "Info.plist validation failed"
    fi
    ok "$APP_PATH"
}

register_macos() {
    lsregister="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
    if [ -x "$lsregister" ]; then
        "$lsregister" -f "$APP_PATH" >/dev/null 2>&1 || true
    fi
    if have mdimport; then
        mdimport "$APP_PATH" >/dev/null 2>&1 || true
    fi
    ok "registered with LaunchServices, Spotlight and Launchpad"
}

install_macos_autostart() {
    autostart_write="no"

    case "$AUTOSTART" in
        keep)
            [ -f "$LAUNCH_AGENT" ] && autostart_write="yes"
            ;;
        no)
            remove_user_path "$LAUNCH_AGENT"
            if have launchctl; then
                uid=$(id -u "$TARGET_USER" 2>/dev/null || id -u)
                launchctl bootout "gui/$uid" "$LAUNCH_AGENT" >/dev/null 2>&1 || true
            fi
            ok "autostart disabled"
            return 0
            ;;
        yes)
            autostart_write="yes"
            ;;
        ask)
            if [ -f "$LAUNCH_AGENT" ]; then
                autostart_write="yes"
            elif confirm "Start RustKey automatically when you log in? [y/N]" no; then
                autostart_write="yes"
            fi
            ;;
    esac

    [ "$autostart_write" = "yes" ] || return 0

    exe=$(xml_escape "$APP_PATH/Contents/MacOS/RustKey")
    write_user_file "$LAUNCH_AGENT" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>com.rustkey.ime</string>
    <key>ProgramArguments</key>
    <array><string>$exe</string></array>
    <key>RunAtLoad</key><true/>
</dict>
</plist>
EOF
    if have plutil; then
        plutil -lint "$LAUNCH_AGENT" >/dev/null 2>&1 || warn "LaunchAgent plist validation failed"
    fi
    ok "autostart: $LAUNCH_AGENT"
}

# ─────────────────────────────── process / launch ───────────────────────────────
app_running() {
    if [ "$OS" = "macos" ]; then
        if have pgrep; then
            pgrep -x RustKey >/dev/null 2>&1
        else
            ps -A -o comm= 2>/dev/null | grep -Eq 'RustKey$'
        fi
    else
        if have pgrep; then
            pgrep -x rustkey >/dev/null 2>&1
        else
            ps -A -o comm= 2>/dev/null | grep -qx 'rustkey'
        fi
    fi
}

stop_app() {
    if [ "$OS" = "macos" ] && have osascript; then
        osascript -e 'tell application "RustKey" to quit' >/dev/null 2>&1 || true
    fi
    if have pkill; then
        if [ "$OS" = "macos" ]; then
            pkill -x RustKey 2>/dev/null || true
        else
            pkill -x rustkey 2>/dev/null || true
        fi
    fi
    sleep 1
}

start_app() {
    if [ "$OS" = "macos" ]; then
        if have open; then
            if open -a RustKey >/dev/null 2>&1; then
                ok "launched RustKey"
            elif open "$APP_PATH" >/dev/null 2>&1; then
                ok "launched RustKey"
            else
                warn "could not launch RustKey; open it from Applications"
            fi
        fi
    else
        if [ -n "${DISPLAY:-}" ] || [ -n "${WAYLAND_DISPLAY:-}" ]; then
            nohup "$BIN_DIR/rustkey" >/dev/null 2>&1 &
            ok "launched RustKey"
        else
            info "No display detected. Run 'rustkey' after logging into your X11 desktop."
        fi
    fi
}

verify_install() {
    if [ "$OS" = "linux" ]; then
        if "$BIN_DIR/rustkey" --version >/dev/null 2>&1; then
            ok "installed binary executes"
        else
            warn "installed binary could not execute '--version'; check your X11/glibc setup"
        fi
    else
        if "$APP_PATH/Contents/MacOS/RustKey" --version >/dev/null 2>&1; then
            ok "installed app binary executes"
        else
            warn "installed app could not execute '--version'; check Gatekeeper and macOS version"
        fi
    fi
}

warn_permissions() {
    if [ "$OS" = "linux" ]; then
        section "Keyboard permissions"
        if [ "$NEEDS_RELOGIN" = "1" ]; then
            info "  Log out and back in (or reboot) so the 'input' group change takes effect."
        elif id -nG "$TARGET_USER" 2>/dev/null | tr ' ' '\n' | grep -qx input; then
            info "  Your user is in the 'input' group."
        else
            info "  If typing does not work, run:"
            info "    sudo usermod -aG input \"$TARGET_USER\"   # then log out and back in"
        fi
        info "  The udev rule is at /etc/udev/rules.d/60-rustkey.rules (when installed)."
    else
        section "Accessibility permission"
        info "  RustKey needs Accessibility permission to type Vietnamese in other apps."
        info "  1. Open System Settings → Privacy & Security → Accessibility."
        info "  2. Click + and add: $APP_PATH"
        info "  3. Turn RustKey on, then launch it again."
        info "  If typing still does not work, also enable it under Input Monitoring."
        info "  Command: open \"x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility\""
        if [ "$OPEN_PERMISSIONS" = "yes" ] && have open; then
            open "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility" >/dev/null 2>&1 || true
        fi
    fi
}

# ─────────────────────────────── uninstall ───────────────────────────────
remove_path_blocks() {
    for rc in "$TARGET_HOME/.profile" "$TARGET_HOME/.bashrc" "$TARGET_HOME/.zshrc" "$TARGET_HOME/.bash_profile" "$TARGET_HOME/.zprofile"; do
        [ -f "$rc" ] || continue
        remove_marked_block "$rc"
        if [ "$(id -u)" -eq 0 ] && [ "$TARGET_USER" != "root" ]; then
            chown "$TARGET_USER" "$rc" 2>/dev/null || true
        fi
        ok "cleaned PATH block in $rc"
    done
    fish_rc="${XDG_CONFIG_HOME:-$TARGET_HOME/.config}/fish/config.fish"
    if [ -f "$fish_rc" ]; then
        remove_marked_block "$fish_rc"
        if [ "$(id -u)" -eq 0 ] && [ "$TARGET_USER" != "root" ]; then
            chown "$TARGET_USER" "$fish_rc" 2>/dev/null || true
        fi
        ok "cleaned PATH block in $fish_rc"
    fi
}

remove_linux_bin_dir() {
    dir=$1
    [ -d "$dir" ] || return 0
    for name in rustkey rustkey-console rustkey-cli; do
        if [ -e "$dir/$name" ] || [ -L "$dir/$name" ]; then
            if remove_system_path "$dir/$name"; then
                ok "removed $dir/$name"
            fi
        fi
    done
}

uninstall_linux() {
    section "Uninstalling RustKey"
    if app_running; then
        stop_app
        ok "stopped RustKey"
    fi

    user_bin="$TARGET_HOME/.local/bin"
    if [ -n "$PREFIX" ]; then
        remove_linux_bin_dir "$BIN_DIR"
    else
        remove_linux_bin_dir "$user_bin"
        remove_linux_bin_dir "/usr/local/bin"
    fi

    user_data="${XDG_DATA_HOME:-$TARGET_HOME/.local/share}"
    for data in "$user_data" "/usr/local/share" "$PREFIX/share"; do
        [ -n "$data" ] || continue
        remove_system_path "$data/applications/rustkey.desktop" 2>/dev/null || true
        remove_system_path "$data/icons/hicolor/scalable/apps/rustkey.svg" 2>/dev/null || true
    done

    remove_user_path "$AUTOSTART_FILE" 2>/dev/null || true

    remove_path_blocks

    if [ -f /etc/udev/rules.d/60-rustkey.rules ]; then
        if can_priv; then
            run_priv rm -f /etc/udev/rules.d/60-rustkey.rules
            if [ -f /etc/modules-load.d/rustkey.conf ]; then
                run_priv rm -f /etc/modules-load.d/rustkey.conf
            fi
            if have udevadm; then
                run_priv udevadm control --reload-rules >/dev/null 2>&1 || true
                run_priv udevadm trigger >/dev/null 2>&1 || true
            fi
            ok "removed udev rule"
        else
            warn "cannot remove /etc/udev/rules.d/60-rustkey.rules without sudo"
        fi
    fi

    if [ "$PURGE" = "yes" ]; then
        remove_user_path "$CONFIG_DIR"
        ok "removed settings: $CONFIG_DIR"
    elif [ -d "$CONFIG_DIR" ]; then
        info "Settings kept: $CONFIG_DIR"
        info "Use 'install.sh uninstall --purge' to delete them."
    fi

    info ""
    info "RustKey has been uninstalled."
}

is_rustkey_app() {
    app=$1
    [ -d "$app" ] || return 1
    [ -f "$app/Contents/Info.plist" ] || return 1
    if [ -x /usr/libexec/PlistBuddy ]; then
        /usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$app/Contents/Info.plist" 2>/dev/null | grep -qx 'com.rustkey.ime'
    else
        grep -q 'com.rustkey.ime' "$app/Contents/Info.plist" 2>/dev/null
    fi
}

remove_macos_app() {
    app=$1
    [ -e "$app" ] || return 0
    if ! is_rustkey_app "$app"; then
        warn "not removing $app: it is not the RustKey app bundle"
        return 0
    fi
    if remove_system_path "$app"; then
        ok "removed $app"
    fi
}

uninstall_macos() {
    section "Uninstalling RustKey"
    if app_running; then
        stop_app
        ok "stopped RustKey"
    fi

    if have launchctl; then
        uid=$(id -u "$TARGET_USER" 2>/dev/null || id -u)
        launchctl bootout "gui/$uid" "$LAUNCH_AGENT" >/dev/null 2>&1 || true
    fi
    remove_user_path "$LAUNCH_AGENT" 2>/dev/null || true

    [ -n "$APP_PATH" ] && remove_macos_app "$APP_PATH"
    [ "$APP_PATH" != "/Applications/RustKey.app" ] && remove_macos_app "/Applications/RustKey.app"
    [ "$APP_PATH" != "$TARGET_HOME/Applications/RustKey.app" ] && remove_macos_app "$TARGET_HOME/Applications/RustKey.app"

    if [ "$PURGE" = "yes" ]; then
        remove_user_path "$CONFIG_DIR"
        ok "removed settings: $CONFIG_DIR"
    elif [ -d "$CONFIG_DIR" ]; then
        info "Settings kept: $CONFIG_DIR"
        info "Use 'install.sh uninstall --purge' to delete them."
    fi

    info ""
    info "RustKey has been uninstalled."
}

# ─────────────────────────────── summaries / flow ───────────────────────────────
print_dry_run() {
    section "Dry run — no changes made"
    if [ "$OS" = "linux" ]; then
        info "  Install prefix: $PREFIX"
        info "  Binary:         $BIN_DIR/rustkey"
        info "  Desktop entry:  $APPS_DIR/rustkey.desktop (unless --no-desktop)"
        info "  Autostart:      $AUTOSTART_FILE"
        info "  Udev rule:      /etc/udev/rules.d/60-rustkey.rules (unless --no-udev)"
        info "  Settings:       $CONFIG_DIR (never modified by install/update)"
    else
        info "  App bundle:     $APP_PATH"
        info "  Launch:         open -a RustKey"
        info "  Autostart:      $LAUNCH_AGENT"
        info "  Settings:       $CONFIG_DIR (never modified by install/update)"
    fi
}

print_summary() {
    section "Installed"
    if [ "$OS" = "linux" ]; then
        info "  Binary:   $BIN_DIR/rustkey"
        info "  Command:  rustkey"
        info "  Menu:     Applications → RustKey"
        info "  Settings: $CONFIG_DIR"
        if [ -f "$AUTOSTART_FILE" ]; then
            info "  Autostart: enabled"
        else
            info "  Autostart: disabled"
        fi
        case ":$PATH:" in
            *":$BIN_DIR:"*) ;;
            *) info "  PATH:     open a new terminal, or run: export PATH=\"$BIN_DIR:\$PATH\"" ;;
        esac
    else
        info "  App:      $APP_PATH"
        info "  Launch:   open -a RustKey"
        info "  Finder / Launchpad / Spotlight: search \"RustKey\""
        info "  Settings: $CONFIG_DIR"
        if [ -f "$LAUNCH_AGENT" ]; then
            info "  Autostart: enabled"
        else
            info "  Autostart: disabled"
        fi
    fi

    info ""
    info "  Update:    curl -fsSL $RAW_BASE/install.sh | sh -s -- update"
    info "  Uninstall: curl -fsSL $RAW_BASE/install.sh | sh -s -- uninstall"
    info "  Settings are preserved by update and by uninstall (use --purge to delete them)."
}

install_flow() {
    detect_platform
    detect_distro
    detect_identity
    setup_paths

    if [ "$OS" = "linux" ] && [ "$SYSTEM_INSTALL" = "yes" ] && [ "$DRY_RUN" != "yes" ] \
        && [ "$(id -u)" -ne 0 ] && [ -z "$SUDO" ] && [ ! -w "$PREFIX" ]; then
        die "system-wide install needs root: re-run with sudo, or use --user/--prefix DIR"
    fi

    info "${C_BOLD}RustKey installer${C_RESET}"
    info "  OS:   ${DISTRO_NAME} (${OS}-${ARCH})"
    info "  Mode: ${MODE}"

    if [ "$OS" = "linux" ]; then
        check_linux_runtime
    fi

    download_release

    if [ "$DRY_RUN" = "yes" ]; then
        print_dry_run
        return 0
    fi

    WAS_RUNNING="0"
    if app_running; then
        WAS_RUNNING="1"
        stop_app
        ok "stopped the running RustKey"
    fi

    if [ "$OS" = "linux" ]; then
        extract_linux
        install_linux_bins
        install_linux_desktop
        install_linux_autostart
        install_udev_rule
        install_linux_path
    else
        extract_macos
        install_macos_app
        install_macos_autostart
        register_macos
    fi

    verify_install
    warn_permissions
    print_summary

    if [ "$NO_LAUNCH" = "no" ]; then
        if [ "$(id -u)" -eq 0 ]; then
            info "Installed as root; launch RustKey from your desktop user account."
        elif [ "$MODE" = "update" ] && [ "$WAS_RUNNING" != "1" ]; then
            :
        else
            start_app
        fi
    fi
}

uninstall_flow() {
    detect_platform
    detect_distro
    detect_identity
    setup_paths

    if [ "$DRY_RUN" = "yes" ]; then
        section "Dry run — would uninstall"
        if [ "$OS" = "linux" ]; then
            info "  Binaries: $BIN_DIR/rustkey, rustkey-console, rustkey-cli"
            info "  Menu:     $APPS_DIR/rustkey.desktop"
            info "  Autostart: $AUTOSTART_FILE"
        else
            info "  App:      $APP_PATH"
            info "  Autostart: $LAUNCH_AGENT"
        fi
        info "  Settings: $CONFIG_DIR (kept unless --purge)"
        return 0
    fi

    if [ "$OS" = "linux" ]; then
        uninstall_linux
    else
        uninstall_macos
    fi
}

case "$MODE" in
    install|update) install_flow ;;
    uninstall) uninstall_flow ;;
    *) die "unknown mode: $MODE" ;;
esac
