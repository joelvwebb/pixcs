#!/bin/sh
# Films website/media/flyby.mp4, the video on the first page of the website: scenes from every war, in the order of the list. Remake it for each release and add what is new.
# One scene is <war>:<picture number>, see staged() in src/main.rs; 68 to 72 and 213 to 219 are the fly-pasts of the title screen, and 1374 to 1389 its acts (src/acts.rs), with how many pictures and from which second.
set -eu
cd "$(dirname "$0")/.."
scenes=${1:-"taiwan:1374:110:0 yom73:1379:120:2 yom73:434 midway42:1376:140:1.4 iran80:1380:100:1.2 iran80:68 britain40:1383:110:1 gulf91:1374:100:0 baltic84:464 malta42:1381:84:1 baltic84:1376:130:1.6 malta42:434 vietnam66:1377:120:2.4 kursk43:1384:130:1.6 europe85:68 falklands82:1374:100:0 pacific43:1379:120:2 kursk43:388 arctic75:1377:120:2.4 taiwan30:1378:110:1.2 japan45:68 normandy44:1379:120:2 korea51:1383:110:1 gulf91:1284 germany45:1375:110:1 arctic30:1380:90:1.2 germany45:1258 japan45:1389:84:1 taiwan:1377:120:2.4 britain40:388 yom73:1375:110:1 midway42:1374:120:0 taiwan30:70 iran80:1378:110:1.2 britain40:1384:130:1.6 arctic75:519 gulf91:1379:120:2 malta42:1384:130:1.6 korea30:435 baltic84:1380:90:1.2 vietnam66:1378:110:1.2 normandy44:391 taiwan:1378:110:1.2 pacific43:410 germany45:464 vietnam66:318 taiwan:166 nevada:1264 baltic84:1373"}
. pkg/env.sh; cargo build --offline
W=$(mktemp -d); trap 'rm -rf "$W"; kill $X 2>/dev/null' EXIT
Xephyr :39 -screen 1280x720 >/dev/null 2>&1 & X=$!; sleep 1
i=100
for s in $scenes; do
    i=$((i+1)); mkdir "$W/f"; IFS=: read -r w n long at <<X
$s
X
    DISPLAY=:39 PIXCS_WAR=$w PIXCS_FROM=$n PIXCS_FILM=${long:-54} PIXCS_AT=${at:-1} PIXCS_SHOT="$W/f" timeout 400 target/debug/pixcs >/dev/null
    ffmpeg -v error -framerate 24 -i "$W/f/%03d.png" -c:v libx264 -qp 0 -preset ultrafast "$W/$i.mkv"; echo "file $W/$i.mkv" >> "$W/list"
    [ $i -gt 101 ] || cp "$W/f/030.png" website/media/flyby.png
    rm -r "$W/f"
done
ffmpeg -v error -y -f concat -safe 0 -i "$W/list" -an -c:v libx264 -crf 27 -preset slow -pix_fmt yuv420p -movflags +faststart website/media/flyby.mp4
ls -la website/media/flyby.mp4
