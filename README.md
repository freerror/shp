# shp

`shp` is a terminal picker for SSH hosts. It lists host aliases from `~/.ssh/config` and its `Include` files, skips wildcard entries, and connects using your `ssh` client.

## Install and run

From the repository directory, run:

```sh
cargo install --locked --path .
shp
```

## Pick a host

Type part of an alias or hostname to filter the list. Use ↑ or ↓ to select a host, then press Enter to connect. In tmux, the connection opens in a split beside the picker. Outside tmux, it uses the current terminal and returns to the list when you disconnect.

Left-click a host and choose **Open dedicated** to connect in the current terminal, or **Open in tmux** for a split when running inside tmux. Right-click a host to **Edit** its entry or **Add new** by opening your SSH config in Neovim. You can also right-click empty list space to add an entry. Click an option to choose it, or press `Esc` to dismiss the menu.

Press `Ctrl-O` to connect in the current pane even in tmux, `Ctrl-E` to edit the selected host’s config entry in Neovim, or `Esc` to quit the picker.

To list hosts from another config file, set `SHP_CONFIG`. This changes what the picker reads, not which config `ssh` uses. To use a different SSH executable, set `SHP_SSH`.
