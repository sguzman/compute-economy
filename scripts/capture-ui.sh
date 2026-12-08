#!/usr/bin/env bash
# Run inside Xvfb after starting the application.
set -euo pipefail
pid="$1"
out="$2"
for attempt in $(seq 1 20); do
  kill -0 "$pid"
  if import -window root "$out"; then
    colors=$(identify -format '%k' "$out")
    if [[ "$colors" =~ ^[0-9]+$ ]] && (( colors >= 100 )); then
      printf 'capture-ready: %s (%s colors)\n' "$out" "$colors"
      exit 0
    fi
  fi
  sleep 1
done
echo "No nonblank graphical capture after 20 attempts: $out" >&2
exit 1
