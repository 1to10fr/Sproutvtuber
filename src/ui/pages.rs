//! Smaller pages: Hotkeys (not built yet) and Settings.

use egui::Ui;

use super::theme::*;
use crate::state::AppState;

pub fn hotkeys(ui: &mut Ui) {
    page_title(ui, "Hotkeys", "Global shortcuts for expressions are coming in Milestone 0.2.");
    card(ui, |ui| {
        card_title(ui, "Not available yet");
        ui.label("Nothing here works yet. Until then, switch expressions from the Studio page.");
        ui.label(muted("Plan: per-expression shortcuts, back-to-auto, show/hide avatar, switch character, toggle mic, with conflict detection."));
    });
}

pub fn settings(ui: &mut Ui, st: &mut AppState) {
    page_title(ui, "Settings", "Where things are stored.");
    card(ui, |ui| {
        card_title(ui, "Data folder");
        ui.label(muted("Settings and imported images live here:"));
        let path = st.app_dir.display().to_string();
        ui.add(egui::Label::new(&path).selectable(true).wrap());
        if ui.button("Copy path").clicked() {
            ui.ctx().copy_text(path);
        }
        ui.label(muted("Set SPROUTTUBER_HOME to use a different folder (handy for a portable install)."));
    });
    card(ui, |ui| {
        card_title(ui, "About");
        ui.label("SproutTuber 0.1 · a PNGTuber app written in Rust.");
    });
}
