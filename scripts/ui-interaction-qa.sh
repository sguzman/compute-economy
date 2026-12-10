#!/usr/bin/env bash
set -euo pipefail
export LIBGL_ALWAYS_SOFTWARE=1
mkdir -p screenshots
log=screenshots/interaction.log
export COMPUTE_ECONOMY_SAVE="$PWD/screenshots/interaction-session.ce"
export COMPUTE_ECONOMY_SETTINGS="$PWD/screenshots/interaction-settings.ce"
rm -f "$COMPUTE_ECONOMY_SAVE" "$COMPUTE_ECONOMY_SETTINGS"
# Exercise the real audio subprocess and raw PCM pipe without an audio device.
mock_audio=$(mktemp -d)
export CE_QA_AUDIO_LOG="$PWD/screenshots/audio-pcm.log"
rm -f "$CE_QA_AUDIO_LOG" "$CE_QA_AUDIO_LOG.pids"
cat > "$mock_audio/paplay" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
if [[ " $* " == *" --channels=2 "* ]]; then
  printf 'music-start\n' >> "$CE_QA_AUDIO_LOG"
  printf '%s\n' "$$" >> "$CE_QA_AUDIO_LOG.pids"
  exec ffmpeg -nostdin -v error -re -f s16le -ar 32000 -ac 2 -i pipe:0 -f null -
fi
bytes=$(wc -c)
printf '%s\n' "$bytes" >> "$CE_QA_AUDIO_LOG"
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
session_save() {
  click_control open-pause
  expect '^qa-screen: Paused$'
  click_control menu-save
  local saved_cursor=$cursor
  click_control menu-resume
  expect '^qa-screen: Playing$'
  cursor=$saved_cursor
}
session_load() {
  click_control open-pause
  expect '^qa-screen: Paused$'
  click_control menu-confirm-load
  click_control menu-load
}
open_settings() {
  click_control open-pause
  expect '^qa-screen: Paused$'
  click_control menu-settings
  expect '^qa-screen: Settings$'
}
close_settings() {
  click_control menu-back
  expect '^qa-screen: Paused$'
  click_control menu-resume
  expect '^qa-screen: Playing$'
}

bash ../../scripts/capture-ui.sh "$pid" screenshots/interaction-before.png
window=$(xdotool search --onlyvisible --pid "$pid" | head -n1)
xdotool windowfocus --sync "$window"
bash ../../scripts/capture-ui.sh "$pid" screenshots/title-menu.png
click_control menu-settings
expect '^qa-screen: Settings$'
click_control menu-music-toggle
expect '^qa-music-volume: 30$'
for _ in $(seq 1 40); do
  if [[ -s "$CE_QA_AUDIO_LOG.pids" ]]; then break; fi
  sleep 0.2
done
test -s "$CE_QA_AUDIO_LOG.pids"
music_pid=$(head -n1 "$CE_QA_AUDIO_LOG.pids")
kill -0 "$music_pid"
click_control menu-back
expect '^qa-screen: Title$'
click_control menu-help
expect '^qa-screen: Help$'
click_control menu-back
expect '^qa-screen: Title$'
click_control menu-new
expect '^qa-screen: NewGame$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/new-game-menu.png
click_control menu-sandbox
expect '^qa-scenario-start: Sandbox 0$'
expect '^qa-screen: Playing$'
expect '^qa-music-scene: Game$'
sleep 1.3
kill -0 "$music_pid"
test "$(wc -l < "$CE_QA_AUDIO_LOG.pids")" = 1
cursor=$(wc -l < "$log")
xdotool key Escape
expect '^qa-screen: Paused$'
wait_for '^qa-control: menu-resume [0-9]+ [0-9]+$' "$cursor"
sleep 0.35
bash ../../scripts/capture-ui.sh "$pid" screenshots/pause-menu.png
click_control menu-resume
expect '^qa-screen: Playing$'
echo 'Native cold startup title, settings, help and new-game selection passed.'
open_settings
kill -0 "$music_pid"
test "$(wc -l < "$CE_QA_AUDIO_LOG.pids")" = 1
bash ../../scripts/capture-ui.sh "$pid" screenshots/audio-settings.png
click_control menu-music-toggle
expect '^qa-music-volume: 0$'
for _ in $(seq 1 40); do
  if ! kill -0 "$music_pid" 2>/dev/null; then break; fi
  sleep 0.15
done
if kill -0 "$music_pid" 2>/dev/null; then echo 'Muted stereo stream failed to stop' >&2; exit 1; fi
test "$(wc -l < "$CE_QA_AUDIO_LOG.pids")" = 1
echo 'Native music opt-in, title-to-game scene change, pause/settings continuity and mute cleanup passed.'
click_control menu-sound
expect '^qa-sound: true$'
for _ in $(seq 1 30); do
  if [[ -f "$CE_QA_AUDIO_LOG" ]] && grep -qx 5760 "$CE_QA_AUDIO_LOG"; then break; fi
  sleep 0.2
