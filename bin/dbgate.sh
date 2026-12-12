#!/bin/sh
# DbGate, pinned, on one tad base exported to a file - run as a program of its own (GPL-3.0, none of its code here).
#   bin/dbgate.sh start FILE [PORT]   FILE is a .duckdb or .sqlite; DbGate opens it preset as one connection, on
#                                     http://127.0.0.1:PORT/ (default 8810), bound to this machine only
#   bin/dbgate.sh stop                stops it
# Usage reporting is off by configuration (USAGE_ANALYTICS=false); its cloud hosts (api.dbgate.cloud,
# identity.dbgate.cloud) resolve to nowhere inside the container, so no promo or public-file call leaves it.
# The image is DbGate 7.3.7, pinned by digest (decision 2026-12-12-dbgate-outside-tad, research dbgate-setup).
set -eu
image="dbgate/dbgate@sha256:098af65d331385ccb4df54b328284a12f0b8083c2594e3dd041a6b27b699875f"
name="tad-dbgate"
case "${1:-}" in
start)
  [ $# -ge 2 ] || { echo "usage: dbgate.sh start FILE [PORT]" >&2; exit 2; }
  file=$(readlink -f "$2")
  [ -f "$file" ] || { echo "dbgate.sh: no file $2" >&2; exit 2; }
  case "$file" in
  *.duckdb) engine="duckdb@dbgate-plugin-duckdb" ;;
  *.sqlite | *.db) engine="sqlite@dbgate-plugin-sqlite" ;;
  *) echo "dbgate.sh: $2 is neither .duckdb nor .sqlite" >&2; exit 2 ;;
  esac
  port="${3:-8810}"
  docker rm -f "$name" >/dev/null 2>&1 || true
  docker run -d --name "$name" --restart unless-stopped \
    -p "127.0.0.1:$port:3000" \
    --add-host api.dbgate.cloud:127.0.0.9 --add-host identity.dbgate.cloud:127.0.0.9 \
    -e USAGE_ANALYTICS=false \
    -e CONNECTIONS=base \
    -e LABEL_base="$(basename "$file")" \
    -e ENGINE_base="$engine" \
    -e FILE_base="/data/$(basename "$file")" \
    -v "$(dirname "$file"):/data" \
    "$image" >/dev/null
  echo "DbGate on http://127.0.0.1:$port/ with $(basename "$file")"
  ;;
stop)
  docker rm -f "$name" >/dev/null
  echo "DbGate stopped"
  ;;
*)
  echo "usage: dbgate.sh start FILE [PORT] | stop" >&2
  exit 2
  ;;
esac
