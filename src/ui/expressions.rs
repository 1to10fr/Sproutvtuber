//! Assign PNGs to expressions and manage custom ones.

use egui::{RichText, Ui};

use super::theme::*;
use super::widgets;
use crate::avatar::expression::Expression;
use crate::state::{AppState, ImageState};

pub fn show(ui: &mut Ui, st: &mut AppState) {
    let name = st.current_character().name.clone();
    page_title(ui, "Expressions", &format!("Images for {name}. Every expression except Idle is optional."));
    let ctx = ui.ctx().clone();

    if ui.button("Reload images").on_hover_text("Re-read image files, e.g. after moving them back").clicked() {
        st.reload_images();
    }
    if ui.add(primary("Add custom expression")).clicked() {
        let n = st.current_character().custom_expressions.len() + 1;
        st.current_character_mut().add_custom(&format!("Custom {n}"));
        st.mark_dirty();
    }

    let mut delete_custom: Option<String> = None;
    for expr in st.current_character().all_expressions() {
        let state = st.texture_for(&ctx, &expr);
        let custom_id = if let Expression::Custom(id) = &expr { Some(id.clone()) } else { None };
        card(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::thumbnail(ui, if let ImageState::Ready(t) = &state { Some(t) } else { None }, 84.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        if let Some(id) = &custom_id {
                            let mut changed = false;
                            if let Some(c) = st.current_character_mut().custom_expressions.iter_mut().find(|c| &c.id == id) {
                                changed = ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(180.0)).changed();
                            }
                            if changed {
                                st.mark_dirty();
                            }
                            widgets::pill(ui, "Custom", MINT_SOFT, MINT_DEEP);
                        } else {
                            card_title(ui, expr.default_label());
                            if expr.is_required() {
                                widgets::pill(ui, "Required", LAVENDER_SOFT, LAVENDER_DEEP);
                            } else {
                                widgets::pill(ui, "Optional", TRACK, MUTED);
                            }
                        }
                    });
                    match &state {
                        ImageState::Unassigned => {
                            ui.label(muted(if expr.is_required() {
                                "No image yet. Add one so your avatar shows up."
                            } else {
                                "No image. This expression can't be shown until you add one."
                            }));
                        }
                        ImageState::Ready(t) => {
                            let s = t.resolution();
                            ui.label(muted(format!("{} x {} px", s[0], s[1])));
                        }
                        ImageState::Broken(m) => {
                            ui.label(RichText::new(m).color(ROSE_DEEP));
                        }
                    }
                    ui.horizontal(|ui| {
                        let assigned = !matches!(state, ImageState::Unassigned);
                        let label = if assigned { "Replace image" } else { "Choose image" };
                        if ui.add_enabled(!st.import_pending(), primary(label)).clicked() {
                            st.begin_import(&ctx, expr.clone());
                        }
                        if assigned && !expr.is_required() && ui.button("Remove image").clicked() {
                            st.current_character_mut().clear_image(&expr.key());
                            st.mark_dirty();
                        }
                        if let Some(id) = &custom_id {
                            if ui.button("Delete expression").clicked() {
                                delete_custom = Some(id.clone());
                            }
                        }
                    });
                });
            });
        });
    }
    if let Some(id) = delete_custom {
        // Leave a locked/temporary mode pointing at a deleted expression? Reset to Auto.
        if st.mode.manual_expression() == Some(&Expression::Custom(id.clone())) {
            st.mode = Default::default();
        }
        st.current_character_mut().remove_custom(&id);
        st.mark_dirty();
    }
    ui.label(muted("Removing or replacing an image never deletes your original files."));
}
