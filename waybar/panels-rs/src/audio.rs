use std::process::Command;

use gtk::prelude::*;
use gtk::{gdk, glib, pango, Box as GtkBox, Button, ComboBoxText, Label, Orientation, Scale, Separator, Window};
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use serde_json::Value;

const CSS: &str = r#"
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
"#;

const PANEL_WIDTH: i32 = 280;
const PANEL_HEIGHT: i32 = 230;

const ICON_SPEAKER_ON: &str = "\u{f057e}";
const ICON_SPEAKER_OFF: &str = "\u{f075f}";
const ICON_MIC_ON: &str = "\u{f036c}";
const ICON_MIC_OFF: &str = "\u{f036d}";

// ---------- pactl helpers ----------

fn json_list(kind: &str) -> Vec<Value> {
    serde_json::from_str(&crate::util::sh("pactl", &["--format=json", "list", kind])).unwrap_or_default()
}

fn sinks() -> Vec<Value> {
    json_list("sinks")
}

fn sources() -> Vec<Value> {
    json_list("sources")
        .into_iter()
        .filter(|s| !s["name"].as_str().unwrap_or("").ends_with(".monitor"))
        .collect()
}

fn default_sink() -> String {
    crate::util::sh("pactl", &["get-default-sink"]).trim().to_string()
}

fn default_source() -> String {
    crate::util::sh("pactl", &["get-default-source"]).trim().to_string()
}

fn volume_percent(dev: &Value) -> i32 {
    if let Some(vol) = dev.get("volume").and_then(|v| v.as_object()) {
        for spec in vol.values() {
            if let Some(p) = spec.get("value_percent").and_then(|v| v.as_str()) {
                return p.trim_end_matches('%').parse().unwrap_or(0);
            }
        }
    }
    0
}

fn name_of(dev: &Value) -> &str {
    dev["name"].as_str().unwrap_or("")
}

fn desc_of(dev: &Value) -> &str {
    dev["description"].as_str().unwrap_or("")
}

// ---------- one device section ----------

struct Row {
    kind: &'static str,
    container: GtkBox,
    combo: ComboBoxText,
    mute: Button,
    slider: Scale,
    value: Label,
    updating: std::cell::Cell<bool>,
    touched: std::cell::Cell<Option<std::time::Instant>>,
    sig: std::cell::RefCell<Option<String>>,
}

impl Row {
    fn new(kind: &'static str, title: &str) -> std::rc::Rc<Self> {
        let container = GtkBox::new(Orientation::Vertical, 6);

        let section = Label::new(Some(&title.to_uppercase()));
        section.set_xalign(0.0);
        section.style_context().add_class("section");
        container.add(&section);

        let combo = ComboBoxText::new();
        combo.set_hexpand(true);
        combo.set_size_request(150, -1);
        for cell in combo.cells() {
            if let Ok(text_cell) = cell.downcast::<gtk::CellRendererText>() {
                text_cell.set_property("ellipsize", pango::EllipsizeMode::End);
                text_cell.set_property("max-width-chars", 22);
            }
        }
        container.add(&combo);

        let hbox = GtkBox::new(Orientation::Horizontal, 8);
        let mute = Button::new();
        hbox.pack_start(&mute, false, false, 0);
        let slider = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 1.0);
        slider.set_draw_value(false);
        slider.set_hexpand(true);
        hbox.pack_start(&slider, true, true, 0);
        let value = Label::new(None);
        value.style_context().add_class("value");
        value.set_xalign(1.0);
        hbox.pack_end(&value, false, false, 0);
        container.add(&hbox);

        let row = std::rc::Rc::new(Row {
            kind,
            container,
            combo,
            mute,
            slider,
            value,
            updating: std::cell::Cell::new(false),
            touched: std::cell::Cell::new(None),
            sig: std::cell::RefCell::new(None),
        });

        {
            let r = row.clone();
            row.combo.connect_changed(move |_| r.on_combo());
        }
        {
            let r = row.clone();
            row.mute.connect_clicked(move |_| r.on_mute());
        }
        {
            let r = row.clone();
            row.slider.connect_value_changed(move |s| r.on_slider(s));
        }

