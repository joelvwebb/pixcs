#!/bin/sh
# Films website/media/flyby.mp4, the video on the first page of the website: scenes from every war, in the order of the list. Remake it for each release and add what is new.
# One scene is <war>:<picture number>, see staged() in src/main.rs; 68 to 72 and 213 to 219 are the fly-pasts of the title screen.
set -eu
cd "$(dirname "$0")/.."
scenes=${1:-"malta42:68 malta42:434 malta42:1355 malta42:70 malta42:1361 europe85:68 europe85:434 europe85:70 kursk43:68 kursk43:70 kursk43:434 kursk43:71 kursk43:388 japan45:68 falklands82:68 midway42:68 falklands82:70 midway42:70 gulf91:68 gulf91:1284 gulf91:1283 germany45:1258 korea51:68 korea30:68 germany45:1260 britain40:68 arctic30:68 taiwan30:70 korea51:70 taiwan:166 germany45:464 taiwan:215 pacific43:408 britain40:388 vietnam66:318 britain40:69 taiwan:44 germany45:1261 normandy44:389 vietnam66:70 taiwan:217 arctic30:173 korea30:435 normandy44:391 pacific43:410 vietnam72:69 arctic75:68 germany45:1259 arctic75:519 vietnam66:326 germany45:1240 vietnam72:324 taiwan:216 taiwan30:69 arctic30:69 korea51:318 korea51:599 pacific43:389 taiwan:241 germany45:474 korea30:1223 korea30:473 arctic75:512 normandy44:71 taiwan:464 normandy44:465 pacific43:457 germany45:460 normandy44:460 vietnam72:464 taiwan30:534 nevada:1264 nevada:1263 nevada:1262 gulf91:1280 gulf91:442 gulf91:69 gulf91:71"}
. pkg/env.sh; cargo build --offline
W=$(mktemp -d); trap 'rm -rf "$W"; kill $X 2>/dev/null' EXIT
Xephyr :39 -screen 1280x720 >/dev/null 2>&1 & X=$!; sleep 1
i=100
for s in $scenes; do
    i=$((i+1)); mkdir "$W/f"
    DISPLAY=:39 PIXCS_WAR=${s%:*} PIXCS_FROM=${s#*:} PIXCS_FILM=54 PIXCS_SHOT="$W/f" timeout 240 target/debug/pixcs >/dev/null
    ffmpeg -v error -framerate 24 -i "$W/f/%03d.png" -c:v libx264 -qp 0 -preset ultrafast "$W/$i.mkv"; echo "file $W/$i.mkv" >> "$W/list"
    [ $i -gt 101 ] || cp "$W/f/030.png" website/media/flyby.png
    rm -r "$W/f"
done
ffmpeg -v error -y -f concat -safe 0 -i "$W/list" -an -c:v libx264 -crf 27 -preset slow -pix_fmt yuv420p -movflags +faststart website/media/flyby.mp4
ls -la website/media/flyby.mp4
