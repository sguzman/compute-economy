#!/usr/bin/env bash
set -euo pipefail
export LIBGL_ALWAYS_SOFTWARE=1
mkdir -p screenshots
log=screenshots/interaction.log
export COMPUTE_ECONOMY_SAVE="$PWD/screenshots/interaction-session.ce"
rm -f "$COMPUTE_ECONOMY_SAVE"
# Exercise the real audio subprocess and raw PCM pipe without an audio device.
mock_audio=$(mktemp -d)
export CE_QA_AUDIO_LOG="$PWD/screenshots/audio-pcm.log"
rm -f "$CE_QA_AUDIO_LOG"
cat > "$mock_audio/paplay" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
bytes=$(wc -c)
printf '%s\n' "$bytes" >> "$CE_QA_AUDIO_LOG"
sleep 0.15
MOCK
chmod +x "$mock_audio/paplay"
export PATH="$mock_audio:$PATH"
target/debug/compute-economy-ui-spike --large --compact --qa-trace > "$log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$mock_audio"' EXIT

cursor=0
wait_for() {
  local pattern=$1 start=${2:-0}
  for _ in $(seq 1 30); do
    kill -0 "$pid"
    if tail -n "+$((start + 1))" "$log" | grep -E "$pattern" >/dev/null; then return 0; fi
    sleep 0.2
  done
  tail -n 100 "$log" >&2
  echo "Missing QA evidence after line $start: $pattern" >&2
  return 1
}
click_control() {
  wait_for "^qa-control: $1 [0-9]+ [0-9]+$"
  # Allow the layout to settle after the previous action's state change.
  sleep 0.25
  read -r x y < <(awk -v name="$1" '$1=="qa-control:" && $2==name { x=$3; y=$4 } END {print x,y}' "$log")
  cursor=$(wc -l < "$log")
  xdotool mousemove --window "$window" "$x" "$y" click 1
}
expect() {
  wait_for "$1" "$cursor"
}

bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-before.png
window=$(xdotool search --onlyvisible --pid "$pid" | head -n1)
xdotool windowfocus --sync "$window"
click_control sound
expect '^qa-sound: true
expect '^qa-capacity: 120$'
expect '^facility-texture-loaded: facility-expanded$'
click_control advance
expect '^qa-day: 1$'
cursor=$(wc -l < "$log")
xdotool key space
expect '^qa-day: 2$'
expect '^qa-cash-samples: 3$'
expect '^qa-world-settlements: 4$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-after.png
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Finance
click_control borrow
expect '^qa-debt: 50000$'
click_control save
expect '^qa-save: 2$'
test -s "$COMPUTE_ECONOMY_SAVE"
click_control repay
expect '^qa-debt: 0$'
click_control load
expect '^qa-load: 2 debt 50000 samples 3$'
echo 'Native save/load restored day, debt and cash history.'

