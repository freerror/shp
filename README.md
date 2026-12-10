# shp

`shp` is a terminal picker for SSH hosts. It lists host aliases from `~/.ssh/config` and its `Include` files, skips wildcard entries, and connects using your `ssh` client.

## Install and run

From the repository directory, run:

```sh
cargo install --locked --path .
shp
```

## Pick a host

The picker is centered and uses at most 87 columns by default, both directly and in tmux. Narrower panes use their full width. This approximates 700 pixels at 8 pixels per column. For a different font size, set `SHP_CELL_WIDTH` to your terminal’s cell width in whole pixels; the cap is then 700 divided by that width, rounded down.

Type part of an alias or hostname to filter the list. Use ↑ or ↓ to select a host, then press Enter to connect. In tmux, the connection opens in a split beside the picker. Outside tmux, it uses the current terminal and returns to the list when you disconnect.

Left-click a host and choose **Open** to connect in the current terminal, or **Split right** for a split when running inside tmux. Choose **Open remote tmux** to attach to an existing tmux session on the selected host. This checks the remote user’s default tmux socket over SSH only when you choose the action; no local tmux server is needed. If there is no remote session, you get a regular remote shell instead. Detach from tmux (normally `Ctrl-b d`) to return to the picker. Right-click a host to **Edit** its entry or **Add new** by opening your SSH config in Neovim. You can also right-click empty list space to add an entry. Click an option to choose it, or press `Esc` to dismiss the menu.

Press `Ctrl-O` to connect in the current pane even in tmux, `Ctrl-E` to edit the selected host’s config entry in Neovim, or `Esc` to quit the picker.

To list hosts from another config file, set `SHP_CONFIG`. This changes what the picker reads, not which config `ssh` uses. To use a different SSH executable, set `SHP_SSH`.
