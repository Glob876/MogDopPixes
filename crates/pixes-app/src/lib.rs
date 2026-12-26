//! Public library entry point for both native and WASM embeddable builds.
pub mod app;
pub mod art;
pub mod document;
pub mod files;
pub mod i18n;
pub mod icons;
pub mod pixelfont;
pub mod platform;
pub mod raster;
pub mod recents;
pub mod render;
pub mod settings;
pub mod theme;

pub use app::MogDopPixesApp;
pub use theme::ThemeMode;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct EditorHandle {
    runner: eframe::WebRunner,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl EditorHandle {
    /// Unmount the editor and release WebGL/event resources.
    pub fn destroy(&self) {
        self.runner.destroy();
    }

    /// Return true if the app panicked.
    pub fn has_panicked(&self) -> bool {
        self.runner.has_panicked()
    }
}

/// Mount the MogDopPixes egui editor into an existing HTML `<canvas>` element.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn start_editor(
    canvas: web_sys::HtmlCanvasElement,
    theme: Option<String>,
) -> Result<EditorHandle, JsValue> {
    let initial_theme = match theme.as_deref() {
        Some("dark") => Some(ThemeMode::Dark),
        Some("light") => Some(ThemeMode::Light),
        _ => None,
    };

    let runner = eframe::WebRunner::new();
    let web_options = eframe::WebOptions::default();

    runner
        .start(
            canvas,
            web_options,
            Box::new(move |cc| Ok(Box::new(MogDopPixesApp::new(cc, initial_theme)))),
        )
        .await?;

    Ok(EditorHandle { runner })
}
