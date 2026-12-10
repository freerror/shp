# shp

`shp` lets you choose an SSH host by alias or hostname without leaving the terminal. It reads `Host` aliases from `~/.ssh/config` and included files, skips wildcard entries, and connects with your `ssh` client.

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
- **Open remote tmux** attaches to an existing tmux session on the remote host, or opens a remote shell if there’s no session. You don’t need to run tmux locally. To leave the remote session running and return to the picker, detach with `Ctrl-b` then `d` (the tmux default).

## Edit hosts

Press `Ctrl-E` or right-click a host and choose **Edit** to jump to its entry in Neovim. To add a host, right-click the list and choose **Add new**. The picker reloads the config when you close the editor.

Press `F1` for help. `Esc` closes a menu or help screen, or quits from the host list.

## Configuration

- `SHP_CONFIG`: read the host list from a different SSH config file. This does not change which config `ssh` uses to connect.
- `SHP_SSH`: use a different SSH executable or wrapper instead of `ssh`.