# Instrumentation acceptance: operate the custom controls, not just presets.
click_control loan-plus
expect '^qa-loan-order: 600$'
click_control loan-minus
expect '^qa-loan-order: 500$'
click_control page-Markets
click_control coin-plus
expect '^qa-order-quantity: 20$'
click_control coin-minus
expect '^qa-order-quantity: 10$'
click_control retain-coins
expect '^qa-retain: true$'
click_control retain-coins
expect '^qa-retain: false$'
click_control page-Operations
click_control agent-slider
expect '^qa-fader-agents: [1-9][0-9]*$'
agent=$(awk '$1=="qa-fader-agents:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-agents: $((agent-1))$"
click_control agents-0
expect '^qa-agents: 0$'
click_control page-Overview
click_control allocation-fader
expect '^qa-fader-allocation: [1-9][0-9]*$'
allocation=$(awk '$1=="qa-fader-allocation:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-allocation: $((allocation-1))$"
click_control allocate-50
expect '^qa-allocation: 50$'
click_control theme-Light
expect '^qa-theme: Light$'
click_control density-S
expect '^qa-density: Standard$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/controls-light.png
click_control theme-Dark
expect '^qa-theme: Dark$'
click_control density-C
expect '^qa-density: Compact$'
echo 'Native custom faders, keyboard adjustment, toggles, steppers, theme and density verified.'

click_control page-Mission
click_control confirm-restart
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
for day in $(seq 1 30); do
  click_control advance
  expect "^qa-day: $day$"
done
expect '^qa-outcome: Lost$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/mission-outcome.png
click_control save
expect '^qa-save: 30$'
click_control load
expect '^qa-load: 30 debt 0 samples 31$'
echo 'Native mission reached its deadline, failed as expected, and restored terminal save.'

click_control page-Mission
click_control confirm-restart
# Start Bootstrap again, then exercise actual clock without manual advancement.
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
click_control clock-rapid
expect '^qa-clock: clock-rapid$'
expect '^qa-day: 1$'
click_control clock-pause
expect '^qa-clock: clock-pause$'
sleep 2
if tail -n "+$((cursor + 1))" "$log" | grep -E '^qa-day: [0-9]+$' >/dev/null; then
  echo "Unexpected settlement while paused" >&2
  exit 1
fi
echo 'Native automatic clock and pause verified.'

# Play a second mission using only information available in the actual HQ.
click_control purchase-efficient
expect '^qa-capacity: 60$'
click_control page-Operations
click_control agents-10
expect '^qa-agents: 10$'
click_control page-Overview
for day in $(seq 2 30); do
  sleep 0.3
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
  click_control advance
  expect "^qa-day: $day$"
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won || "$outcome" == Lost ]]
echo "Native visible-forecast Bootstrap policy finished: $outcome on day $day"
bash ../../scripts/capture-ui.sh "$pid" screenshots/forecast-mission-outcome.png

# Both new scenarios use normal UI controls, not test-only game commands.
choose_forecast() {
  sleep 0.25
  local best
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
}
click_control page-Mission
click_control confirm-restart
click_control start-shock
expect '^qa-scenario-start: MarketShock 0$'
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Overview
for day in $(seq 1 40); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  if [[ "$day" == 7 ]]; then
    expect '^qa-shock: true$'
    bash ../../scripts/capture-ui.sh "$pid" screenshots/shock-active.png
  fi
  if [[ "$day" == 12 ]]; then
    click_control save
    expect '^qa-save: 12$'
    click_control load
    expect '^qa-load: 12 debt 0 samples 13$'
    click_control page-Overview
  fi
  if [[ "$day" == 21 ]]; then expect '^qa-shock: false$'; fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Market Shock won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/shock-outcome.png"
click_control page-Mission
click_control confirm-restart
click_control start-consolidation
expect '^qa-scenario-start: Consolidation 0$'
click_control page-Companies
click_control review-acquire-2
click_control confirm-acquire-2
expect '^qa-acquired: 2$'
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-owned.png"
click_control page-Overview
for day in $(seq 1 180); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  expect '^qa-owned: 1$'
  if [[ "$day" == 10 ]]; then
    click_control save
    expect '^qa-save: 10$'
    click_control load
    expect '^qa-load: 10 debt 0 samples 11$'
    click_control page-Overview
  fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Consolidation won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-outcome.png"

click_control ambience
expect '^qa-ambience: true
expect '^qa-capacity: 120$'
expect '^facility-texture-loaded: facility-expanded$'
click_control advance
expect '^qa-day: 1$'
cursor=$(wc -l < "$log")
xdotool key space
expect '^qa-day: 2$'
expect '^qa-cash-samples: 3$'
expect '^qa-world-settlements: 4$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-after.png
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Finance
click_control borrow
expect '^qa-debt: 50000$'
click_control save
expect '^qa-save: 2$'
test -s "$COMPUTE_ECONOMY_SAVE"
click_control repay
expect '^qa-debt: 0$'
click_control load
expect '^qa-load: 2 debt 50000 samples 3$'
echo 'Native save/load restored day, debt and cash history.'

