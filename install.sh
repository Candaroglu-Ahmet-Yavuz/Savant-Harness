#!/usr/bin/env bash
# Savant-Harness installer for Linux and macOS.
#
# Recommended (download, inspect, then run — do not blindly pipe an unpinned URL):
#   curl -fsSL -o install.sh https://raw.githubusercontent.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/<tag-or-commit>/install.sh
#   less install.sh
#   bash install.sh --dry-run
#   bash install.sh
#
# - Linux: builds from source into ~/.local (no sudo).
# - macOS: downloads prebuilt Apple Silicon or Intel release binaries from GitHub Releases
#          (no Rust, no sudo), verifies SHA-256 against SHA256SUMS.txt before installing,
#          stages every asset first, and rolls back on failure.
# - Windows: use install.ps1 in PowerShell instead.
set -euo pipefail

REPO_SLUG="Candaroglu-Ahmet-Yavuz/Savant-Harness"
REPO_URL="https://github.com/${REPO_SLUG}"
SRC="${SAVANT_HARNESS_SRC:-$HOME/.local/share/savant-harness-src}"
PREFIX="$HOME/.local"
APPS_DIR="$HOME/Applications"
CLI_ONLY=false
DRY_RUN=false
VERSION="${SAVANT_VERSION:-latest}"
GIT_REF="${SAVANT_GIT_REF:-}"

usage() {
  cat <<'EOF'
Usage: install.sh [--cli-only] [--dry-run] [--version <tag>] [--ref <tag-or-sha>] [--help]

  --cli-only          install only the `subq` command line tool
  --dry-run           print what would be done without downloading, building, or writing files
  --version <tag>     macOS only: release tag to download (default: latest)
  --ref <tag-or-sha>  Linux only: git tag or full commit SHA to build (verifies origin URL)
  -h, --help          show this help text

Behavior by OS (detected via `uname`):
  Linux   Builds from source with locked dependencies (requires git, curl, Rust; desktop app also
          needs Node, pnpm/npm, WebKitGTK 4.1). Never overwrites dirty local changes in Cargo.toml.
  macOS   Downloads all prebuilt assets from GitHub Releases (arm64 or x64), verifies SHA-256
          before touching any installed file, and installs `subq` to ~/.local/bin and
          `Savant-Harness.app` to ~/Applications with rollback on failure. No Rust or sudo needed.
          Note: SHA256SUMS.txt checks transfer integrity, not cryptographic publisher signing.
  Windows Use install.ps1 in PowerShell instead.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --cli-only) CLI_ONLY=true ;;
    --dry-run) DRY_RUN=true ;;
    --version)
      shift
      [ "$#" -gt 0 ] || { echo "Missing value for --version" >&2; usage >&2; exit 1; }
      VERSION="$1"
      ;;
    --version=*) VERSION="${1#--version=}" ;;
    --ref)
      shift
      [ "$#" -gt 0 ] || { echo "Missing value for --ref" >&2; usage >&2; exit 1; }
      GIT_REF="$1"
      ;;
    --ref=*) GIT_REF="${1#--ref=}" ;;
    -h | --help) usage; exit 0 ;;
    *) echo "Unknown option: $1" >&2; usage >&2; exit 1 ;;
  esac
  shift
done

OS="$(uname -s)"
ARCH="$(uname -m)"

release_base_url() {
  if [ "$VERSION" = "latest" ]; then
    printf '%s/releases/latest/download' "$REPO_URL"
  else
    printf '%s/releases/download/%s' "$REPO_URL" "$VERSION"
  fi
}

verify_sha256() {
  local sums_file="$1"
  local file_path="$2"
  local asset_name="$3"
  local expected actual

  expected="$(awk -v name="$asset_name" '$2 == name || $2 == ("*" name) { print tolower($1); exit }' "$sums_file")"
  if [ -z "$expected" ]; then
    echo "ERROR: ${asset_name} not listed in SHA256SUMS.txt; refusing to install." >&2
    exit 1
  fi
  if command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$file_path" | awk '{ print tolower($1) }')"
  elif command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$file_path" | awk '{ print tolower($1) }')"
  else
    echo "ERROR: neither shasum nor sha256sum is available for SHA-256 verification." >&2
    exit 1
  fi
  if [ "$expected" != "$actual" ]; then
    echo "ERROR: SHA-256 mismatch for ${asset_name}!" >&2
    echo "  expected: $expected" >&2
    echo "  actual:   $actual" >&2
    exit 1
  fi
  echo "  SHA-256 OK: ${asset_name}"
}

