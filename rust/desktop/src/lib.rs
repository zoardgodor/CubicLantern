mod app;
mod i18n;
mod screens;

pub fn run() -> eframe::Result {
    eframe::run_native(
        "CubicLantern Server Manager",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([1180.0, 780.0])
                .with_min_inner_size([820.0, 560.0]),
            ..Default::default()
        },
        Box::new(|_| Ok(Box::new(app::DesktopApp::new()))),
    )
}