# Instrumentation acceptance: operate the custom controls, not just presets.
click_control loan-plus
expect '^qa-loan-order: 600$'
click_control loan-minus
expect '^qa-loan-order: 500$'
click_control page-Markets
click_control coin-plus
expect '^qa-order-quantity: 20$'
click_control coin-minus
expect '^qa-order-quantity: 10$'
click_control retain-coins
expect '^qa-retain: true$'
click_control retain-coins
expect '^qa-retain: false$'
click_control page-Operations
click_control agent-slider
expect '^qa-fader-agents: [1-9][0-9]*$'
agent=$(awk '$1=="qa-fader-agents:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-agents: $((agent-1))$"
click_control agents-0
expect '^qa-agents: 0$'
click_control page-Overview
click_control allocation-fader
expect '^qa-fader-allocation: [1-9][0-9]*$'
allocation=$(awk '$1=="qa-fader-allocation:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-allocation: $((allocation-1))$"
click_control allocate-50
expect '^qa-allocation: 50$'
click_control theme-Light
expect '^qa-theme: Light$'
click_control density-S
expect '^qa-density: Standard$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/controls-light.png
click_control theme-Dark
expect '^qa-theme: Dark$'
click_control density-C
expect '^qa-density: Compact$'
echo 'Native custom faders, keyboard adjustment, toggles, steppers, theme and density verified.'

click_control page-Mission
click_control confirm-restart
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
for day in $(seq 1 30); do
  click_control advance
  expect "^qa-day: $day$"
done
expect '^qa-outcome: Lost$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/mission-outcome.png
click_control save
expect '^qa-save: 30$'
click_control load
expect '^qa-load: 30 debt 0 samples 31$'
echo 'Native mission reached its deadline, failed as expected, and restored terminal save.'

click_control page-Mission
click_control confirm-restart
# Start Bootstrap again, then exercise actual clock without manual advancement.
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
click_control clock-rapid
expect '^qa-clock: clock-rapid$'
expect '^qa-day: 1$'
click_control clock-pause
expect '^qa-clock: clock-pause$'
sleep 2
if tail -n "+$((cursor + 1))" "$log" | grep -E '^qa-day: [0-9]+$' >/dev/null; then
  echo "Unexpected settlement while paused" >&2
  exit 1
fi
echo 'Native automatic clock and pause verified.'

# Play a second mission using only information available in the actual HQ.
click_control purchase-efficient
expect '^qa-capacity: 60$'
click_control page-Operations
click_control agents-10
expect '^qa-agents: 10$'
click_control page-Overview
for day in $(seq 2 30); do
  sleep 0.3
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
  click_control advance
  expect "^qa-day: $day$"
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won || "$outcome" == Lost ]]
echo "Native visible-forecast Bootstrap policy finished: $outcome on day $day"
bash ../../scripts/capture-ui.sh "$pid" screenshots/forecast-mission-outcome.png

# Both new scenarios use normal UI controls, not test-only game commands.
choose_forecast() {
  sleep 0.25
  local best
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
}
click_control page-Mission
click_control confirm-restart
click_control start-shock
expect '^qa-scenario-start: MarketShock 0$'
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Overview
for day in $(seq 1 40); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  if [[ "$day" == 7 ]]; then
    expect '^qa-shock: true$'
    bash ../../scripts/capture-ui.sh "$pid" screenshots/shock-active.png
  fi
  if [[ "$day" == 12 ]]; then
    click_control save
    expect '^qa-save: 12$'
    click_control load
    expect '^qa-load: 12 debt 0 samples 13$'
    click_control page-Overview
  fi
  if [[ "$day" == 21 ]]; then expect '^qa-shock: false$'; fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Market Shock won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/shock-outcome.png"
click_control page-Mission
click_control confirm-restart
click_control start-consolidation
expect '^qa-scenario-start: Consolidation 0$'
click_control page-Companies
click_control review-acquire-2
click_control confirm-acquire-2
expect '^qa-acquired: 2$'
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-owned.png"
click_control page-Overview
for day in $(seq 1 180); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  expect '^qa-owned: 1$'
  if [[ "$day" == 10 ]]; then
    click_control save
    expect '^qa-save: 10$'
    click_control load
    expect '^qa-load: 10 debt 0 samples 11$'
    click_control page-Overview
  fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Consolidation won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-outcome.png"