        row
    }

    fn items(&self) -> Vec<Value> {
        if self.kind == "sink" {
            sinks()
        } else {
            sources()
        }
    }

    fn current(&self) -> String {
        if self.kind == "sink" {
            default_sink()
        } else {
            default_source()
        }
    }

    fn find(&self, name: &str) -> Option<Value> {
        self.items().into_iter().find(|d| name_of(d) == name)
    }

    fn icon_on(&self) -> &'static str {
        if self.kind == "sink" {
            ICON_SPEAKER_ON
        } else {
            ICON_MIC_ON
        }
    }

    fn icon_off(&self) -> &'static str {
        if self.kind == "sink" {
            ICON_SPEAKER_OFF
        } else {
            ICON_MIC_OFF
        }
    }

    fn set_mute_look(&self, muted: bool) {
        self.mute.set_label(if muted { self.icon_off() } else { self.icon_on() });
        let ctx = self.mute.style_context();
        if muted {
            ctx.add_class("muted");
        } else {
            ctx.remove_class("muted");
        }
    }

    fn refresh(self: &std::rc::Rc<Self>) {
        self.updating.set(true);
        let items = self.items();
        let cur = self.current();
        let sig = format!(
            "{}|{}",
            items.iter().map(name_of).collect::<Vec<_>>().join(","),
            cur
        );
        if self.sig.borrow().as_deref() != Some(sig.as_str()) {
            *self.sig.borrow_mut() = Some(sig);
            self.combo.remove_all();
            for it in &items {
                self.combo.append(Some(name_of(it)), desc_of(it));
            }
            self.combo.set_active_id(Some(cur.as_str()));
        }
        if let Some(dev) = items.iter().find(|d| name_of(d) == cur) {
            let vol = volume_percent(dev);
            self.slider.set_value(vol as f64);
            self.value.set_text(&format!("{}%", vol));
            let muted = dev["mute"].as_bool().unwrap_or(false) || vol == 0;
            self.set_mute_look(muted);
        }
        self.updating.set(false);
    }

    fn on_combo(self: &std::rc::Rc<Self>) {
        if self.updating.get() {
            return;
        }
        let Some(name) = self.combo.active_id() else { return };
        let name = name.to_string();
        let _ = Command::new("pactl")
            .args([format!("set-default-{}", self.kind), name.clone()])
            .status();
        if self.kind == "sink" {
            for s in json_list("sink-inputs") {
                if let Some(idx) = s["index"].as_i64() {
                    let _ = Command::new("pactl")
                        .args(["move-sink-input", &idx.to_string(), &name])
                        .status();
                }
            }
        }
        self.touched.set(Some(std::time::Instant::now()));
        self.refresh();
    }

    fn on_mute(self: &std::rc::Rc<Self>) {
        let target = format!("@DEFAULT_{}@", self.kind.to_uppercase());
        let _ = Command::new("pactl")
            .args([format!("set-{}-mute", self.kind), target, "toggle".into()])
            .status();
        self.touched.set(Some(std::time::Instant::now()));
        self.refresh();
    }

    fn on_slider(self: &std::rc::Rc<Self>, scale: &Scale) {
        if self.updating.get() {
            return;
        }
        let vol = scale.value() as i32;
        self.touched.set(Some(std::time::Instant::now()));
        let _ = Command::new("pactl")
            .args([
                format!("set-{}-volume", self.kind),
                format!("@DEFAULT_{}@", self.kind.to_uppercase()),
                format!("{}%", vol),
            ])
            .status();
        self.value.set_text(&format!("{}%", vol));
    }

    fn poll(self: &std::rc::Rc<Self>) {
        if let Some(t) = self.touched.get() {
            if t.elapsed().as_millis() < 1200 {
                return;
            }
        }
        let items = self.items();
        let cur = self.current();
        let sig = format!(
            "{}|{}",
            items.iter().map(name_of).collect::<Vec<_>>().join(","),
            cur
        );
        if self.sig.borrow().as_deref() != Some(sig.as_str()) {
            self.refresh();
            return;
        }
        if let Some(dev) = items.iter().find(|d| name_of(d) == cur) {
            let vol = volume_percent(dev);
            if self.slider.value() as i32 != vol {
                self.updating.set(true);
                self.slider.set_value(vol as f64);
                self.value.set_text(&format!("{}%", vol));
                self.updating.set(false);
            }
            let muted = dev["mute"].as_bool().unwrap_or(false) || vol == 0;
            self.set_mute_look(muted);
        }
    }
}

// ---------- the panel ----------

fn anchor_left() -> i32 {
    let width = gdk::Display::default()
        .and_then(|d| d.primary_monitor().or_else(|| d.monitor(0)))
        .map(|m| m.geometry().width())
        .unwrap_or(1920);
    let x: i32 = crate::util::sh("hyprctl", &["cursorpos"])
        .split(',')
        .next()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(width - PANEL_WIDTH - 40);
    (x - PANEL_WIDTH / 2).clamp(8, width - PANEL_WIDTH - 8)
}

pub fn run() {
    crate::util::exit_if_running("audio");
    crate::util::write_pid("audio");

    gtk::init().expect("gtk init failed");

    let window = Window::new(gtk::WindowType::Toplevel);
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::OnDemand);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, true);
    window.set_layer_shell_margin(Edge::Top, 6);
    window.set_layer_shell_margin(Edge::Left, anchor_left());
    window.set_decorated(false);
    window.set_resizable(false);
    window.set_skip_taskbar_hint(true);

    let panel = GtkBox::new(Orientation::Vertical, 10);
    panel.set_widget_name("panel");
    panel.set_size_request(PANEL_WIDTH, PANEL_HEIGHT);

    let out_row = Row::new("sink", "Вывод");
    let in_row = Row::new("source", "Микрофон");
    let sep = Separator::new(Orientation::Horizontal);
    panel.pack_start(&out_row.container, false, false, 0);
    panel.pack_start(&sep, false, false, 0);
    panel.pack_start(&in_row.container, false, false, 0);
    window.add(&panel);

    crate::util::load_css(CSS);

    out_row.refresh();
    in_row.refresh();
    window.show_all();

    window.connect_key_press_event(|_, ev| {
        if ev.keyval() == gdk::keys::constants::Escape {
            std::process::exit(0);
        }
        glib::Propagation::Proceed
    });

    {
        let out_row = out_row.clone();
        let in_row = in_row.clone();
        glib::timeout_add_seconds_local(1, move || {
            out_row.poll();
            in_row.poll();
            glib::ControlFlow::Continue
        });
    }

    window.connect_destroy(|_| crate::util::clear_pid("audio"));
    gtk::main();
}
