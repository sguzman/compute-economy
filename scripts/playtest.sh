#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
export COMPUTE_ECONOMY_ASSETS="$root/assets"
slot=${CE_PLAYTEST_SLOT:-c04}
case "$slot" in c04|c06) ;; *) echo "Unknown playtest slot: $slot" >&2; exit 2 ;; esac
export COMPUTE_ECONOMY_SAVE="${XDG_DATA_HOME:-$HOME/.local/share}/compute-economy/$slot-playtest.ce"
export COMPUTE_ECONOMY_ROOT="$root"
# Exact nixpkgs revision from nix-pilot's verified lockfile.
pin=github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb
exec nix shell "$pin#rustPackages_1_99.rustc" "$pin#rustPackages_1_99.cargo" \
  "$pin#gcc" "$pin#pkg-config" "$pin#libglvnd" "$pin#libxkbcommon" \
  "$pin#wayland" "$pin#xorg.libX11" "$pin#xorg.libXcursor" \
  "$pin#xorg.libXi" "$pin#xorg.libXrandr" "$pin#mesa" "$pin#ffmpeg" "$pin#pulseaudio" \
  --command bash -c '
    set -euo pipefail
    cd "$COMPUTE_ECONOMY_ROOT/spikes/eframe"
    export LD_LIBRARY_PATH="$(for pkg in libglvnd libxkbcommon wayland xorg.libX11 xorg.libXcursor xorg.libXi xorg.libXrandr mesa; do
      nix eval --raw "github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#$pkg.outPath"
      printf "/lib:"
    done)${LD_LIBRARY_PATH:-}"
    # Keep host driver configuration intact; use Nix Mesa software rendering.
    export LIBGL_ALWAYS_SOFTWARE=1
    mesa=$(nix eval --raw github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb#mesa.outPath)
    export LIBGL_DRIVERS_PATH="$mesa/lib/dri"
    export __EGL_VENDOR_LIBRARY_FILENAMES="$mesa/share/glvnd/egl_vendor.d/50_mesa.json"
    rustc --version
    export COMPUTE_ECONOMY_MUSIC="$COMPUTE_ECONOMY_ROOT/target/ce-audio"
    if ! bash "$COMPUTE_ECONOMY_ROOT/scripts/render-audio-candidates.sh"; then
      echo "Optional soundtrack render failed; continuing without music." >&2
    fi
    if command -v forge >/dev/null && [[ "${CE_BACKEND:-cargo}" == forge ]]; then
      forge build --locked
    else
      cargo build --locked
    fi
    exec target/debug/compute-economy-ui-spike "$@"
  ' playtest "$@"
