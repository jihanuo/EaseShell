#!/usr/bin/env bash
# Run only inside the workflow's Xvfb display and private D-Bus.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${EASE_DISPOSABLE_DESKTOP:-}" == 1 ]]
export EASE_PICKER_ROOT="$(mktemp -d "$RUNNER_TEMP/picker.XXXXXXXX")"
root="$EASE_PICKER_ROOT"
printf 'EaseShell preview' > "$root/sample file.txt"
openbox > "$root/openbox.log" 2>&1 &
wm=$!
probe=''
cleanup() {
  if [[ -n "$probe" ]]; then kill "$probe" 2>/dev/null || true; fi
  kill "$wm" 2>/dev/null || true
}
trap cleanup EXIT
timeout 35 gdbus introspect --session --dest org.freedesktop.portal.Desktop \
  --object-path /org/freedesktop/portal/desktop > "$root/interfaces"
grep -F 'org.freedesktop.portal.FileChooser' "$root/interfaces"
timeout 80 cargo test --locked -p easeshell --features custom-protocol --test linux_picker -- --ignored --nocapture &
probe=$!
focus_picker() {
  local window
  window=$(timeout 30 xdotool search --sync --onlyvisible --name "$1" | head -1) || {
    xdotool search --onlyvisible --name '.' getwindowname %@ || true
    return 1
  }
  xdotool windowactivate --sync "$window"
}
focus_picker 'EaseShell file probe'
xdotool key --clearmodifiers ctrl+l
xdotool type --delay 10 --clearmodifiers -- "$root/sample file.txt"
xdotool key Return
focus_picker 'EaseShell folder probe'
xdotool key Escape
wait "$probe"
probe=''
