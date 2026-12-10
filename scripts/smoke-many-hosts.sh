#!/bin/sh
# Interactive loopback demo; needs Cargo, OpenSSH client/server, Python 3 and tmux.
set -eu
umask 077
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
sshd=$(command -v sshd || printf /usr/sbin/sshd)
[ -x "$sshd" ] || { echo 'Install openssh-server to run this demo.' >&2; exit 1; }
# Keep authorized keys under HOME so sshd's ownership checks stay enabled.
[ "$(id -u)" -ne 0 ] || { echo 'Run this demo as your normal user, not root.' >&2; exit 1; }
work=$(mktemp -d "$HOME/.shp-smoke.XXXXXXXX")
work=$(cd "$work" && pwd)
daemon=
demo_tmux() (unset TMUX TMUX_PANE; export TMUX_TMPDIR="$work"; tmux "$@")
cleanup() {
    if [ -n "$daemon" ]; then kill "$daemon" 2>/dev/null || :; wait "$daemon" 2>/dev/null || :; fi
    demo_tmux kill-server 2>/dev/null || :
    rm -rf -- "$work"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
ssh-keygen -q -t ed25519 -N '' -C shp-smoke -f "$work/client"
ssh-keygen -q -t ed25519 -N '' -C shp-smoke -f "$work/server"
printf '[127.0.0.1]:%s %s\n' "$port" "$(cut -d ' ' -f 1,2 "$work/server.pub")" > "$work/known_hosts"
cat > "$work/sshd_config" <<EOF
ListenAddress 127.0.0.1:$port
HostKey "$work/server"
PidFile "$work/sshd.pid"
AuthorizedKeysFile "$work/client.pub"
AuthenticationMethods publickey
PasswordAuthentication no
KbdInteractiveAuthentication no
AllowUsers $(id -un)
PermitRootLogin no
DisableForwarding yes
SetEnv "TMUX_TMPDIR=$work"
EOF
"$sshd" -D -e -f "$work/sshd_config" 2>"$work/server.log" &
daemon=$!
for alias in aurora-observatory bramble-post cobalt-ferry ember-vault foxglove-radio lantern-reef moss-archive velvet-comet; do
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
  ForwardAgent no
EOF
printf '%s\n' '#!/bin/sh' 'exec ssh -F "${0%/*}/config" "$@"' > "$work/ssh"
chmod 700 "$work/ssh"
# Wait for authenticated readiness, not just a bound port.
n=0
until "$work/ssh" aurora-observatory true 2>"$work/client.log"; do
    n=$((n + 1))
    if ! kill -0 "$daemon" 2>/dev/null || [ "$n" -ge 20 ]; then
        cat "$work/server.log" "$work/client.log" >&2; exit 1
    fi
    sleep 0.1
done

demo_tmux -f /dev/null new-session -d -s smoke-beacon -n observatory -c "$work" \
    'printf "\nWelcome to smoke-beacon. This pane was waiting before you connected.\nType a note, then detach with Ctrl-b d and reattach to see it again.\n\n"; exec sh -i'
printf '%s\n' 'Left-click any host → Open remote tmux. Detach with Ctrl-b d, then reattach.' \
    'Open gives you a fresh shell instead. All eight aliases share one private loopback server.'
SHP_CONFIG="$work/config" SHP_SSH="$work/ssh" cargo run --quiet --locked --manifest-path "$root/Cargo.toml"
