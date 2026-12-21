//! Smaller pages: Hotkeys (not built yet) and Settings.

use egui::Ui;

use super::theme::*;
use crate::state::AppState;

fn graphics_card(ui: &mut Ui, st: &mut AppState) {
    use crate::config::RendererChoice;
    card(ui, |ui| {
        card_title(ui, "Graphics");
        ui.label(muted(format!("Running now: {}", crate::platform::active_renderer().label())));
        ui.horizontal_wrapped(|ui| {
            for r in RendererChoice::ALL {
                if super::widgets::chip(ui, r.label(), st.settings.renderer == r).clicked() {
                    st.settings.renderer = r;
                    st.mark_dirty();
                }
            }
        });
        if st.settings.renderer != crate::platform::active_renderer() {
            ui.label(egui::RichText::new("Restart Rustyvtuber to apply.").color(WARN));
        }
        ui.label(muted("Standard: safest. Transparent avatar: tries to make the floating window see-through. OpenGL: also transparent on many PCs, but some graphics drivers draw the main window wrongly. If the app ever looks broken, start it with the shortcut named after another mode."));
    });
}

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
    graphics_card(ui, st);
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
