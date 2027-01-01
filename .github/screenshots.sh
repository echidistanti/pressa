#!/usr/bin/env bash
# Rifà gli screenshot del README: Pressa in una sessione Wayland vera ma senza schermo (sway), grande quanto la sua
# finestra (1060×720), con quattro fumetti finti fatti da ImageMagick. Sotto Wayland la finestra disegna da sé cornice
# e pulsanti, come sul desktop. Niente clic: i file arrivano dalla riga di comando e il lavoro parte con Ctrl+Invio.
# Le immagini finiscono in shots/, da controllare e copiare in docs/.
set -euo pipefail
bin="$PWD/target/release/pressa"
out="$PWD/shots"
mkdir -p "$out"

export HOME=/home/user XDG_CONFIG_HOME=/home/user/.config XDG_DATA_HOME=/home/user/.local/share
comics="$HOME/Comics"
mkdir -p "$comics" "$XDG_CONFIG_HOME/pressa" "$XDG_DATA_HOME"
# WebP con perdita a qualità 85, il resto come al primo avvio.
printf '{ "format": "WebpLossy", "quality": 85, "mode": "dark" }\n' > "$XDG_CONFIG_HOME/pressa/settings.json"
# Pressa usa il font che fontconfig dà per "sans-serif": Noto Sans, come su Fedora, invece del DejaVu di Ubuntu.
mkdir -p "$XDG_CONFIG_HOME/fontconfig"
cat > "$XDG_CONFIG_HOME/fontconfig/fonts.conf" <<'XML'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <alias><family>sans-serif</family><prefer><family>Noto Sans</family></prefer></alias>
</fontconfig>
XML
fc-match sans-serif

# Pagine grandi come una scansione, di carta grigia e granulosa: pesano quanto quelle vere, e tanto basta.
pages="$(mktemp -d)"
for n in 1 2 3 4 5 6; do
    convert -size 1988x3056 -seed "$n" xc:'#d8cfbd' +noise Gaussian -blur 0x0.6 -quality 92 "$pages/$n.jpg"
done
make_comic() { # nome, numero di pagine
    local dir
    dir="$(mktemp -d)"
    for ((p = 1; p <= $2; p++)); do
        cp "$pages/$(((p - 1) % 6 + 1)).jpg" "$dir/$(printf '%03d' "$p").jpg"
    done
    (cd "$dir" && zip -0 -q "$comics/$1" ./*.jpg)
    rm -rf "$dir"
}
make_comic "Harbor Lights 01.cbz" 36
make_comic "Harbor Lights 02.cbz" 32
make_comic "The Paper Moon.cbz" 40
make_comic "Night Shift Annual.cbz" 44
ls -l "$comics"

export XDG_RUNTIME_DIR; XDG_RUNTIME_DIR="$(mktemp -d)"; chmod 700 "$XDG_RUNTIME_DIR"
export LIBGL_ALWAYS_SOFTWARE=1
cat > "$XDG_RUNTIME_DIR/sway.conf" <<'CONF'
output HEADLESS-1 resolution 1060x720 position 0 0
xwayland disable
for_window [app_id="pressa"] floating enable, border csd, move absolute position 0 0
CONF
unset DISPLAY WAYLAND_DISPLAY
WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman \
    dbus-run-session sway -c "$XDG_RUNTIME_DIR/sway.conf" &
sleep 3
export WAYLAND_DISPLAY; WAYLAND_DISPLAY="$(cd "$XDG_RUNTIME_DIR" && ls -d wayland-? | head -1)"
# wayvnc dà alla sessione una tastiera e un puntatore, che vncdo muove.
wayvnc 127.0.0.1 5900 &
sleep 1

keys() { vncdo -s 127.0.0.1::5900 pause 0.5 "$@" pause 0.3; }
# Prima di ogni scatto il puntatore va in un angolo vuoto, così niente resta evidenziato; grim non lo disegna.
shot() { vncdo -s 127.0.0.1::5900 move 690 300; sleep "${2:-1.5}"; grim "$out/$1.png"; }

"$bin" "$comics/Harbor Lights 01.cbz" "$comics/Harbor Lights 02.cbz" "$comics/The Paper Moon.cbz" \
    "$comics/Night Shift Annual.cbz" &
sleep 12
pgrep -x pressa > /dev/null || { echo "Pressa non è partita" >&2; exit 1; }
shot ready

# Ctrl tenuto a parte, altrimenti i tasti arrivano tutti insieme e la finestra non li vede.
keys keydown ctrl pause 0.2 key enter pause 0.2 keyup ctrl
# Tre scatti a metà lavoro, per scegliere quello con un file finito, uno in corso e gli altri in attesa.
shot working-a 3
shot working-b 3
shot working-c 3
# Esc durante il lavoro chiede prima di fermarlo; un secondo Esc tiene il lavoro.
keys key esc
shot ask-stop 1
keys key esc
shot kept 1

# Finito quando ci sono i quattro file nuovi: Pressa scrive su un file nascosto e gli dà il nome solo alla fine.
for _ in $(seq 1 120); do
    [ "$(find "$comics" -maxdepth 1 -name '*_new.cbz' ! -name '.*' | wc -l)" -ge 4 ] && break
    sleep 2
done
ls -la "$comics"
shot done 3
pkill -x pressa && sleep 2 || true

# L'aspetto chiaro, con il colore di casa e con un altro, e le scelte in fondo a Customize.
light() { # nome, colore
    printf '{ "format": "WebpLossy", "mode": "light", "accent": "%s", "customize_open": true }\n' "$2" \
        > "$XDG_CONFIG_HOME/pressa/settings.json"
    "$bin" "$comics/Harbor Lights 01.cbz" "$comics/The Paper Moon.cbz" &
    sleep 8
    shot "$1"
    for _ in $(seq 1 12); do vncdo -s 127.0.0.1::5900 move 900 400 pause 0.1 click 5 click 5; done
    shot "$1-end"
    pkill -x pressa && sleep 2 || true
}
light light blue
light light-green green
