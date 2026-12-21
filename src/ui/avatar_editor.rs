//! Create, rename and switch character profiles.

use egui::{RichText, Ui};

use super::theme::*;
use crate::state::{AppState, Page};

pub fn show(ui: &mut Ui, st: &mut AppState) {
    page_title(ui, "Characters", "Make as many avatars as you like and switch any time.");

    card(ui, |ui| {
        ui.horizontal(|ui| {
            card_title(ui, "Your characters");
            if ui.add(primary("New character")).clicked() {
                st.add_character();
            }
        });
        let mut pick = None;
        ui.horizontal_wrapped(|ui| {
            for c in &st.settings.characters {
                if super::widgets::chip(ui, &c.name, c.id == st.settings.current_character).clicked() {
                    pick = Some(c.id.clone());
                }
            }
        });
        if let Some(id) = pick {
            st.select_character(&id);
        }
    });

    card(ui, |ui| {
        card_title(ui, "Details");
        let mut changed = false;
        let c = st.current_character_mut();
        ui.horizontal(|ui| {
            ui.label("Name");
            changed |= ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(280.0)).changed();
        });
        ui.label("Description (optional)");
        changed |= ui
            .add(egui::TextEdit::multiline(&mut c.description).desired_rows(3).desired_width(f32::INFINITY))
            .changed();
        if c.name.trim().is_empty() {
            ui.label(RichText::new("A name helps you tell characters apart.").color(WARN));
        }
        if changed {
            st.mark_dirty();
        }
        ui.horizontal(|ui| {
            if ui.button("Duplicate").clicked() {
                st.duplicate_current_character();
            }
            if ui.button("Move earlier").clicked() {
                st.move_current_character(-1);
            }
            if ui.button("Move later").clicked() {
                st.move_current_character(1);
            }
            if ui.add(primary("Edit images")).clicked() {
                st.page = Page::Expressions;
            }
            let busy = st.import_pending();
            let ctx = ui.ctx().clone();
            if ui.add_enabled(!busy, egui::Button::new("Export...")).on_hover_text("Save this character and its images as one .rustyvtuber file").clicked() {
                st.begin_export(&ctx);
            }
            if ui.add_enabled(!busy, egui::Button::new("Import...")).on_hover_text("Add a character from a .rustyvtuber file").clicked() {
                st.begin_import_character(&ctx);
            }
            let id = st.current_character().id.clone();
            if st.settings.characters.len() > 1 {
                if st.confirm_delete.as_deref() == Some(id.as_str()) {
                    ui.label("Delete this profile?");
                    if ui.button("Yes, delete").clicked() {
                        st.delete_character(&id);
                        st.confirm_delete = None;
                    }
                    if ui.button("Keep it").clicked() {
                        st.confirm_delete = None;
                    }
                } else if ui.button("Delete profile").clicked() {
                    st.confirm_delete = Some(id);
                }
            }
        });
        ui.label(muted("Deleting a profile never removes your image files."));
    });
}
