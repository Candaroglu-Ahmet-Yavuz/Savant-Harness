#!/usr/bin/env bash
set -euo pipefail
project_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
prefix="$HOME/.local"
binary="$project_dir/src-tauri/target/release/savant-harness"
dry_run=false
if [[ "${1:-}" == "--dry-run" ]]; then
  dry_run=true
  shift
fi
if [[ $# -ne 0 ]]; then
  printf 'Kullanım: %s [--dry-run]\n' "$0" >&2
  exit 2
fi
if [[ "$(id -u)" == 0 ]]; then
  printf 'Kullanıcı kurulumu root ile çalıştırılamaz.\n' >&2
  exit 1
fi
bin_target="$prefix/bin/savant-harness"
desktop_target="$prefix/share/applications/savant-harness.desktop"
icon_target="$prefix/share/icons/hicolor/256x256/apps/savant-harness.png"
old_svg="$prefix/share/icons/hicolor/scalable/apps/savant-harness.svg"
printf 'İkili: %s -> %s\nMasaüstü girdisi: %s\nSimge: %s\n' "$binary" "$bin_target" "$desktop_target" "$icon_target"
printf 'Kurulum öncesi: strip --strip-unneeded %s\n' "$binary"
if $dry_run; then
  exit 0
fi
test -x "$binary"
strip --strip-unneeded "$binary"
stamp="$(date +%Y%m%d-%H%M%S)"
for target in "$bin_target" "$desktop_target" "$icon_target"; do
  if [[ -e "$target" ]]; then
    cp -p "$target" "$target.bak-$stamp"
  fi
done
install -Dm755 "$binary" "$bin_target"
install -Dm644 "$project_dir/packaging/savant-harness.png" "$icon_target"
# Eski SVG simge PNG logonun önüne geçmesin: yedeğe alınır, silinmez.
if [[ -e "$old_svg" ]]; then mv "$old_svg" "$old_svg.bak-$stamp"; fi
mkdir -p "$(dirname "$desktop_target")"
# Xfce menüsü kullanıcının PATH ayarından bağımsız açabilsin.
sed "s|^Exec=savant-harness$|Exec=$bin_target|" "$project_dir/packaging/savant-harness.desktop" > "$desktop_target"
chmod 644 "$desktop_target"
if command -v desktop-file-validate >/dev/null; then
  desktop-file-validate "$desktop_target"
fi
if command -v update-desktop-database >/dev/null; then
  update-desktop-database "$(dirname "$desktop_target")"
fi
printf 'Savant-Harness kullanıcı alanına kuruldu.\n'
