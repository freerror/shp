#!/bin/sh
# Twelve fictional hosts backed by one temporary loopback SSH server.
set -eu
umask 077
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
sshd=$(command -v sshd || printf /usr/sbin/sshd)
[ -x "$sshd" ] || { echo 'This demo requires the OpenSSH server (sshd).' >&2; exit 1; }
[ "$(id -u)" -ne 0 ] || { echo 'Run this demo as your normal user, not root.' >&2; exit 1; }
work=$(mktemp -d "$HOME/.shp-smoke.XXXXXXXX")
daemon=
cleanup() {
    if [ -n "$daemon" ]; then kill "$daemon" 2>/dev/null || :; wait "$daemon" 2>/dev/null || :; fi
    rm -rf -- "$work"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
ssh-keygen -q -t ed25519 -N '' -C screenshot-demo -f "$work/client"
ssh-keygen -q -t ed25519 -N '' -C screenshot-demo -f "$work/server"
printf '[127.0.0.1]:%s %s\n' "$port" "$(cut -d ' ' -f 1,2 "$work/server.pub")" > "$work/known_hosts"
# An authenticated split can outlive the listening sshd. Close it when cleanup
# removes this demo, even if nobody presses Enter in that pane.
cat > "$work/session.py" <<'PY'
import os
import select
import sys

print('Connected to the loopback demo. Press Enter to return.', flush=True)
while os.path.exists(__file__):
    if select.select([sys.stdin], [], [], 0.25)[0]:
        break
PY
cat > "$work/sshd_config" <<EOF
ListenAddress 127.0.0.1:$port
HostKey "$work/server"
PidFile "$work/sshd.pid"
AuthorizedKeysFile "$work/client.pub"
AllowUsers $(id -un)
AuthenticationMethods publickey
PermitRootLogin no
DisableForwarding yes
PermitUserRC no
ForceCommand exec python3 "$work/session.py"
EOF
"$sshd" -D -e -f "$work/sshd_config" 2>"$work/server.log" &
daemon=$!

for alias in aurora-api birch-cache cobalt-db delta-mail ember-build fern-git glacier-log harbor-web iris-queue juniper-ci kestrel-dns lunar-files; do
    printf 'Host %s\n  HostName 127.0.0.1\n' "$alias"
done > "$work/config"
cat >> "$work/config" <<EOF
Host *
  Port $port
  User $(id -un)
  IdentityFile "$work/client"
  IdentitiesOnly yes
  BatchMode yes
  StrictHostKeyChecking yes
  UserKnownHostsFile "$work/known_hosts"
EOF
printf '%s\n' '#!/bin/sh' 'exec ssh -F "${0%/*}/config" "$@"' > "$work/ssh"
chmod 700 "$work/ssh"
tries=0
until "$work/ssh" -T aurora-api true </dev/null >/dev/null 2>"$work/client.log"; do
    tries=$((tries + 1))
    if ! kill -0 "$daemon" 2>/dev/null || [ "$tries" -ge 30 ]; then
        cat "$work/server.log" "$work/client.log" >&2; exit 1
    fi
    sleep 0.1
done
SHP_CONFIG="$work/config" SHP_SSH="$work/ssh" cargo run --quiet --locked --manifest-path "$root/Cargo.toml"
