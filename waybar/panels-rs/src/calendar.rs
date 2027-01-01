use gtk::prelude::*;
use gtk::{gdk, glib, Calendar, Window};
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

const CSS: &str = r#"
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
"#;

pub fn run() {
    crate::util::exit_if_running("calendar");
    crate::util::write_pid("calendar");

    gtk::init().expect("gtk init failed");

    let window = Window::new(gtk::WindowType::Toplevel);
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::OnDemand);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_layer_shell_margin(Edge::Top, 6);
    window.set_decorated(false);
    window.set_resizable(false);
    window.set_skip_taskbar_hint(true);

    let panel = gtk::Box::new(gtk::Orientation::Vertical, 0);
    panel.set_widget_name("panel");
    panel.set_halign(gtk::Align::Center);
    let cal = Calendar::new();
    panel.add(&cal);
    window.add(&panel);

    crate::util::load_css(CSS);

    window.show_all();

    window.connect_key_press_event(|_, ev| {
        if ev.keyval() == gdk::keys::constants::Escape {
            std::process::exit(0);
        }
        glib::Propagation::Proceed
    });
    window.connect_destroy(|_| crate::util::clear_pid("calendar"));

    gtk::main();
}
