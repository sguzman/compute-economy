#!/usr/bin/env bash
set -euo pipefail
export LIBGL_ALWAYS_SOFTWARE=1
mkdir -p screenshots
log=screenshots/small-window.log
export COMPUTE_ECONOMY_SAVE="$PWD/screenshots/small-window.ce"
target/debug/compute-economy-ui-spike --small --compact --qa-trace > "$log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
wait_for() {
  local pattern=$1 start=${2:-0}
  for _ in $(seq 1 40); do
    kill -0 "$pid"
    if tail -n "+$((start + 1))" "$log" | grep -E "$pattern" >/dev/null; then return 0; fi
    sleep 0.2
  done
  tail -n 80 "$log" >&2
  echo "Missing small-window evidence: $pattern" >&2
  return 1
}
click_control() {
  wait_for "^qa-control: $1 [0-9]+ [0-9]+$"
  sleep 0.3
  read -r x y < <(awk -v name="$1" '$1=="qa-control:" && $2==name { x=$3; y=$4 } END {print x,y}' "$log")
  cursor=$(wc -l < "$log")
  xdotool mousemove --window "$window" "$x" "$y" click 1
}
bash ../../scripts/capture-ui.sh "$pid" screenshots/small-startup.png
window=$(xdotool search --onlyvisible --pid "$pid" | head -n1)
xdotool windowfocus --sync "$window"
bash ../../scripts/capture-ui.sh "$pid" screenshots/small-title.png
click_control menu-new
wait_for '^qa-screen: NewGame$' "$cursor"
click_control menu-sandbox
wait_for '^qa-scenario-start: Sandbox 0$' "$cursor"
bash ../../scripts/capture-ui.sh "$pid" screenshots/small-hq.png
click_control purchase-efficient
wait_for '^qa-capacity: 120$' "$cursor"
click_control advance
wait_for '^qa-day: 1$' "$cursor"
click_control page-Markets
click_control coin-Buy
wait_for '^qa-coins: 10$' "$cursor"
click_control coin-Sell
wait_for '^qa-coins: 0$' "$cursor"
for page in Operations Markets Finance Companies News Mission Overview; do
  click_control "page-$page"
  sleep 0.4
  bash ../../scripts/capture-ui.sh "$pid" "screenshots/small-$page.png"
done
echo 'Small-window native purchase, settlement, trade and page navigation passed.'
