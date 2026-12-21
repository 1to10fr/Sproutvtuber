// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rustyvtuber::app::RustyApp;
use tracing_subscriber::EnvFilter;

fn main() -> eframe::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("rustyvtuber=info,warn")),
        )
        .init();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Rustyvtuber")
            .with_icon(rustyvtuber::ui::app_icon())
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([920.0, 680.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native(
        "Rustyvtuber",
        options,
        Box::new(|cc| Ok(Box::new(RustyApp::new(cc)))),
    )
}
