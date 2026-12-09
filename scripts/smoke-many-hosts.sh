#!/bin/sh
# Run from any directory. Esc quits the picker; no SSH server is needed to browse.
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
work=$(mktemp -d)
work=$(cd "$work" && pwd)
trap 'rm -rf -- "$work"' EXIT
trap 'exit 1' HUP INT TERM

awk 'BEGIN { for (i = 1; i <= 1000; i++) printf "Host smoke-%04d\n  HostName 127.0.0.1\n", i }' > "$work/config"
# SHP_CONFIG selects the picker input. SSH itself also needs -F, even in tmux.
printf '%s\n' '#!/bin/sh' 'exec ssh -F "${0%/*}/config" "$@"' > "$work/ssh"
chmod 700 "$work/ssh"
SHP_CONFIG="$work/config" SHP_SSH="$work/ssh" cargo run --quiet --locked --manifest-path "$root/Cargo.toml"
