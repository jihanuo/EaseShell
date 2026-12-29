#!/usr/bin/env bash
# Run through Xvfb + a private D-Bus session, never on a user's desktop.
set -euo pipefail
[[ "$GITHUB_ACTIONS" == true && "$EASE_DISPOSABLE_DESKTOP" == 1 ]]
[[ "$1" == nautilus || "$1" == dolphin ]]
export EASE_MANAGER_ROOT="$(mktemp -d "$RUNNER_TEMP/manager.XXXXXXXX")"
root="$EASE_MANAGER_ROOT"
export LC_ALL=C.UTF-8 QT_QPA_PLATFORM=xcb GDK_BACKEND=x11 NO_AT_BRIDGE=1
mkdir -p "$root/EaseSample/folder" "$root/EaseResult"
printf 'EaseShell test\n' > "$root/EaseSample/测试 样本.txt"
printf 'nested' > "$root/EaseSample/folder/nested"
touch "$root/EaseSample/empty"
openbox >"$root/openbox.log" 2>&1 &
wm=$!
sleep 1
"$1" "$root/EaseSample" > "$root/manager.log" 2>&1 &
app=$!
trap 'kill "$app" "$wm" 2>/dev/null || true' EXIT
wait_file() {
    for i in {1..120}; do
        if [[ -e "$root/$1" ]]; then return; fi
        if ! kill -0 "$probe" 2>/dev/null; then break; fi
        sleep 0.25
    done
    echo "No $1 marker for manager $manager"
    xdotool getactivewindow getwindowname || true
    timeout 3 xclip -selection clipboard -out -target TARGETS || true
    tail -n 12 "$root/manager.log"
    xdotool search --onlyvisible --name '.' getwindowname %@ || true
    exit 1
}
manager=$1
window=$(timeout 25 xdotool search --sync --onlyvisible --name EaseSample | head -1) || {
    tail -n 12 "$root/manager.log"
    xdotool search --onlyvisible --name '.' getwindowname %@ || true
    exit 1
}
xdotool windowactivate --sync "$window"
sleep 1
if [[ "$manager" == nautilus ]]; then
    xdotool windowsize --sync "$window" 1000 800
    xdotool key Escape
    sleep 1
    # Give focus to the contents view, not the sidebar or initial popover.
    xdotool mousemove --window "$window" 630 450 click 1
    sleep .5
fi
cargo test --locked -p easeshell --features custom-protocol manager_clipboard -- --ignored --test-threads=1 --nocapture &
probe=$!
xdotool key --clearmodifiers ctrl+a
sleep .4
xdotool key --clearmodifiers ctrl+c
sleep 1
timeout 3 xclip -selection clipboard -out -target TARGETS || true
wait_file copy-ok
xdotool key --clearmodifiers ctrl+x
wait_file cut-ok
if [[ "$manager" == nautilus ]]; then
    # Use the manager's native folder opener. GTK 4 may leave Ctrl+L
    # completion in a popover while the source view is marking items cut.
    nautilus --new-window "$root/EaseResult" >> "$root/manager.log" 2>&1 &
else
    xdotool key --clearmodifiers ctrl+l
    sleep .4
    xdotool type --delay 12 -- "$root/EaseResult"
    xdotool key Return
fi
destination=$(timeout 18 xdotool search --sync --onlyvisible --name EaseResult | head -1) || {
    xdotool search --onlyvisible --name '.' getwindowname %@ || true
    tail -n 12 "$root/manager.log"
    exit 1
}
xdotool windowactivate --sync "$destination"
sleep 1
if [[ "$manager" == nautilus ]]; then
    xdotool windowsize --sync "$destination" 1000 800
    xdotool key Escape
    xdotool mousemove --window "$destination" 630 450 click 1
    sleep .5
fi
echo "Paste target: $(xdotool getactivewindow getwindowname)"
touch "$root/ready"
wait_file paste
sleep .5
xdotool key --clearmodifiers ctrl+v
wait "$probe"
echo "$manager clipboard copy, cut and reverse paste passed"