for _ in $(seq 1 30); do
  if [[ -f "$CE_QA_AUDIO_LOG" ]] && grep -qx 144000 "$CE_QA_AUDIO_LOG"; then break; fi
  sleep 0.2
done
grep -qx 5760 "$CE_QA_AUDIO_LOG"
grep -qx 144000 "$CE_QA_AUDIO_LOG"
click_control ambience
expect '^qa-ambience: false
expect '^qa-capacity: 120$'
expect '^facility-texture-loaded: facility-expanded$'
click_control advance
expect '^qa-day: 1$'
cursor=$(wc -l < "$log")
xdotool key space
expect '^qa-day: 2$'
expect '^qa-cash-samples: 3$'
expect '^qa-world-settlements: 4$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-after.png
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Finance
click_control borrow
expect '^qa-debt: 50000$'
click_control save
expect '^qa-save: 2$'
test -s "$COMPUTE_ECONOMY_SAVE"
click_control repay
expect '^qa-debt: 0$'
click_control load
expect '^qa-load: 2 debt 50000 samples 3$'
echo 'Native save/load restored day, debt and cash history.'

# Instrumentation acceptance: operate the custom controls, not just presets.
click_control loan-plus
expect '^qa-loan-order: 600$'
click_control loan-minus
expect '^qa-loan-order: 500$'
click_control page-Markets
click_control coin-plus
expect '^qa-order-quantity: 20$'
click_control coin-minus
expect '^qa-order-quantity: 10$'
click_control retain-coins
expect '^qa-retain: true$'
click_control retain-coins
expect '^qa-retain: false$'
click_control page-Operations
click_control agent-slider
expect '^qa-fader-agents: [1-9][0-9]*$'
agent=$(awk '$1=="qa-fader-agents:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-agents: $((agent-1))$"
click_control agents-0
expect '^qa-agents: 0$'
click_control page-Overview
click_control allocation-fader
expect '^qa-fader-allocation: [1-9][0-9]*$'
allocation=$(awk '$1=="qa-fader-allocation:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-allocation: $((allocation-1))$"
click_control allocate-50
expect '^qa-allocation: 50$'
click_control theme-Light
expect '^qa-theme: Light$'
click_control density-S
expect '^qa-density: Standard$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/controls-light.png
click_control theme-Dark
expect '^qa-theme: Dark$'
click_control density-C
expect '^qa-density: Compact$'
echo 'Native custom faders, keyboard adjustment, toggles, steppers, theme and density verified.'

click_control page-Mission
click_control confirm-restart
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
for day in $(seq 1 30); do
  click_control advance
  expect "^qa-day: $day$"
done
expect '^qa-outcome: Lost$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/mission-outcome.png
click_control save
expect '^qa-save: 30$'
click_control load
expect '^qa-load: 30 debt 0 samples 31$'
echo 'Native mission reached its deadline, failed as expected, and restored terminal save.'

click_control page-Mission
click_control confirm-restart
# Start Bootstrap again, then exercise actual clock without manual advancement.
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
click_control clock-rapid
expect '^qa-clock: clock-rapid$'
expect '^qa-day: 1$'
click_control clock-pause
expect '^qa-clock: clock-pause$'
sleep 2
if tail -n "+$((cursor + 1))" "$log" | grep -E '^qa-day: [0-9]+$' >/dev/null; then
  echo "Unexpected settlement while paused" >&2
  exit 1
fi
echo 'Native automatic clock and pause verified.'

# Play a second mission using only information available in the actual HQ.
click_control purchase-efficient
expect '^qa-capacity: 60$'
click_control page-Operations
click_control agents-10
expect '^qa-agents: 10$'
click_control page-Overview
for day in $(seq 2 30); do
  sleep 0.3
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
  click_control advance
  expect "^qa-day: $day$"
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won || "$outcome" == Lost ]]
echo "Native visible-forecast Bootstrap policy finished: $outcome on day $day"
bash ../../scripts/capture-ui.sh "$pid" screenshots/forecast-mission-outcome.png