_MAC_INSTALLED=false
_MAC_CLI_TARGET=""
_MAC_CLI_BAK=""
_MAC_APP_TARGET=""
_MAC_APP_BAK=""
_MAC_MNT_DIR=""
_MAC_TMP_DIR=""
_CARGO_WAS_CLEAN=false
_CARGO_SNAP=""
_CARGO_TOML=""

_cleanup_macos() {
  local rc=$?
  if [ "$_MAC_INSTALLED" = false ]; then
    if [ -n "$_MAC_CLI_BAK" ] && [ -e "$_MAC_CLI_BAK" ]; then
      mv -f "$_MAC_CLI_BAK" "$_MAC_CLI_TARGET" 2>/dev/null || true
    fi
    if [ -n "$_MAC_APP_BAK" ] && [ -e "$_MAC_APP_BAK" ]; then
      rm -rf "$_MAC_APP_TARGET" 2>/dev/null || true
      mv -f "$_MAC_APP_BAK" "$_MAC_APP_TARGET" 2>/dev/null || true
    fi
  fi
  if [ -n "$_MAC_MNT_DIR" ] && [ -d "$_MAC_MNT_DIR" ]; then
    hdiutil detach "$_MAC_MNT_DIR" -quiet 2>/dev/null || true
  fi
  if [ -n "$_MAC_TMP_DIR" ] && [ -d "$_MAC_TMP_DIR" ]; then
    rm -rf "$_MAC_TMP_DIR"
  fi
  exit "$rc"
}

_restore_cargo() {
  if [ "$_CARGO_WAS_CLEAN" = true ] && [ -n "$_CARGO_SNAP" ] && [ -f "$_CARGO_SNAP" ]; then
    if ! cmp -s "$_CARGO_SNAP" "$_CARGO_TOML"; then
      cp "$_CARGO_SNAP" "$_CARGO_TOML"
    fi
  fi
  if [ -n "$_CARGO_SNAP" ]; then
    rm -f "$_CARGO_SNAP"
  fi
}

