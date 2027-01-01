#!/usr/bin/env python3
"""Sound panel for waybar: output/input device pickers, volume and mute."""

import json
import os
import signal
import subprocess
import sys
import time

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gtk, Gdk, GLib, Pango, GtkLayerShell  # noqa: E402

CSS = """
window { background-color: transparent; }
#panel {
    background-color: #1e1e2e;
    border: 1px solid #313244;
    border-radius: 8px;
    padding: 10px 12px;
}
.section {
    color: #6c7086;
    font-family: "JetBrainsMono Nerd Font", sans-serif;
    font-size: 10px;
    letter-spacing: 1px;
}
.value {
    color: #cdd6f4;
    font-family: "JetBrainsMono Nerd Font", sans-serif;
    font-size: 11px;
    min-width: 32px;
}
button {
    background-color: #313244;
    background-image: none;
    box-shadow: none;
    border: none;
    border-radius: 6px;
    color: #cdd6f4;
    font-family: "JetBrainsMono Nerd Font", sans-serif;
    font-size: 11px;
    padding: 2px 6px;
}
button:hover { background-color: #45475a; }
button.muted { color: #6c7086; }
combobox button {
    background-color: #313244;
    border-radius: 6px;
    padding: 3px 6px;
    font-family: "JetBrainsMono Nerd Font", sans-serif;
    font-size: 10px;
    color: #cdd6f4;
}
combobox arrow { color: #6c7086; min-width: 12px; min-height: 12px; }
combobox window, menu {
    background-color: #1e1e2e;
    border: 1px solid #313244;
    border-radius: 8px;
    padding: 4px;
}
menu menuitem {
    color: #a6adc8;
    font-family: "JetBrainsMono Nerd Font", sans-serif;
    font-size: 10px;
    padding: 2px 6px;
    border-radius: 6px;
}
menu menuitem:hover { background-color: #313244; color: #cdd6f4; }
scale { min-height: 16px; }
scale trough {
    background-color: #313244;
    background-image: none;
    border-radius: 6px;
    min-height: 4px;
    border: none;
    box-shadow: none;
}
scale highlight {
    background-color: #a6adc8;
    background-image: none;
    border: none;
    box-shadow: none;
    border-radius: 6px;
}
scale slider {
    background-color: #cdd6f4;
    background-image: none;
    border: none;
    box-shadow: none;
    border-radius: 50%;
    min-width: 12px;
    min-height: 12px;
    margin: -4px;
}
separator { background-color: #313244; min-height: 1px; }
"""

PANEL_WIDTH = 280
PANEL_HEIGHT = 230


def sh(*args: str) -> str:
    return subprocess.run(args, capture_output=True, text=True).stdout


def json_list(kind: str) -> list[dict]:
    return json.loads(sh("pactl", "--format=json", "list", kind) or "[]")


def sinks() -> list[dict]:
    return json_list("sinks")


def sources() -> list[dict]:
    return [s for s in json_list("sources") if not s.get("name", "").endswith(".monitor")]


def default_sink() -> str:
    return sh("pactl", "get-default-sink").strip()


def default_source() -> str:
    return sh("pactl", "get-default-source").strip()


def volume_percent(item: dict) -> int:
    """First channel volume as percent (mono devices have "mono", stereo "front-left")."""
    try:
        for spec in item.get("volume", {}).values():
            return int(str(spec.get("value_percent", "0")).rstrip("%"))
    except Exception:
        pass
    return 0


def pid_path() -> str:
    return f"/tmp/waybar-audio-{os.getuid()}.pid"


def exit_if_running() -> None:
    try:
        with open(pid_path()) as f:
            pid = int(f.read().strip())
        os.kill(pid, signal.SIGTERM)
        os.remove(pid_path())
        sys.exit(0)
    except Exception:
        pass


