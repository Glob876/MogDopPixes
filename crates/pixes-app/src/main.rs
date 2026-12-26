#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Native desktop launcher for MogDopPixes (egui).
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MogDopPixes")
            .with_inner_size([1440.0, 940.0])
            .with_min_inner_size([360.0, 540.0]),
        ..Default::default()
    };

    eframe::run_native(
        "MogDopPixes",
        native_options,
        Box::new(|cc| Ok(Box::new(mogdoppixes_app::MogDopPixesApp::new(cc, None)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {}
