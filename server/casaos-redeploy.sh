#!/bin/sh
# Update the running PixCS server from this folder:  sh casaos-redeploy.sh
# With "build" it only makes the image, for the first install through CasaOS.
# The wars and settings in /DATA/AppData/pixcs-server/data are kept, and so are the CasaOS labels.
set -e
cd "$(dirname "$0")"
docker build -q -t pixcs-server:latest .
[ "${1:-}" = build ] && exit 0
LABELS=$(docker inspect -f '{{range $k, $v := .Config.Labels}}{{$k}}={{$v}}
{{end}}' pixcs-server 2>/dev/null | grep -v '^$' || true)
docker rm -f pixcs-server >/dev/null 2>&1 || true
set --
if [ -n "$LABELS" ]; then
  while IFS= read -r line; do set -- "$@" --label "$line"; done <<LABELLIST
$LABELS
LABELLIST
fi
docker run -d --name pixcs-server --restart unless-stopped --init --read-only --cap-drop ALL --security-opt no-new-privileges:true \
  -p 19981:19981 -v /DATA/AppData/pixcs-server/data:/data "$@" pixcs-server:latest >/dev/null
echo "PixCS server restarted on port 19981."
