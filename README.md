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
| `waybar/panels-rs/` | Rust sources for the calendar/sound popups (`waybar-panels` binary in `~/.local/bin`) |
| `wofi/config`, `wofi/style.css` | `~/.config/wofi/` |
| `mako/config` | `~/.config/mako/config` |

## Look

One palette and one font across the whole interface (Catppuccin Mocha):

- base `#1e1e2e`, surfaces `#313244` / `#45475a`, text `#cdd6f4`, muted `#6c7086`
- light neutral active border `#cdd6f4`, radius `8` (windows `4` in Hyprland)
- font: JetBrainsMono Nerd Font 13
- Hyprland: flat look — no shadows, no blur, light fade/slide animations; 1px borders

## Install

```sh
cp -r hypr waybar wofi mako ~/.config/
# build the popup helper (calendar on right-click of the clock, sound panel on click of volume)
cd waybar/panels-rs && cargo build --release && cp target/release/waybar-panels ~/.local/bin/
hyprctl reload
pkill -SIGUSR2 -x waybar
```
