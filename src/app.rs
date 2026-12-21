//! The eframe application shell.

use crate::state::AppState;
use crate::ui;

pub struct RustyApp {
    state: AppState,
}

impl RustyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply(&cc.egui_ctx);
        Self { state: AppState::new() }
    }
}

impl eframe::App for RustyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ui::widgets::init_logo(&ctx);
        self.state.tick(&ctx);
        ui::show(ui, &mut self.state);
        ui::avatar_window::show(&ctx, &mut self.state);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.state.shutdown();
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Transparent so the floating avatar window can be see-through. The main
        // window is opaque and fully covered by panels, so this never shows there.
        [0.0, 0.0, 0.0, 0.0]
    }
}
