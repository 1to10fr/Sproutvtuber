// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rustyvtuber::app::RustyApp;
use tracing_subscriber::EnvFilter;

#[cfg(feature = "wgpu")]
fn renderer() -> eframe::Renderer {
    eframe::Renderer::Wgpu
}

#[cfg(not(feature = "wgpu"))]
fn renderer() -> eframe::Renderer {
    eframe::Renderer::Glow
}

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
            .with_min_inner_size([920.0, 680.0])
            // The renderer picks one pixel format for every window, so the root must
            // allow transparency for the floating avatar window to be see-through.
            .with_transparent(true),
        renderer: renderer(),
        ..Default::default()
    };

    eframe::run_native(
        "Rustyvtuber",
        options,
        Box::new(|cc| Ok(Box::new(RustyApp::new(cc)))),
    )
}