done
grep -qx 5760 "$CE_QA_AUDIO_LOG"
# Enabled but idle must remain silent: no background loop or repeated cues.
idle_count=$(wc -l < "$CE_QA_AUDIO_LOG")
sleep 0.7
test "$(wc -l < "$CE_QA_AUDIO_LOG")" = "$idle_count"
click_control menu-sound
expect '^qa-sound: false$'
sleep 0.5
audio_count=$(wc -l < "$CE_QA_AUDIO_LOG")
sleep 0.5
test "$(wc -l < "$CE_QA_AUDIO_LOG")" = "$audio_count"
echo 'Native sound feedback delivered PCM to mock backend; muted output stopped.'
close_settings
# Check hover against actual control bounds, then move the pointer far away.
read -r x y < <(awk '$1=="qa-control:" && $2=="open-pause" { x=$3; y=$4 } END {print x,y}' "$log")
cursor=$(wc -l < "$log")
xdotool mousemove --window "$window" "$x" "$y"
expect '^qa-visual-hover: open-pause true$'
cursor=$(wc -l < "$log")
xdotool mousemove --window "$window" 1850 100
expect '^qa-visual-hover: open-pause false$'
click_control page-Guide
click_control guide-HQ
echo 'Native pointer hover and field manual navigation verified.'
click_control purchase-efficient
expect '^qa-capacity: 120$'
expect '^qa-facility-visible: facility-expanded$'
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
session_save
expect '^qa-save: 2$'
test -s "$COMPUTE_ECONOMY_SAVE"
click_control open-pause
expect '^qa-screen: Paused$'
click_control menu-title
expect '^qa-screen: Title$'
click_control menu-resume
expect '^qa-screen: Playing$'
click_control open-pause
expect '^qa-screen: Paused$'
click_control menu-title
expect '^qa-screen: Title$'
click_control menu-confirm-load
click_control menu-load
expect '^qa-menu-loaded: 2$'
click_control page-Finance
echo 'Native title resume and confirmed save loading passed.'
click_control repay
expect '^qa-debt: 0$'
session_load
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
open_settings
click_control menu-theme-Light
expect '^qa-theme: Light$'
click_control menu-density-S
expect '^qa-density: Standard$'
close_settings
bash ../../scripts/capture-ui.sh "$pid" screenshots/controls-light.png
open_settings
click_control menu-theme-Dark
expect '^qa-theme: Dark$'
click_control menu-density-C
expect '^qa-density: Compact$'
close_settings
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
session_save
expect '^qa-save: 30$'
session_load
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
    session_save
    expect '^qa-save: 12$'
    session_load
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
    session_save
    expect '^qa-save: 10$'
    session_load
    expect '^qa-load: 10 debt 0 samples 11$'
    click_control page-Overview
  fi
  outcome=$(awk '$1=="qa-outcome:" {last=$2} END {print last}' "$log")
  if [[ "$outcome" != Active ]]; then break; fi
done
[[ "$outcome" == Won ]]
echo "Native Consolidation won on day $day"
bash ../../scripts/capture-ui.sh "$pid" "screenshots/consolidation-outcome.png"

# Optional lesson operates the real sandbox after scenario regression tests.
click_control page-Mission
click_control confirm-restart
click_control start-sandbox
expect '^qa-scenario-start: Sandbox 0$'
click_control page-Guide
click_control lesson-start
expect '^qa-lesson: choose$'
click_control allocate-0
expect '^qa-lesson: settle$'
expect '^qa-allocation: 0$'
click_control advance
expect '^qa-day: 1$'
expect '^qa-lesson: review$'
bash ../../scripts/capture-ui.sh "$pid" screenshots/lesson-review.png
click_control lesson-exit
expect '^qa-lesson: off$'
echo 'Native optional lesson used real allocation and settlement, then dismissed.'
open_settings
click_control menu-theme-Light
expect '^qa-settings-written: Light Compact false$'
click_control menu-density-S
expect '^qa-settings-written: Light Standard false$'
grep -qx 'theme=Light' "$COMPUTE_ECONOMY_SETTINGS"
grep -qx 'density=Standard' "$COMPUTE_ECONOMY_SETTINGS"
kill "$pid"
wait "$pid" || true
target/debug/compute-economy-ui-spike --large --qa-trace >> "$log" 2>&1 &
pid=$!
cursor=$(wc -l < "$log")
wait_for '^qa-settings-start: Light Standard false$'
echo 'Native settings persisted across process restart.'
window=$(xdotool search --sync --onlyvisible --pid "$pid" | head -n1)
xdotool windowfocus --sync "$window"
click_control menu-new
expect '^qa-screen: NewGame$'
click_control menu-sandbox
expect '^qa-scenario-start: Sandbox 0$'
gcc -O2 ../../scripts/send-window-close.c -o "$mock_audio/send-window-close" -lX11
cursor=$(wc -l < "$log")
"$mock_audio/send-window-close" "$window"
expect '^qa-window-close-cancelled$'
expect '^qa-screen: Paused$'
wait_for '^qa-control: menu-resume [0-9]+ [0-9]+$' "$cursor"
kill -0 "$pid"
click_control menu-resume
expect '^qa-screen: Playing$'
click_control open-pause
expect '^qa-screen: Paused$'
click_control menu-confirm-load
click_control menu-quit
for _ in $(seq 1 30); do
  if ! kill -0 "$pid" 2>/dev/null; then break; fi
  sleep 0.2
done
if kill -0 "$pid" 2>/dev/null; then echo 'Confirmed Quit did not close the process' >&2; exit 1; fi
wait "$pid"
echo 'Native window-close guard preserved session; explicit confirmed Quit succeeded.'
