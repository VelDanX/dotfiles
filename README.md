# dotfiles

Hyprland desktop UI configuration: Hyprland, waybar, wofi, mako.

## Contents

| Path | Installed to |
| --- | --- |
| `hypr/hyprland.lua` | `~/.config/hypr/hyprland.lua` |
| `hypr/hyprlock.conf` | `~/.config/hypr/hyprlock.conf` |
| `hypr/hyprpaper.conf` | `~/.config/hypr/hyprpaper.conf` (not used: wallpapers are set by `swaybg`) |
| `waybar/config.jsonc` | `~/.config/waybar/config.jsonc` |
| `waybar/style.css` | `~/.config/waybar/style.css` |
| `wofi/config`, `wofi/style.css` | `~/.config/wofi/` |
| `mako/config` | `~/.config/mako/config` |

## Look

One palette and one font across the whole interface (Catppuccin Mocha):

- base `#1e1e2e`, surfaces `#313244` / `#45475a`, text `#cdd6f4`, muted `#6c7086`
- single accent `#89b4fa` (active window border), radius `10` (windows `8` in Hyprland)
- font: JetBrainsMono Nerd Font 13
- Hyprland: flat look — no animations, no shadows, no blur; 1px borders

## Install

```sh
cp -r hypr waybar wofi mako ~/.config/
hyprctl reload
pkill -SIGUSR2 -x waybar
```
