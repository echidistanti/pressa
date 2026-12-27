#!/usr/bin/env bash
# photos.sh <program> <output folder>: opens the program on a virtual X display in many states and photographs each one.
# Temporary: the same run on the last release and on this branch shows whether the window kept its layout.
set -uo pipefail
bin="$1"; out="$2"
mkdir -p "$out"
export HOME=/home/user XDG_CONFIG_HOME=/home/user/.config XDG_DATA_HOME=/home/user/.local/share
export DISPLAY=:98 LIBGL_ALWAYS_SOFTWARE=1 RUST_LOG=info
unset WAYLAND_DISPLAY
conf="$XDG_CONFIG_HOME/pressa/settings.json"
comics="$HOME/Comics"
mkdir -p "$comics" "$XDG_CONFIG_HOME/pressa" "$XDG_CONFIG_HOME/fontconfig" "$XDG_DATA_HOME"
cat > "$XDG_CONFIG_HOME/fontconfig/fonts.conf" <<'XML'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <alias><family>sans-serif</family><prefer><family>Noto Sans</family></prefer></alias>
</fontconfig>
XML

if [ ! -f "$comics/Night Shift Annual.cbz" ]; then
    pages="$(mktemp -d)"
    for n in 1 2 3 4 5 6; do
        convert -size 1988x3056 -seed "$n" xc:'#d8cfbd' +noise Gaussian -blur 0x0.6 -quality 92 "$pages/$n.jpg"
    done
    make_comic() {
        local dir; dir="$(mktemp -d)"
        for ((p = 1; p <= $2; p++)); do cp "$pages/$(((p - 1) % 6 + 1)).jpg" "$dir/$(printf '%03d' "$p").jpg"; done
        (cd "$dir" && zip -0 -q "$comics/$1" ./*.jpg); rm -rf "$dir"
    }
    make_comic "Harbor Lights 01.cbz" 36
    make_comic "Harbor Lights 02.cbz" 32
    make_comic "The Paper Moon.cbz" 40
    make_comic "Night Shift Annual.cbz" 44
    mkdir -p "$HOME/Other"
    printf 'not a real archive' > "$HOME/Other/Broken.cbz"
    printf 'x' > "$HOME/Other/notes.txt"
fi
four=("$comics/Harbor Lights 01.cbz" "$comics/Harbor Lights 02.cbz" "$comics/The Paper Moon.cbz" "$comics/Night Shift Annual.cbz")
rm -f "$comics"/*_new*.cbz

pkill Xvfb; sleep 1
Xvfb :98 -screen 0 1700x1000x24 -nolisten tcp > /dev/null 2>&1 &
sleep 2

id=""
start() { # settings json, then the arguments
    printf '%s\n' "$1" > "$conf"; shift
    "$bin" "$@" >> "$out/log.txt" 2>&1 &
    pid=$!
    id="$(timeout 30 xdotool search --sync --onlyvisible --name '^Pressa$' | head -1)"
    sleep 3
    xdotool windowmove "$id" 0 0; xdotool windowsize "$id" 1060 720; xdotool windowfocus "$id"; sleep 0.8
}
stop() { kill "$pid" 2> /dev/null; wait "$pid" 2> /dev/null; sleep 0.5; }
rest() { xdotool mousemove "${1:-690}" "${2:-300}"; sleep 1.2; }
snap() { import -window root -crop "${2:-1060x720}+0+0" +repage "$out/$1.png"; }
resize() { xdotool windowsize "$id" "$1" "$2"; sleep 1.2; }
wheel() { xdotool mousemove 880 400; for _ in $(seq "$1"); do xdotool click "${2:-5}"; sleep 0.05; done; sleep 0.8; }

w='"format": "WebpLossy", "quality": 85'
start "{ $w }"; rest; snap empty
xdotool mousemove 300 520; sleep 2; snap empty-hover
resize 820 560; rest 500 60; snap empty-min 820x560
resize 1600 960; rest; snap empty-big 1600x960
stop

start "{ $w }" "${four[@]}"; rest; snap ready
xdotool mousemove 515 68; sleep 2; snap ready-tip
resize 820 560; rest 500 60; snap ready-min 820x560
resize 1600 960; rest; snap ready-big 1600x960
resize 1060 720
for k in 1 2 3; do xdotool key Tab; sleep 0.3; done; sleep 0.5; snap focus-list
for k in $(seq 8); do xdotool key Tab; sleep 0.3; done; sleep 0.5; snap focus-settings
wheel 20; rest; snap ready-scrolled
xdotool keydown ctrl; sleep 0.2; xdotool key plus; sleep 0.3; xdotool key plus; sleep 0.3; xdotool keyup ctrl; sleep 1; snap zoom
stop

start '{ "size": "Custom", "custom_width": 1200, "custom_height": 1920, "format": "Png" }' "$HOME/Other/Broken.cbz" "$HOME/Other/notes.txt"
rest; snap custom-png
wheel 20; rest; snap custom-png-scrolled
xdotool keydown ctrl; sleep 0.2; xdotool key Return; sleep 0.2; xdotool keyup ctrl; sleep 3; rest; snap failed
stop

for f in Jpeg Webp Avif Original; do
    start "{ \"size\": \"Kindle\", \"format\": \"$f\" }"; wheel 20; rest; snap "format-$f"; stop
done
start '{ "size": "Original", "format": "Original", "customize_open": true, "out_dir": "/home/user/Comics", "anim_keep_smaller": true, "threads": 2, "on_exists": "Rename" }' "$comics/The Paper Moon.cbz"
rest; snap original-keep
wheel 6; rest; snap customize-1
wheel 6; rest; snap customize-2
wheel 6; rest; snap customize-3
wheel 40; rest; snap customize-end
stop
start '{ "customize_open": true, "suffix": "a/b" }' "$comics/The Paper Moon.cbz"
wheel 40; rest; snap problem
xdotool mousemove 880 211; sleep 0.3; xdotool click 1; sleep 1; snap menu-exists
xdotool key Escape; sleep 0.5
xdotool mousemove 800 111; sleep 0.3; xdotool click 3; sleep 1; snap menu-edit
xdotool key Escape; sleep 0.5
xdotool mousemove 800 111; sleep 0.3; xdotool click 1; sleep 0.5; snap field-typing
stop
start '{ "size": "Custom", "custom_width": 1200, "custom_height": 1920 }'
xdotool mousemove 803 436; sleep 0.3; xdotool mousedown 1; sleep 0.2; for x in 810 820 830 840 853; do xdotool mousemove $x 436; sleep 0.1; done; xdotool mouseup 1
rest; snap number-dragged
xdotool mousemove 803 436; sleep 0.3; xdotool click 1; sleep 0.8; snap number-typing
xdotool type --delay 80 900; sleep 0.5; xdotool key Return; rest; snap number-typed
stop

# A window manager carries the request to close to the window, as a desktop does.
dbus-launch xfwm4 --compositor=off > /dev/null 2>&1 & wm=$!; sleep 2
# Closed during a run: it asks, and on "Stop and Close" it leaves by itself with nothing half done beside the comics.
start "{ $w }" "${four[@]}"
xdotool keydown ctrl; sleep 0.2; xdotool key Return; sleep 0.2; xdotool keyup ctrl
sleep 2; wmctrl -i -c "$(printf 0x%x "$id")"; rest; snap ask-close
xdotool key Tab; sleep 0.3; xdotool key Tab; sleep 0.3; snap ask-close-focus
xdotool key Return; sleep 0.3; snap closing
{
    for t in $(seq 1 60); do kill -0 "$pid" 2> /dev/null || break; sleep 0.5; done
    kill -0 "$pid" 2> /dev/null && echo "still running after 30 s" || echo "gone after about $((t / 2)) s"
    echo "beside the comics:"; ls -A "$comics"
    echo "settings:"; cat "$conf"
} > "$out/close.txt"
stop
kill "$wm"; sleep 1
rm -f "$comics"/*_new*.cbz

start "{ $w }" "${four[@]}"
xdotool keydown ctrl; sleep 0.2; xdotool key Return; sleep 0.2; xdotool keyup ctrl
rest; sleep 3; snap working-a
sleep 3; snap working-b
xdotool key Escape; rest; snap ask-stop
xdotool key Escape; rest; snap kept
for _ in $(seq 1 90); do
    [ "$(find "$comics" -maxdepth 1 -name '*_new.cbz' ! -name '.*' | wc -l)" -ge 4 ] && break
    sleep 2
done
sleep 2; rest; snap done
stop
rm -f "$comics"/*_new*.cbz
ls "$out"