install_macos() {
  local suffix cli_asset dmg_asset base_url stamp

  case "$ARCH" in
    arm64 | aarch64) suffix="macos-arm64" ;;
    x86_64 | amd64) suffix="macos-x64" ;;
    *)
      echo "Unsupported macOS architecture: $ARCH" >&2
      exit 1
      ;;
  esac

  cli_asset="subq-${suffix}"
  dmg_asset="Savant-Harness-${suffix}.dmg"
  base_url="$(release_base_url)"
  _MAC_CLI_TARGET="${PREFIX}/bin/subq"
  _MAC_APP_TARGET="${APPS_DIR}/Savant-Harness.app"

  echo "Detected macOS ($ARCH -> $suffix)"
  echo "  Release base: ${base_url}"
  echo "  Verify:       ${base_url}/SHA256SUMS.txt (SHA-256; transfer integrity only, unsigned)"
  echo "  CLI target:   ${_MAC_CLI_TARGET} <- ${cli_asset}"
  if [ "$CLI_ONLY" = false ]; then
    echo "  App target:   ${_MAC_APP_TARGET} <- ${dmg_asset}"
  fi

  if [ "$DRY_RUN" = true ]; then
    echo "Dry run complete; no files were downloaded or modified."
    exit 0
  fi

  for tool in curl hdiutil; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "Missing required macOS tool: $tool" >&2
      exit 1
    fi
  done

  _MAC_TMP_DIR="$(mktemp -d)"
  _MAC_MNT_DIR=""
  _MAC_CLI_BAK=""
  _MAC_APP_BAK=""
  _MAC_INSTALLED=false
  trap _cleanup_macos EXIT

  # Phase 1: Download and verify ALL assets before touching existing installs.
  echo "==> Downloading SHA256SUMS.txt"
  curl -fsSL "${base_url}/SHA256SUMS.txt" -o "${_MAC_TMP_DIR}/SHA256SUMS.txt"

  echo "==> Downloading ${cli_asset}"
  curl -fsSL "${base_url}/${cli_asset}" -o "${_MAC_TMP_DIR}/${cli_asset}"
  verify_sha256 "${_MAC_TMP_DIR}/SHA256SUMS.txt" "${_MAC_TMP_DIR}/${cli_asset}" "$cli_asset"

  if [ "$CLI_ONLY" = false ]; then
    echo "==> Downloading ${dmg_asset}"
    curl -fsSL "${base_url}/${dmg_asset}" -o "${_MAC_TMP_DIR}/${dmg_asset}"
    verify_sha256 "${_MAC_TMP_DIR}/SHA256SUMS.txt" "${_MAC_TMP_DIR}/${dmg_asset}" "$dmg_asset"

    _MAC_MNT_DIR="${_MAC_TMP_DIR}/dmg"
    mkdir -p "$_MAC_MNT_DIR"
    hdiutil attach -nobrowse -readonly -mountpoint "$_MAC_MNT_DIR" "${_MAC_TMP_DIR}/${dmg_asset}" -quiet
    if [ ! -d "${_MAC_MNT_DIR}/Savant-Harness.app" ]; then
      echo "ERROR: Savant-Harness.app not found inside ${dmg_asset}" >&2
      exit 1
    fi
  fi

  # Phase 2: Back up and install (automatic rollback runs in trap on error).
  stamp="$(date +%Y%m%d-%H%M%S)"
  mkdir -p "${PREFIX}/bin"
  if [ -e "$_MAC_CLI_TARGET" ]; then
    _MAC_CLI_BAK="${_MAC_CLI_TARGET}.bak-${stamp}"
    cp -p "$_MAC_CLI_TARGET" "$_MAC_CLI_BAK"
  fi
  install -m 755 "${_MAC_TMP_DIR}/${cli_asset}" "$_MAC_CLI_TARGET"

  if [ "$CLI_ONLY" = false ]; then
    mkdir -p "$APPS_DIR"
    if [ -e "$_MAC_APP_TARGET" ]; then
      _MAC_APP_BAK="${_MAC_APP_TARGET}.bak-${stamp}"
      mv "$_MAC_APP_TARGET" "$_MAC_APP_BAK"
    fi
    cp -R "${_MAC_MNT_DIR}/Savant-Harness.app" "$_MAC_APP_TARGET"
    hdiutil detach "$_MAC_MNT_DIR" -quiet
    _MAC_MNT_DIR=""
  fi
  _MAC_INSTALLED=true

  echo
  echo "Done. Installed subq to ${_MAC_CLI_TARGET}."
  if [ "$CLI_ONLY" = false ]; then
    echo "Installed Savant-Harness.app to ${_MAC_APP_TARGET}."
    echo "Note: Builds are currently unsigned. On first launch, Right-click -> Open"
    echo "      (or allow in System Settings -> Privacy & Security -> Open Anyway)."
  fi
  echo "Note: The Python sandbox is Linux-only."
  case ":$PATH:" in
    *":${PREFIX}/bin:"*) ;;
    *) echo "Add ${PREFIX}/bin to your PATH: export PATH=\"\$HOME/.local/bin:\$PATH\"" ;;
  esac
  echo "Next: run 'subq connect' to store your SubQ API key in macOS Keychain, then 'subq'."
}

