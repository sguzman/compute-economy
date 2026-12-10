#!/usr/bin/env bash
# Offline candidate audio render. Called by playtest and CI; no external downloads.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
out="${COMPUTE_ECONOMY_MUSIC:-$root/target/ce-audio}"
mkdir -p "$out"
fingerprint=$( { sha256sum research/audio/render-score.rs research/audio/meta-piano/*.ogg; rustc --version; ffmpeg -version | head -n1; } | sha256sum | cut -d' ' -f1)
if [[ -s "$out/01-latent-capital.wav" && -s "$out/02-quiet-infrastructure.wav" && -f "$out/source.sha" && "$(cat "$out/source.sha")" == "$fingerprint" ]]; then
  exit 0
fi
tmp=$(mktemp -d "$out/.render.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
rustc --edition=2024 -O research/audio/render-score.rs -o "$tmp/render"
"$tmp/render" research/audio/meta-piano "$tmp"
for name in 01-latent-capital 02-quiet-infrastructure; do
  ffmpeg -nostdin -v error -i "$tmp/$name.wav" -f null -
  mv "$tmp/$name.wav" "$out/$name.wav"
done
printf '%s\n' "$fingerprint" > "$tmp/source.sha"
mv "$tmp/source.sha" "$out/source.sha"
