#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
[[ "$(git branch --show-current)" == main ]] || { echo "Run from the main branch." >&2; exit 1; }
remote=$(git remote get-url --push origin)
remote=${remote%/}
case "$remote" in
  https://github.com/sguzman/compute-economy|https://github.com/sguzman/compute-economy.git|git@github.com:sguzman/compute-economy.git|ssh://git@github.com/sguzman/compute-economy.git) ;;
  *) echo "Unexpected origin: $remote" >&2; exit 1 ;;
esac
git diff --cached --quiet || { echo "Unrelated staged changes; refusing to commit." >&2; exit 1; }

archive="$HOME/Downloads/facility-assets.zip"
if [[ ! -f "$archive" ]]; then
  echo "Missing $archive; save the supplied ZIP there." >&2
  exit 1
fi
printf '%s  %s\n' 04ef338cea2068ff51bcf7b7f47e56e144d87c1ffc31aa0a7def45d3a26409b8 "$archive" | sha256sum -c -
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
unzip -q "$archive" -d "$tmp"
names=(facility-empty.png facility-compact.png facility-rack.png facility-expanded.png source-contact-sheet.png)
for name in "${names[@]}"; do
  src="$tmp/assets/facility/$name"
  dst="assets/facility/$name"
  [[ -f "$src" ]] || { echo "Missing $name in archive" >&2; exit 1; }
  if [[ -e "$dst" || -L "$dst" ]]; then
    [[ -f "$dst" && ! -L "$dst" ]] && cmp -s "$src" "$dst" || { echo "Refusing to overwrite $dst" >&2; exit 1; }
  fi
done
mkdir -p assets/facility
for name in "${names[@]}"; do
  cp "$tmp/assets/facility/$name" "assets/facility/$name"
  git add -- "assets/facility/$name"
done
if ! git diff --cached --quiet; then
  git commit -m "C02: import original facility progression artwork"
fi
git push origin main
echo "Artwork imported and pushed. Commit: $(git rev-parse HEAD)"
