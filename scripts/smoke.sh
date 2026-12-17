#!/usr/bin/env bash
set -euo pipefail
if (( $# == 0 )) || [[ ! -x $1 ]]; then
  echo 'Pass the path of an executable Linux build.' >&2
  exit 2
fi
if xdotool search --onlyvisible --name '^Arena Desktop$' >/dev/null; then
  echo 'Use a dedicated display or close other Arena Desktop windows first.' >&2
  exit 2
fi
profile=$(mktemp -d)
export XDG_DATA_HOME="$profile/data" XDG_CACHE_HOME="$profile/cache" XDG_CONFIG_HOME="$profile/config"
export GDK_BACKEND=x11
process=''
cleanup() {
  if [[ -n $process ]]; then kill "$process" 2>/dev/null || true; fi
  rm -rf -- "$profile"
}
trap cleanup EXIT

launch() {
  "$@" &
  process=$!
  local deadline=$((SECONDS + 45))
  until window=$(xdotool search --limit 1 --onlyvisible --name '^Arena Desktop$'); do
    if ! kill -0 "$process" 2>/dev/null || (( SECONDS >= deadline )); then
      echo 'Application exited early or React never signaled readiness.' >&2
      return 1
    fi
    sleep 0.2
  done
  timeout 5 xdotool windowfocus --sync "$window"
}

quit() {
  timeout 5 xdotool windowfocus --sync "$window"
  [[ $(xdotool getwindowfocus) == "$window" ]] || { echo 'Unexpected window focus' >&2; exit 1; }
  xdotool key ctrl+q
  timeout 15 tail --pid="$process" -f /dev/null
  wait "$process"
  process=''
}

geometry() {
  xdotool getwindowgeometry --shell "$window" | grep -E '^(WIDTH|HEIGHT)='
}

launch "$@"
if [[ -n ${SCREENSHOT_DIR:-} ]]; then
  for size in '640 480' '1160 800'; do
    read -r width height <<< "$size"
    timeout 5 xdotool windowsize --sync "$window" "$width" "$height"
    sleep 1
    screenshot="$SCREENSHOT_DIR/preferences-${width}x${height}.png"
    timeout 10 magick import -window "$window" "$screenshot"
    [[ $(magick identify -format '%wx%h' "$screenshot") == "${width}x${height}" ]]
  done
fi
timeout 5 xdotool windowsize --sync "$window" 912 648
sleep 1
expected=$(geometry)
[[ $expected == $'WIDTH=912\nHEIGHT=648' ]] || { echo "Resize failed: $expected" >&2; exit 1; }
quit
launch "$@"
actual=$(geometry)
[[ $actual == "$expected" ]] || { echo "Restoration failed: $actual" >&2; exit 1; }
quit
echo 'Desktop shell launched twice, restored size and exited cleanly.'
