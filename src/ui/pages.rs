//! Smaller pages: Hotkeys (not built yet) and Settings.

use egui::Ui;

use super::theme::*;
use crate::state::AppState;

pub fn settings(ui: &mut Ui, st: &mut AppState) {
    page_title(ui, "Settings", "Avatar window options and where things are stored.");
    card(ui, |ui| {
        card_title(ui, "Appearance");
        let a = &mut st.settings.appearance;
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Expression fade");
            changed |= ui.add(egui::Slider::new(&mut a.transition_ms, 0..=500).suffix(" ms")).changed();
            ui.label(muted("0 = instant"));
        });
        ui.horizontal(|ui| {
            ui.label("Interface size");
            changed |= ui.add(egui::Slider::new(&mut a.ui_scale, 0.8..=1.6).fixed_decimals(2)).changed();
        });
        ui.horizontal(|ui| {
            ui.label("Max refresh rate");
            for fps in [15u32, 30, 60] {
                if super::widgets::chip(ui, &format!("{fps} fps"), a.max_fps == fps).clicked() {
                    a.max_fps = fps;
                    changed = true;
                }
            }
            ui.label(muted("Lower is lighter on slow PCs"));
        });
        if changed {
            st.mark_dirty();
        }
    });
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
