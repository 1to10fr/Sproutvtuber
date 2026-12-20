//! Smaller pages: Hotkeys (not built yet) and Settings.

use egui::Ui;

use super::theme::*;
use crate::state::AppState;

pub fn settings(ui: &mut Ui, st: &mut AppState) {
    page_title(ui, "Settings", "Avatar window options and where things are stored.");
    super::avatar_window::options_card(ui, st);
    card(ui, |ui| {
        card_title(ui, "Data folder");
        ui.label(muted("Settings and imported images live here:"));
        let path = st.app_dir.display().to_string();
        ui.add(egui::Label::new(&path).selectable(true).wrap());
        if ui.button("Copy path").clicked() {
            ui.ctx().copy_text(path);
        }
        ui.label(muted("Set RUSTYVTUBER_HOME to use a different folder (handy for a portable install)."));
    });
    card(ui, |ui| {
        card_title(ui, "About");
        ui.label("Rustyvtuber 0.1 · a PNGTuber app written in Rust.");
    });
}