class Row(Gtk.Box):
    """Title + device combo + mute + slider + percent for one device kind."""

    def __init__(self, title: str, kind: str):
        super().__init__(orientation=Gtk.Orientation.VERTICAL, spacing=6)
        self.kind = kind  # "sink" | "source"
        self.icon_on = "󰕾" if kind == "sink" else "󰍬"
        self.icon_off = "󰝟" if kind == "sink" else "󰍭"
        self._updating = False
        self._touched = 0.0
        self._sig: tuple | None = None

        section = Gtk.Label(label=title.upper(), xalign=0)
        section.get_style_context().add_class("section")
        self.pack_start(section, False, False, 0)

        self.combo = Gtk.ComboBoxText()
        self.combo.set_hexpand(True)
        self.combo.set_size_request(150, -1)
        for cell in self.combo.get_cells():
            cell.set_property("ellipsize", Pango.EllipsizeMode.END)
            cell.set_property("max-width-chars", 22)
        self.combo.connect("changed", self.on_combo)
        self.pack_start(self.combo, False, False, 0)

        row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        self.mute = Gtk.Button(label="")
        self.mute.connect("clicked", self.on_mute)
        row.pack_start(self.mute, False, False, 0)

        self.slider = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 0, 100, 1)
        self.slider.set_draw_value(False)
        self.slider.set_hexpand(True)
        self.slider.connect("value-changed", self.on_slider)
        row.pack_start(self.slider, True, True, 0)

        self.value = Gtk.Label(label="")
        self.value.get_style_context().add_class("value")
        self.value.set_xalign(1)
        row.pack_end(self.value, False, False, 0)

        self.pack_start(row, False, False, 0)

    # --- data ---

    def items(self) -> list[dict]:
        return sinks() if self.kind == "sink" else sources()

    def current(self) -> str:
        return default_sink() if self.kind == "sink" else default_source()

    def find(self, name: str) -> dict | None:
        for it in self.items():
            if it["name"] == name:
                return it
        return None

    def refresh(self) -> None:
        items = self.items()
        cur = self.current()
        sig = (tuple(it["name"] for it in items), cur)
        self._updating = True
        if sig != self._sig:
            self._sig = sig
            self.combo.remove_all()
            for it in items:
                self.combo.append(it["name"], it["description"])
            self.combo.set_active_id(cur)
        dev = self.find(cur)
        if dev:
            vol = volume_percent(dev)
            self.slider.set_value(vol)
            self.value.set_label(f"{vol}%")
            muted = bool(dev.get("mute"))
            self.mute.set_label(self.icon_off if (muted or vol == 0) else self.icon_on)
            ctx = self.mute.get_style_context()
            if muted or vol == 0:
                ctx.add_class("muted")
            else:
                ctx.remove_class("muted")
        self._updating = False

    # --- callbacks ---

    def on_combo(self, _combo) -> None:
        if self._updating:
            return
        name = self.combo.get_active_id()
        if not name:
            return
        subprocess.run(["pactl", f"set-default-{self.kind}", name])
        if self.kind == "sink":
            for s in json_list("sink-inputs"):
                subprocess.run(["pactl", "move-sink-input", str(s["index"]), name])
        self._touched = time.monotonic()
        self.refresh()

    def on_mute(self, _btn) -> None:
        subprocess.run(["pactl", f"set-{self.kind}-mute", "@DEFAULT_" + self.kind.upper() + "@", "toggle"])
        self._touched = time.monotonic()
        self.refresh()

    def on_slider(self, scale) -> None:
        if self._updating:
            return
        vol = int(scale.get_value())
        self._touched = time.monotonic()
        subprocess.run(["pactl", f"set-{self.kind}-volume", "@DEFAULT_" + self.kind.upper() + "@", f"{vol}%"])
        self.value.set_label(f"{vol}%")


class AudioPanel(Gtk.Window):
    def __init__(self) -> None:
        super().__init__()
        self.set_title("audio-panel")
        self.set_decorated(False)
        self.set_resizable(False)
        self.set_skip_taskbar_hint(True)

        GtkLayerShell.init_for_window(self)
        GtkLayerShell.set_layer(self, GtkLayerShell.Layer.OVERLAY)
        GtkLayerShell.set_keyboard_mode(self, GtkLayerShell.KeyboardMode.ON_DEMAND)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.TOP, True)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.LEFT, True)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.TOP, 6)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.LEFT, self._anchor_left())

        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        panel.set_name("panel")
        panel.set_size_request(PANEL_WIDTH, PANEL_HEIGHT)

        self.out_row = Row("Вывод", "sink")
        self.in_row = Row("Микрофон", "source")
        sep = Gtk.Separator(orientation=Gtk.Orientation.HORIZONTAL)
        panel.pack_start(self.out_row, False, False, 0)
        panel.pack_start(sep, False, False, 0)
        panel.pack_start(self.in_row, False, False, 0)
        self.add(panel)

        provider = Gtk.CssProvider()
        provider.load_from_data(CSS.encode())
        Gtk.StyleContext.add_provider_for_screen(
            Gdk.Screen.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

        self.connect("key-press-event", self.on_key)

        self.out_row.refresh()
        self.in_row.refresh()
        self.show_all()

        GLib.timeout_add_seconds(1, self.poll)

    @staticmethod
    def _anchor_left() -> int:
        """Put the panel under the pointer (i.e. the pulseaudio module clicked)."""
        width = Gdk.Screen.get_default().get_width()
        try:
            x = int(sh("hyprctl", "cursorpos").split(",")[0])
        except Exception:
            x = width - PANEL_WIDTH - 40
        left = x - PANEL_WIDTH // 2
        return max(8, min(left, width - PANEL_WIDTH - 8))

    def poll(self) -> bool:
        for row in (self.out_row, self.in_row):
            if time.monotonic() - row._touched < 1.2:
                continue
            items = row.items()
            cur = row.current()
            sig = (tuple(it["name"] for it in items), cur)
            if sig != row._sig:
                row.refresh()
                continue
            dev = row.find(cur)
            if not dev:
                continue
            vol = volume_percent(dev)
            if int(row.slider.get_value()) != vol:
                row._updating = True
                row.slider.set_value(vol)
                row.value.set_label(f"{vol}%")
                row._updating = False
            muted = bool(dev.get("mute"))
            row.mute.set_label(row.icon_off if (muted or vol == 0) else row.icon_on)
            ctx = row.mute.get_style_context()
            if muted or vol == 0:
                ctx.add_class("muted")
            else:
                ctx.remove_class("muted")
        return True

    def on_key(self, _w, event):
        if event.keyval == Gdk.KEY_Escape:
            self.destroy()
        return False


def main() -> None:
    exit_if_running()
    with open(pid_path(), "w") as f:
        f.write(str(os.getpid()))
    signal.signal(signal.SIGTERM, lambda *_: Gtk.main_quit())
    AudioPanel()
    Gtk.main()
    if os.path.exists(pid_path()):
        os.remove(pid_path())


if __name__ == "__main__":
    main()