# Both new scenarios use normal UI controls, not test-only game commands.
choose_forecast() {
  sleep 0.25
  local best
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
}
click_control page-Mission
click_control confirm-restart
click_control start-shock
expect '^qa-scenario-start: MarketShock 0$'
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Overview
for day in $(seq 1 40); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  if [[ "$day" == 7 ]]; then
    expect '^qa-shock: true$'
    bash ../../scripts/capture-ui.sh "$pid" screenshots/shock-active.png
  fi
  if [[ "$day" == 12 ]]; then
    click_control save
    expect '^qa-save: 12$'
    click_control load
    expect '^qa-load: 12 debt 0 samples 13$'
    click_control page-Overview
  fi
  if [[ "$day" == 21 ]]; then expect '^qa-shock: false$'; fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Market Shock won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/shock-outcome.png"
click_control page-Mission
click_control confirm-restart
click_control start-consolidation
expect '^qa-scenario-start: Consolidation 0$'
click_control page-Companies
click_control review-acquire-2
click_control confirm-acquire-2
expect '^qa-acquired: 2$'
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-owned.png"
click_control page-Overview
for day in $(seq 1 180); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  expect '^qa-owned: 1$'
  if [[ "$day" == 10 ]]; then
    click_control save
    expect '^qa-save: 10$'
    click_control load
    expect '^qa-load: 10 debt 0 samples 11$'
    click_control page-Overview
  fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Consolidation won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-outcome.png"

click_control sound
expect '^qa-sound: false
expect '^qa-capacity: 120$'
expect '^facility-texture-loaded: facility-expanded$'
click_control advance
expect '^qa-day: 1$'
cursor=$(wc -l < "$log")
xdotool key space
expect '^qa-day: 2$'
expect '^qa-cash-samples: 3$'
expect '^qa-world-settlements: 4$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-after.png
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Finance
click_control borrow
expect '^qa-debt: 50000$'
click_control save
expect '^qa-save: 2$'
test -s "$COMPUTE_ECONOMY_SAVE"
click_control repay
expect '^qa-debt: 0$'
click_control load
expect '^qa-load: 2 debt 50000 samples 3$'
echo 'Native save/load restored day, debt and cash history.'

# Instrumentation acceptance: operate the custom controls, not just presets.
click_control loan-plus
expect '^qa-loan-order: 600$'
click_control loan-minus
expect '^qa-loan-order: 500$'
click_control page-Markets
click_control coin-plus
expect '^qa-order-quantity: 20$'
click_control coin-minus
expect '^qa-order-quantity: 10$'
click_control retain-coins
expect '^qa-retain: true$'
click_control retain-coins
expect '^qa-retain: false$'
click_control page-Operations
click_control agent-slider
expect '^qa-fader-agents: [1-9][0-9]*$'
agent=$(awk '$1=="qa-fader-agents:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-agents: $((agent-1))$"
click_control agents-0
expect '^qa-agents: 0$'
click_control page-Overview
click_control allocation-fader
expect '^qa-fader-allocation: [1-9][0-9]*$'
allocation=$(awk '$1=="qa-fader-allocation:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-allocation: $((allocation-1))$"
click_control allocate-50
expect '^qa-allocation: 50$'
click_control theme-Light
expect '^qa-theme: Light$'
click_control density-S
expect '^qa-density: Standard$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/controls-light.png
click_control theme-Dark
expect '^qa-theme: Dark$'
click_control density-C
expect '^qa-density: Compact$'
echo 'Native custom faders, keyboard adjustment, toggles, steppers, theme and density verified.'

click_control page-Mission
click_control confirm-restart
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
for day in $(seq 1 30); do
  click_control advance
  expect "^qa-day: $day$"
done
expect '^qa-outcome: Lost$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/mission-outcome.png
click_control save
expect '^qa-save: 30$'
click_control load
expect '^qa-load: 30 debt 0 samples 31$'
echo 'Native mission reached its deadline, failed as expected, and restored terminal save.'

click_control page-Mission
click_control confirm-restart
# Start Bootstrap again, then exercise actual clock without manual advancement.
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
click_control clock-rapid
expect '^qa-clock: clock-rapid$'
expect '^qa-day: 1$'
click_control clock-pause
expect '^qa-clock: clock-pause$'
sleep 2
if tail -n "+$((cursor + 1))" "$log" | grep -E '^qa-day: [0-9]+$' >/dev/null; then
  echo "Unexpected settlement while paused" >&2
  exit 1
fi
echo 'Native automatic clock and pause verified.'

# Play a second mission using only information available in the actual HQ.
click_control purchase-efficient
expect '^qa-capacity: 60$'
click_control page-Operations
click_control agents-10
expect '^qa-agents: 10$'
click_control page-Overview
for day in $(seq 2 30); do
  sleep 0.3
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
  click_control advance
  expect "^qa-day: $day$"
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won || "$outcome" == Lost ]]
echo "Native visible-forecast Bootstrap policy finished: $outcome on day $day"
bash ../../scripts/capture-ui.sh "$pid" screenshots/forecast-mission-outcome.png