install_linux() {
  echo "Detected Linux ($ARCH) — source build mode"
  echo "  Repository: ${REPO_URL}"
  echo "  Source dir: ${SRC}"
  if [ -n "$GIT_REF" ]; then
    echo "  Git ref:    ${GIT_REF}"
  else
    echo "  Git ref:    default branch HEAD (pass --ref <tag-or-sha> to pin)"
  fi
  echo "  CLI target: ${PREFIX}/bin/subq"
  if [ "$CLI_ONLY" = false ]; then
    echo "  App target: ${PREFIX}/bin/savant-harness (via konsol-app/packaging/install-user.sh)"
  fi

  if [ "$DRY_RUN" = true ]; then
    echo "Dry run complete; no files were downloaded, built, or modified."
    exit 0
  fi

  local missing=0
  need() {
    if ! command -v "$1" >/dev/null 2>&1; then
      echo "Missing: $1 ($2)" >&2
      missing=1
    fi
  }
  need git "install git"
  need curl "install curl"
  need cargo "install Rust from https://rustup.rs"
  if [ "$CLI_ONLY" = false ]; then
    need node "install Node.js"
    if ! command -v pnpm >/dev/null 2>&1 && ! command -v npm >/dev/null 2>&1; then
      echo "Missing: pnpm or npm (comes with Node.js)" >&2
      missing=1
    fi
    if command -v pkg-config >/dev/null 2>&1 && ! pkg-config --exists webkit2gtk-4.1; then
      echo "Missing: WebKitGTK 4.1 (Arch: webkit2gtk-4.1, Debian/Ubuntu: libwebkit2gtk-4.1-dev)" >&2
      missing=1
    fi
  fi
  [ "$missing" -eq 0 ] || exit 1

  echo "==> Preparing source in $SRC"
  if [ -d "$SRC/.git" ]; then
    local origin_url
    origin_url="$(git -C "$SRC" remote get-url origin 2>/dev/null || true)"
    if [ "$origin_url" != "$REPO_URL" ] && [ "$origin_url" != "${REPO_URL}.git" ]; then
      echo "ERROR: $SRC origin ($origin_url) does not match $REPO_URL; refusing to update." >&2
      exit 1
    fi
    if [ -n "$GIT_REF" ]; then
      git -C "$SRC" fetch --depth 1 origin "$GIT_REF"
      git -C "$SRC" checkout --detach FETCH_HEAD
    else
      git -C "$SRC" pull --ff-only
    fi
  else
    mkdir -p "$(dirname "$SRC")"
    if [ -n "$GIT_REF" ]; then
      git clone --depth 1 --branch "$GIT_REF" "$REPO_URL" "$SRC" 2>/dev/null || {
        git clone --depth 1 "$REPO_URL" "$SRC"
        git -C "$SRC" fetch --depth 1 origin "$GIT_REF"
        git -C "$SRC" checkout --detach FETCH_HEAD
      }
    else
      git clone --depth 1 "$REPO_URL" "$SRC"
    fi
  fi
  echo "  Building commit: $(git -C "$SRC" rev-parse HEAD)"

  echo "==> Building the command line tool (subq)"
  (cd "$SRC/cli" && cargo install --path . --root "$PREFIX" --locked --force)

  if [ "$CLI_ONLY" = false ]; then
    echo "==> Building the desktop app (this takes a few minutes)"
    _CARGO_TOML="$SRC/konsol-app/src-tauri/Cargo.toml"
    _CARGO_WAS_CLEAN=false
    _CARGO_SNAP=""
    if git -C "$SRC" diff --quiet -- konsol-app/src-tauri/Cargo.toml; then
      _CARGO_WAS_CLEAN=true
      _CARGO_SNAP="$(mktemp)"
      cp "$_CARGO_TOML" "$_CARGO_SNAP"
    fi
    trap _restore_cargo EXIT

    cd "$SRC/konsol-app"
    if command -v pnpm >/dev/null 2>&1; then
      pnpm install --frozen-lockfile
    else
      npm ci
    fi
    ./node_modules/.bin/tauri build --no-bundle --config '{"build":{"beforeBuildCommand":"./node_modules/.bin/vite build"}}'
    _restore_cargo
    trap - EXIT
    bash packaging/install-user.sh
  fi

  echo
  echo "Done. The tools are in ${PREFIX}/bin (and the app in your applications menu)."
  case ":$PATH:" in
    *":${PREFIX}/bin:"*) ;;
    *) echo "Add ${PREFIX}/bin to your PATH: export PATH=\"\$HOME/.local/bin:\$PATH\"" ;;
  esac
  echo "Next: run 'subq connect' to store your SubQ API key, then 'subq'."
}

case "$OS" in
  Linux) install_linux ;;
  Darwin) install_macos ;;
  MINGW* | MSYS* | CYGWIN*)
    echo "On Windows, download and inspect install.ps1 in PowerShell instead." >&2
    exit 1
    ;;
  *)
    echo "Unsupported OS: $OS" >&2
    exit 1
    ;;
esac
