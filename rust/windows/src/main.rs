#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = cubiclantern_desktop::run() {
        eprintln!("CubicLantern failed: {error}");
        std::process::exit(1);
    }
}