# Both new scenarios use normal UI controls, not test-only game commands.
choose_forecast() {
  sleep 0.25
  local best
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
}
click_control page-Mission
click_control confirm-restart
click_control start-shock
expect '^qa-scenario-start: MarketShock 0$'
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Overview
for day in $(seq 1 40); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  if [[ "$day" == 7 ]]; then
    expect '^qa-shock: true$'
    bash ../../scripts/capture-ui.sh "$pid" screenshots/shock-active.png
  fi
  if [[ "$day" == 12 ]]; then
    click_control save
    expect '^qa-save: 12$'
    click_control load
    expect '^qa-load: 12 debt 0 samples 13$'
    click_control page-Overview
  fi
  if [[ "$day" == 21 ]]; then expect '^qa-shock: false$'; fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Market Shock won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/shock-outcome.png"
click_control page-Mission
click_control confirm-restart
click_control start-consolidation
expect '^qa-scenario-start: Consolidation 0$'
click_control page-Companies
click_control review-acquire-2
click_control confirm-acquire-2
expect '^qa-acquired: 2$'
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-owned.png"
click_control page-Overview
for day in $(seq 1 180); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  expect '^qa-owned: 1$'
  if [[ "$day" == 10 ]]; then
    click_control save
    expect '^qa-save: 10$'
    click_control load
    expect '^qa-load: 10 debt 0 samples 11$'
    click_control page-Overview
  fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Consolidation won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-outcome.png"

sleep 0.5
audio_count=$(wc -l < "$CE_QA_AUDIO_LOG")
sleep 0.5
test "$(wc -l < "$CE_QA_AUDIO_LOG")" = "$audio_count"
echo 'Native sound and ambience controls delivered PCM to mock backend; muted output stopped.'
click_control purchase-efficient
expect '^qa-capacity: 120$'
expect '^facility-texture-loaded: facility-expanded$'
click_control advance
expect '^qa-day: 1$'
cursor=$(wc -l < "$log")
xdotool key space
expect '^qa-day: 2$'
expect '^qa-cash-samples: 3$'
expect '^qa-world-settlements: 4$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-after.png
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Finance
click_control borrow
expect '^qa-debt: 50000$'
click_control save
expect '^qa-save: 2$'
test -s "$COMPUTE_ECONOMY_SAVE"
click_control repay
expect '^qa-debt: 0$'
click_control load
expect '^qa-load: 2 debt 50000 samples 3$'
echo 'Native save/load restored day, debt and cash history.'

