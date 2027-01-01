mod audio;
mod calendar;
mod util;

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    match arg.as_str() {
        "audio" => audio::run(),
        "calendar" => calendar::run(),
        _ => eprintln!("usage: waybar-panels <audio|calendar>"),
    }
}
