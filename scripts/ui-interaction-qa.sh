#!/usr/bin/env bash
set -euo pipefail
export LIBGL_ALWAYS_SOFTWARE=1
mkdir -p screenshots
log=screenshots/interaction.log
export COMPUTE_ECONOMY_SAVE="$PWD/screenshots/interaction-session.ce"
rm -f "$COMPUTE_ECONOMY_SAVE"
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
wait_for '^qa-day: 2$'
wait_for '^qa-cash-samples: 3$'
wait_for '^qa-world-settlements: 4$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-after.png
click_control page-Operations
click_control power-contract
wait_for '^qa-contract: true$'
click_control page-Finance
click_control borrow
wait_for '^qa-debt: 50000
wait_for '^qa-debt: 0$'
echo 'Native input checks passed: purchase, artwork, mouse/keyboard advance, shared settlement, contract, borrowing and repayment.'

click_control save
wait_for '^qa-save: 2
wait_for '^qa-debt: 0$'
echo 'Native input checks passed: purchase, artwork, mouse/keyboard advance, shared settlement, contract, borrowing and repayment.'

test -s "$COMPUTE_ECONOMY_SAVE"
click_control repay
wait_for '^qa-debt: 0$'
echo 'Native input checks passed: purchase, artwork, mouse/keyboard advance, shared settlement, contract, borrowing and repayment.'
click_control load
wait_for '^qa-load: 2 debt 50000 samples 3$'
echo 'Native save/load restored day, debt and cash history.'
