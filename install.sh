#!/usr/bin/env bash
# Savant-Harness installer for Linux and macOS.
#
#   curl -fsSL https://raw.githubusercontent.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/main/install.sh | bash
#
# - Linux: builds from source into ~/.local (no sudo).
# - macOS: downloads prebuilt Apple Silicon or Intel release binaries from GitHub Releases
#          (no Rust, no sudo) and verifies SHA-256 against SHA256SUMS.txt before installing.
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

usage() {
  cat <<'EOF'
Usage: install.sh [--cli-only] [--dry-run] [--version <tag>] [--help]

  --cli-only        install only the `subq` command line tool
  --dry-run         print what would be done without downloading, building, or writing files
  --version <tag>   macOS only: release tag to download (default: latest)
  -h, --help        show this help text

Behavior by OS (detected via `uname`):
  Linux   Builds from source (requires git, curl, Rust; desktop app also needs Node, pnpm/npm, WebKitGTK 4.1).
  macOS   Downloads prebuilt binaries from GitHub Releases (arm64 or x64), verifies SHA-256,
          and installs `subq` to ~/.local/bin and `Savant-Harness.app` to ~/Applications.
          No Rust or sudo required.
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

install_macos() {
  local suffix cli_asset dmg_asset base_url tmp_dir mnt_dir stamp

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

  echo "Detected macOS ($ARCH -> $suffix)"
  echo "  Release base: ${base_url}"
  echo "  Verify:       ${base_url}/SHA256SUMS.txt (SHA-256)"
  echo "  CLI target:   ${PREFIX}/bin/subq <- ${cli_asset}"
  if [ "$CLI_ONLY" = false ]; then
    echo "  App target:   ${APPS_DIR}/Savant-Harness.app <- ${dmg_asset}"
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

  tmp_dir="$(mktemp -d)"
  mnt_dir=""
  cleanup() {
    if [ -n "$mnt_dir" ] && [ -d "$mnt_dir" ]; then
      hdiutil detach "$mnt_dir" -quiet 2>/dev/null || true
    fi
    rm -rf "$tmp_dir"
  }
  trap cleanup EXIT

  echo "==> Downloading SHA256SUMS.txt"
  curl -fsSL "${base_url}/SHA256SUMS.txt" -o "${tmp_dir}/SHA256SUMS.txt"

  echo "==> Downloading ${cli_asset}"
  curl -fsSL "${base_url}/${cli_asset}" -o "${tmp_dir}/${cli_asset}"
  verify_sha256 "${tmp_dir}/SHA256SUMS.txt" "${tmp_dir}/${cli_asset}" "$cli_asset"

  mkdir -p "${PREFIX}/bin"
  stamp="$(date +%Y%m%d-%H%M%S)"
  if [ -e "${PREFIX}/bin/subq" ]; then
    cp -p "${PREFIX}/bin/subq" "${PREFIX}/bin/subq.bak-${stamp}"
  fi
  install -m 755 "${tmp_dir}/${cli_asset}" "${PREFIX}/bin/subq"

  if [ "$CLI_ONLY" = false ]; then
    echo "==> Downloading ${dmg_asset}"
    curl -fsSL "${base_url}/${dmg_asset}" -o "${tmp_dir}/${dmg_asset}"
    verify_sha256 "${tmp_dir}/SHA256SUMS.txt" "${tmp_dir}/${dmg_asset}" "$dmg_asset"

    mnt_dir="${tmp_dir}/dmg"
    mkdir -p "$mnt_dir"
    hdiutil attach -nobrowse -readonly -mountpoint "$mnt_dir" "${tmp_dir}/${dmg_asset}" -quiet
    if [ ! -d "${mnt_dir}/Savant-Harness.app" ]; then
      echo "ERROR: Savant-Harness.app not found inside ${dmg_asset}" >&2
      exit 1
    fi
    mkdir -p "$APPS_DIR"
    if [ -e "${APPS_DIR}/Savant-Harness.app" ]; then
      mv "${APPS_DIR}/Savant-Harness.app" "${APPS_DIR}/Savant-Harness.app.bak-${stamp}"
    fi
    cp -R "${mnt_dir}/Savant-Harness.app" "${APPS_DIR}/Savant-Harness.app"
    hdiutil detach "$mnt_dir" -quiet
    mnt_dir=""
  fi

  echo
  echo "Done. Installed subq to ${PREFIX}/bin/subq."
  if [ "$CLI_ONLY" = false ]; then
    echo "Installed Savant-Harness.app to ${APPS_DIR}/Savant-Harness.app."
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
  echo "  Source dir: ${SRC}"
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

  echo "==> Getting the source into $SRC"
  if [ -d "$SRC/.git" ]; then
    git -C "$SRC" pull --ff-only
  else
    mkdir -p "$(dirname "$SRC")"
    git clone --depth 1 "$REPO_URL" "$SRC"
  fi

  echo "==> Building the command line tool (subq)"
  (cd "$SRC/cli" && cargo install --path . --root "$PREFIX" --force)

  if [ "$CLI_ONLY" = false ]; then
    echo "==> Building the desktop app (this takes a few minutes)"
    cd "$SRC/konsol-app"
    if command -v pnpm >/dev/null 2>&1; then pnpm install --frozen-lockfile; else npm install; fi
    ./node_modules/.bin/tauri build --no-bundle --config '{"build":{"beforeBuildCommand":"./node_modules/.bin/vite build"}}'
    git -C "$SRC" checkout -- konsol-app/src-tauri/Cargo.toml 2>/dev/null || true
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
    echo "On Windows, run install.ps1 in PowerShell instead:" >&2
    echo "  irm https://raw.githubusercontent.com/${REPO_SLUG}/main/install.ps1 | iex" >&2
    exit 1
    ;;
  *)
    echo "Unsupported OS: $OS" >&2
    exit 1
    ;;
esac
