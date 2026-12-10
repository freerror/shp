# shp

`shp` lets you choose an SSH host by alias or hostname without leaving the terminal. It reads `Host` aliases from `~/.ssh/config` and included files, skips wildcard entries, and connects with your `ssh` client.

![shp host picker with fictional loopback hosts on the left and SSH connections in four tmux panes on the right](assets/shp-demo.png)

## Quick start

From the repository directory:

```sh
cargo install --locked --path .
shp
```

Type to filter the list, use `↑` or `↓` to select a host, and press `Enter` to connect. Inside tmux, the connection opens in a split to the right of the picker. Outside tmux, it opens in the current terminal; disconnect to return to the list.

## Connection options

Left-click a host to choose how to connect:

- **Open** uses the current pane, even inside tmux. Keyboard shortcut: `Ctrl-O`.
- **Split right** opens the connection in a local tmux split. Available only inside tmux.
- **Open remote tmux** runs `tmux a` over SSH in the current pane. It needs an existing session on the remote host, but not a local tmux server.
- **Split remote tmux** runs the same attach command in a split to the right of the picker. Available only inside local tmux.

To detach and leave the remote session running, press `Ctrl-b` then `d` with default tmux bindings. If you’re inside local tmux too, press `Ctrl-b` twice before `d` to send the prefix to the remote session.

## Edit hosts

Press `Ctrl-E` or right-click a host and choose **Edit** to jump to its entry in Neovim. To add a host, right-click the list and choose **Add new**. The picker reloads the config when you close the editor.

Press `F1` for help. `Esc` closes a menu or help screen, or quits from the host list.

## Screenshot demo

Run `./scripts/screenshot-demo.sh` as a non-root user with Cargo, Python 3 and the OpenSSH client and server installed. The picker shows 12 fictional host aliases instead of your SSH config. Each uses a temporary key to connect to the same loopback server and display a demo message rather than a shell. Press Enter to end a connection and `Esc` in the picker to stop the demo and remove its keys. For a screenshot showing all 12 hosts, use a terminal at least 42 rows tall.

## Configuration

- `SHP_CONFIG`: read the host list from a different SSH config file. This does not change which config `ssh` uses to connect.
- `SHP_SSH`: use a different SSH executable or wrapper instead of `ssh`.
