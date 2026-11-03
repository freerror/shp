# hop

A tiny ratatui SSH session picker. Lists the concrete `Host` entries from `~/.ssh/config`
(following `Include`), with live search. Enter or click runs `ssh <host>`; when ssh exits you
return to the list. No credential handling - ssh does it all.

    cargo run --release

Keys: type to filter · ↑/↓ (Ctrl-P/N) select · Enter/click connect · Esc/Ctrl-C quit.
Env: `HOP_CONFIG` (alt config path), `HOP_SSH` (alt ssh binary).
