#!/usr/bin/env python3
"""Calendar popup for waybar: opens as a layer-shell surface under the clock."""

import os
import signal
import subprocess
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gtk, Gdk, GLib, GtkLayerShell  # noqa: E402

CSS = """
window { background-color: transparent; }
#panel {
    background-color: #1e1e2e;
    border: 1px solid #313244;
    border-radius: 8px;
    padding: 6px;
}
calendar {
    background-color: transparent;
    border: none;
    color: #cdd6f4;
    font-family: "JetBrainsMono Nerd Font", sans-serif;
    font-size: 13px;
}
calendar:selected { background-color: #45475a; color: #cdd6f4; border-radius: 6px; }
calendar.header { border-bottom: 1px solid #313244; }
calendar.highlight { color: #6c7086; }
calendar.button { color: #a6adc8; }
"""


def pid_file() -> str:
    return f"/tmp/waybar-calendar-{os.getuid()}.pid"


def toggle_out() -> None:
    try:
        with open(pid_file()) as f:
            pid = int(f.read().strip())
        os.kill(pid, signal.SIGTERM)
        os.remove(pid_file())
        sys.exit(0)
    except Exception:
        pass


class CalendarPopup(Gtk.Window):
    def __init__(self) -> None:
        super().__init__()
        self.set_title("calendar")
        self.set_decorated(False)
        self.set_resizable(False)
        self.set_skip_taskbar_hint(True)

        GtkLayerShell.init_for_window(self)
        GtkLayerShell.set_layer(self, GtkLayerShell.Layer.OVERLAY)
        GtkLayerShell.set_keyboard_mode(self, GtkLayerShell.KeyboardMode.ON_DEMAND)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.TOP, True)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.LEFT, True)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.TOP, 6)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.LEFT, 8)

        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        panel.set_name("panel")
        cal = Gtk.Calendar()
        panel.pack_start(cal, False, False, 0)
        self.add(panel)

        provider = Gtk.CssProvider()
        provider.load_from_data(CSS.encode())
        Gtk.StyleContext.add_provider_for_screen(
            Gdk.Screen.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

        self.connect("key-press-event", self.on_key)
        self.connect("button-press-event", self.on_click)
        self.connect("destroy", lambda *_: os.remove(pid_file()) if os.path.exists(pid_file()) else None)
        self.show_all()
        GLib.idle_add(self.place)

    def place(self) -> bool:
        """Center the popup under the pointer (the clock that was clicked)."""
        width = self.get_allocated_width()
        screen = Gdk.Screen.get_default().get_width()
        try:
            x = int(subprocess.run(["hyprctl", "cursorpos"], capture_output=True, text=True).stdout.split(",")[0])
        except Exception:
            x = screen // 2
        left = max(8, min(x - width // 2, screen - width - 8))
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.LEFT, left)
        return False

    def on_key(self, _w, event):
        if event.keyval == Gdk.KEY_Escape:
            self.destroy()
        return False

    def on_click(self, _w, event):
        if event.type == Gdk.EventType.BUTTON_PRESS and event.button == 3:
            self.destroy()
        return False


def main() -> None:
    if os.path.exists("/tmp/waybar-calendar-%d.pid" % os.getuid()):
        toggle_out()
    with open(pid_file(), "w") as f:
        f.write(str(os.getpid()))
    signal.signal(signal.SIGTERM, lambda *_: Gtk.main_quit())
    CalendarPopup()
    Gtk.main()
    if os.path.exists(pid_file()):
        os.remove(pid_file())


if __name__ == "__main__":
    main()
