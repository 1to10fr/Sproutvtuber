// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rustyvtuber::app::RustyApp;
use rustyvtuber::config::{RendererChoice, paths};
use tracing_subscriber::EnvFilter;

/// `--renderer <name>` beats `RUSTYVTUBER_RENDERER`, which beats the saved setting.
fn choose_renderer() -> RendererChoice {
    let args: Vec<String> = std::env::args().collect();
    let from_args = args
        .windows(2)
        .find(|w| w[0] == "--renderer")
        .map(|w| w[1].clone())
        .or_else(|| args.iter().find_map(|a| a.strip_prefix("--renderer=").map(str::to_owned)));
    from_args
        .or_else(|| std::env::var("RUSTYVTUBER_RENDERER").ok())
        .and_then(|v| RendererChoice::from_arg(&v))
        .unwrap_or_else(saved_renderer)
}

/// Read just the renderer field, without the side effects of a full settings load.
fn saved_renderer() -> RendererChoice {
    std::fs::read_to_string(paths::settings_file(&paths::app_dir()))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("renderer").cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

fn main() -> eframe::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("rustyvtuber=info,warn")),
        )
        .init();

    let choice = choose_renderer();
    rustyvtuber::platform::set_active_renderer(choice);
    tracing::info!(renderer = choice.arg(), "starting");
    // A transparent main surface is needed for see-through child windows on most setups,
    // but it corrupts the main window on some Windows OpenGL drivers, so it is opt-in there.
    let transparent_root = match choice {
        RendererChoice::Wgpu => false,
        RendererChoice::WgpuTransparent => true,
        RendererChoice::Glow => cfg!(not(target_os = "windows")),
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Rustyvtuber")
            .with_icon(rustyvtuber::ui::app_icon())
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([920.0, 680.0])
            .with_transparent(transparent_root),
        renderer: if choice == RendererChoice::Glow { eframe::Renderer::Glow } else { eframe::Renderer::Wgpu },
        ..Default::default()
    };

    eframe::run_native(
        "Rustyvtuber",
        options,
        Box::new(|cc| Ok(Box::new(RustyApp::new(cc)))),
    )
}
