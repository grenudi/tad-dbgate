#!/bin/sh
# DbGate on osctrl's PostgreSQL, read-only, without Docker - its npm build, pinned by native/package-lock.json
# (every package's checksum checked by npm ci), as the user service osctrl-dbgate on http://127.0.0.1:8811/.
#   bin/osctrl-dbgate.sh install now   installs into ~/.local/share/osctrl-dbgate, enables and (re)starts it
#   bin/osctrl-dbgate.sh remove now    stops and disables it, removes the service and ~/.local/share/osctrl-dbgate
# Once, as root, a read-only PostgreSQL role named like this user:
#   sudo -u postgres psql -d osctrl -c "CREATE ROLE $USER LOGIN; GRANT pg_read_all_data TO $USER;"
# Decision 2026-12-20-osctrl-dbgate-native.
set -eu
here=$(dirname "$(readlink -f "$0")")/..
home="$HOME/.local/share/osctrl-dbgate"
unit="$HOME/.config/systemd/user/osctrl-dbgate.service"
case "${1:-} ${2:-}" in
"install now")
  mkdir -p "$home/app" "$home/workspace" "$(dirname "$unit")"
  cp "$here/native/package.json" "$here/native/package-lock.json" "$home/app/"
  cp "$here/native/listen-on-localhost.js" "$home/"
  npm ci --prefix "$home/app" --ignore-scripts --no-audit --no-fund
  cp "$here/native/osctrl-dbgate.service" "$unit"
  systemctl --user daemon-reload
  systemctl --user enable osctrl-dbgate.service
  systemctl --user restart osctrl-dbgate.service
  echo "DbGate on http://127.0.0.1:8811/ with osctrl (read-only)"
  ;;
"remove now")
  systemctl --user disable --now osctrl-dbgate.service
  rm -f "$unit"
  systemctl --user daemon-reload
  rm -rf "$home"
  echo "osctrl-dbgate removed"
  ;;
*)
  echo "usage: osctrl-dbgate.sh install now | remove now" >&2
  exit 2
  ;;
esac
