//! The eframe application shell.

use crate::state::AppState;
use crate::ui;

pub struct SproutApp {
    state: AppState,
}

impl SproutApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply(&cc.egui_ctx);
        Self { state: AppState::new() }
    }
}

impl eframe::App for SproutApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.state.tick(&ctx);
        ui::show(ui, &mut self.state);
    }

    fn on_exit(&mut self) {
        self.state.shutdown();
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        ui::theme::CREAM.to_normalized_gamma_f32()
    }
}
