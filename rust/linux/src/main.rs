fn main() {
    if let Err(error) = cubiclantern_desktop::run() {
        eprintln!("CubicLantern failed: {error}");
        std::process::exit(1);
    }
}
