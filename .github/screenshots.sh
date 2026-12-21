#!/usr/bin/env bash
# Rifà gli screenshot del README: Pressa su un server X virtuale grande quanto la sua finestra (1060×720), con quattro
# fumetti finti fatti da ImageMagick. Niente clic: i file arrivano dalla riga di comando e il lavoro parte con
# Ctrl+Invio. Le immagini finiscono in shots/, da controllare e copiare in docs/.
set -euo pipefail
bin="$PWD/target/release/pressa"
out="$PWD/shots"
mkdir -p "$out"

export HOME=/home/user XDG_CONFIG_HOME=/home/user/.config XDG_DATA_HOME=/home/user/.local/share
comics="$HOME/Comics"
mkdir -p "$comics" "$XDG_CONFIG_HOME/pressa" "$XDG_DATA_HOME"
# WebP con perdita a qualità 85, il resto come al primo avvio.
printf '{ "format": "WebpLossy", "quality": 85 }\n' > "$XDG_CONFIG_HOME/pressa/settings.json"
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

Xvfb :99 -screen 0 1060x720x24 -nolisten tcp &
export DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
sleep 2

# Prima di ogni scatto il puntatore va in un angolo vuoto, così niente resta evidenziato.
shot() { xdotool mousemove 690 300; sleep "${2:-1.5}"; import -window root "$out/$1.png"; }

"$bin" "$comics/Harbor Lights 01.cbz" "$comics/Harbor Lights 02.cbz" "$comics/The Paper Moon.cbz" \
    "$comics/Night Shift Annual.cbz" &
sleep 20
pgrep -x pressa > /dev/null || { echo "Pressa non è partita" >&2; exit 1; }
# Senza un window manager nessuno dà il fuoco alla finestra, e i tasti non arriverebbero.
xdotool search --sync --name '^Pressa$' windowfocus --sync
shot ready

# Ctrl+Invio avvia il lavoro; Ctrl tenuto a parte, altrimenti i tasti arrivano tutti insieme e la finestra non li vede.
xdotool keydown ctrl sleep 0.2 key Return sleep 0.2 keyup ctrl
# Tre scatti a metà lavoro, per scegliere quello con un file finito, uno in corso e gli altri in attesa.
shot working-a 3
shot working-b 3
shot working-c 3
# Esc durante il lavoro chiede prima di fermarlo; un secondo Esc tiene il lavoro.
xdotool key Escape
shot ask-stop 1
xdotool key Escape
shot kept 1

# Finito quando ci sono i quattro file nuovi: Pressa scrive su un file nascosto e gli dà il nome solo alla fine.
for _ in $(seq 1 120); do
    [ "$(find "$comics" -maxdepth 1 -name '*_new.cbz' ! -name '.*' | wc -l)" -ge 4 ] && break
    sleep 2
done
ls -la "$comics"
shot done 3
pkill -x pressa || true