# Instrumentation acceptance: operate the custom controls, not just presets.
click_control loan-plus
expect '^qa-loan-order: 600$'
click_control loan-minus
expect '^qa-loan-order: 500$'
click_control page-Markets
click_control coin-plus
expect '^qa-order-quantity: 20$'
click_control coin-minus
expect '^qa-order-quantity: 10$'
click_control retain-coins
expect '^qa-retain: true$'
click_control retain-coins
expect '^qa-retain: false$'
click_control page-Operations
click_control agent-slider
expect '^qa-fader-agents: [1-9][0-9]*$'
agent=$(awk '$1=="qa-fader-agents:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-agents: $((agent-1))$"
click_control agents-0
expect '^qa-agents: 0$'
click_control page-Overview
click_control allocation-fader
expect '^qa-fader-allocation: [1-9][0-9]*$'
allocation=$(awk '$1=="qa-fader-allocation:" {last=$2} END {print last}' "$log")
cursor=$(wc -l < "$log")
xdotool key Left
expect "^qa-fader-allocation: $((allocation-1))$"
click_control allocate-50
expect '^qa-allocation: 50$'
click_control theme-Light
expect '^qa-theme: Light$'
click_control density-S
expect '^qa-density: Standard$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/controls-light.png
click_control theme-Dark
expect '^qa-theme: Dark$'
click_control density-C
expect '^qa-density: Compact$'
echo 'Native custom faders, keyboard adjustment, toggles, steppers, theme and density verified.'

click_control page-Mission
click_control confirm-restart
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
for day in $(seq 1 30); do
  click_control advance
  expect "^qa-day: $day$"
done
expect '^qa-outcome: Lost$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/mission-outcome.png
click_control save
expect '^qa-save: 30$'
click_control load
expect '^qa-load: 30 debt 0 samples 31$'
echo 'Native mission reached its deadline, failed as expected, and restored terminal save.'

click_control page-Mission
click_control confirm-restart
# Start Bootstrap again, then exercise actual clock without manual advancement.
click_control start-bootstrap
expect '^qa-bootstrap-start: 0$'
click_control clock-rapid
expect '^qa-clock: clock-rapid$'
expect '^qa-day: 1$'
click_control clock-pause
expect '^qa-clock: clock-pause$'
sleep 2
if tail -n "+$((cursor + 1))" "$log" | grep -E '^qa-day: [0-9]+$' >/dev/null; then
  echo "Unexpected settlement while paused" >&2
  exit 1
fi
echo 'Native automatic clock and pause verified.'

# Play a second mission using only information available in the actual HQ.
click_control purchase-efficient
expect '^qa-capacity: 60$'
click_control page-Operations
click_control agents-10
expect '^qa-agents: 10$'
click_control page-Overview
for day in $(seq 2 30); do
  sleep 0.3
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
  click_control advance
  expect "^qa-day: $day$"
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won || "$outcome" == Lost ]]
echo "Native visible-forecast Bootstrap policy finished: $outcome on day $day"
bash ../../scripts/capture-ui.sh "$pid" screenshots/forecast-mission-outcome.png

# Both new scenarios use normal UI controls, not test-only game commands.
choose_forecast() {
  sleep 0.25
  local best
  best=$(awk '$1=="qa-plan:" {v[$2]=$3} END {for (p in v) if (!found || v[p]>max) {found=1; max=v[p]; best=p}; if(found) print best}' "$log")
  test -n "$best"
  click_control "allocate-$best"
  expect "^qa-allocation: $best$"
}
click_control page-Mission
click_control confirm-restart
click_control start-shock
expect '^qa-scenario-start: MarketShock 0$'
click_control page-Operations
click_control power-contract
expect '^qa-contract: true$'
click_control page-Overview
for day in $(seq 1 40); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  if [[ "$day" == 7 ]]; then
    expect '^qa-shock: true$'
    bash ../../scripts/capture-ui.sh "$pid" screenshots/shock-active.png
  fi
  if [[ "$day" == 12 ]]; then
    click_control save
    expect '^qa-save: 12$'
    click_control load
    expect '^qa-load: 12 debt 0 samples 13$'
    click_control page-Overview
  fi
  if [[ "$day" == 21 ]]; then expect '^qa-shock: false$'; fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Market Shock won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/shock-outcome.png"
click_control page-Mission
click_control confirm-restart
click_control start-consolidation
expect '^qa-scenario-start: Consolidation 0$'
click_control page-Companies
click_control review-acquire-2
click_control confirm-acquire-2
expect '^qa-acquired: 2$'
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-owned.png"
click_control page-Overview
for day in $(seq 1 180); do
  choose_forecast
  click_control advance
  expect "^qa-day: $day$"
  expect '^qa-owned: 1$'
  if [[ "$day" == 10 ]]; then
    click_control save
    expect '^qa-save: 10$'
    click_control load
    expect '^qa-load: 10 debt 0 samples 11$'
    click_control page-Overview
  fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Consolidation won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-outcome.png"
