#!/usr/bin/env bash
set -euo pipefail
export LIBGL_ALWAYS_SOFTWARE=1
mkdir -p screenshots
log=screenshots/interaction.log
target/debug/compute-economy-ui-spike --large --compact --qa-trace > "$log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT

wait_for() {
  for _ in $(seq 1 25); do
    kill -0 "$pid"
    if grep -Eq "$1" "$log"; then return 0; fi
    sleep 0.4
  done
  cat "$log" >&2
  echo "Missing QA evidence: $1" >&2
  return 1
}
click_control() {
  wait_for "^qa-control: $1 [0-9]+ [0-9]+$"
  read -r x y < <(awk -v name="$1" '$1=="qa-control:" && $2==name { x=$3; y=$4 } END {print x,y}' "$log")
  xdotool mousemove --window "$window" "$x" "$y" click 1
}
bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-before.png
window=$(xdotool search --onlyvisible --pid "$pid" | head -n1)
xdotool windowfocus --sync "$window"
click_control purchase-efficient
wait_for '^qa-capacity: 120$'
wait_for '^facility-texture-loaded: facility-expanded$'
click_control advance
wait_for '^qa-day: 1$'
xdotool key space
wait_for '^qa-day: 2
bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-after.png
echo 'Native input checks passed: purchase, artwork transition, mouse advance, keyboard advance.'

wait_for '^qa-cash-samples: 3
bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-after.png
echo 'Native input checks passed: purchase, artwork transition, mouse advance, keyboard advance.'

bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-after.png
echo 'Native input checks passed: purchase, artwork transition, mouse advance, keyboard advance.'
