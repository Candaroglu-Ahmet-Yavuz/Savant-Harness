#!/usr/bin/env bash
# Savant-Harness installer for Linux.
#
#   curl -fsSL https://raw.githubusercontent.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/main/install.sh | bash
#
# It builds from source: the `subq` command line tool, and (unless you pass --cli-only) the desktop app.
# Read this file before you run it; it only writes under ~/.local and does not need sudo.
set -euo pipefail

REPO="https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness"
SRC="${SAVANT_HARNESS_SRC:-$HOME/.local/share/savant-harness-src}"
PREFIX="$HOME/.local"
CLI_ONLY=false

usage() {
  cat <<'EOF'
Usage: install.sh [--cli-only]

  --cli-only   build and install only the `subq` command line tool (needs Rust, nothing else)

Needs: git, curl and Rust (https://rustup.rs). The desktop app also needs Node, pnpm or npm,
and WebKitGTK 4.1 (Arch: webkit2gtk-4.1, Debian and Ubuntu: libwebkit2gtk-4.1-dev).
Only Linux has been tried.
EOF
}

for arg in "$@"; do
  case "$arg" in
    --cli-only) CLI_ONLY=true ;;
    -h | --help) usage; exit 0 ;;
    *) echo "Unknown option: $arg" >&2; usage >&2; exit 1 ;;
  esac
done

if [ "$(uname -s)" != "Linux" ]; then
  echo "This installer is for Linux. macOS and Windows have not been tried yet." >&2
  echo "You can still try the command line tool: cargo install --git $REPO subq" >&2
  exit 1
fi

missing=0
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
    echo "Missing: WebKitGTK 4.1 (Arch: webkit2gtk-4.1, Debian and Ubuntu: libwebkit2gtk-4.1-dev)" >&2
    missing=1
  fi
fi
[ "$missing" -eq 0 ] || exit 1

echo "==> Getting the source into $SRC"
if [ -d "$SRC/.git" ]; then
  git -C "$SRC" pull --ff-only
else
  mkdir -p "$(dirname "$SRC")"
  git clone --depth 1 "$REPO" "$SRC"
fi

echo "==> Building the command line tool (subq)"
(cd "$SRC/cli" && cargo install --path . --root "$PREFIX" --force)

if [ "$CLI_ONLY" = false ]; then
  echo "==> Building the desktop app (this takes a few minutes)"
  cd "$SRC/konsol-app"
  if command -v pnpm >/dev/null 2>&1; then pnpm install --frozen-lockfile; else npm install; fi
  ./node_modules/.bin/tauri build --no-bundle --config '{"build":{"beforeBuildCommand":"./node_modules/.bin/vite build"}}'
  # The build tool may rewrite one line of Cargo.toml; put the checked-in file back.
  git -C "$SRC" checkout -- konsol-app/src-tauri/Cargo.toml 2>/dev/null || true
  bash packaging/install-user.sh
fi

echo
echo "Done. The tools are in $PREFIX/bin (and the app in your applications menu)."
case ":$PATH:" in
  *":$PREFIX/bin:"*) ;;
  *) echo "Add $PREFIX/bin to your PATH, for example: export PATH=\"\$HOME/.local/bin:\$PATH\"" ;;
esac
echo "Next: run 'subq connect' to store your SubQ API key, then 'subq'."
