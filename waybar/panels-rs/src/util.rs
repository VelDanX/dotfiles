use gtk::prelude::CssProviderExt;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Run a command and return its stdout.
pub fn sh(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

/// Path for the single-instance pid file of a panel.
pub fn pid_path(name: &str) -> PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(dir).join(format!("waybar-{}.pid", name))
}

/// If the panel is already open, close it and exit — second run toggles it off.
pub fn exit_if_running(name: &str) {
    let path = pid_path(name);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(pid) = raw.trim().parse::<i32>() {
            let _ = Command::new("kill").arg(pid.to_string()).status();
        }
        let _ = fs::remove_file(&path);
        std::process::exit(0);
    }
}

pub fn write_pid(name: &str) {
    let _ = fs::write(pid_path(name), std::process::id().to_string());
}

pub fn clear_pid(name: &str) {
    let _ = fs::remove_file(pid_path(name));
}

/// Add our CSS to the default screen.
pub fn load_css(css: &str) {
    let provider = gtk::CssProvider::new();
    provider
        .load_from_data(css.as_bytes())
        .expect("failed to load css");
    let screen = gtk::gdk::Screen::default().expect("no screen");
    gtk::StyleContext::add_provider_for_screen(
        &screen,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}
