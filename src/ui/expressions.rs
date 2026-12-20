//! Assign PNGs to expressions.

use egui::{RichText, Ui};

use super::theme::*;
use super::widgets;
use crate::avatar::expression::Expression;
use crate::state::{AppState, ImageState};

pub fn show(ui: &mut Ui, st: &mut AppState) {
    let name = st.current_character().name.clone();
    page_title(ui, "Expressions", &format!("Images for {name}. Transparent PNGs keep their see-through edges."));
    let ctx = ui.ctx().clone();

    for expr in Expression::ALL {
        let state = st.texture_for(&ctx, expr);
        card(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::thumbnail(ui, if let ImageState::Ready(t) = &state { Some(t) } else { None }, 110.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        card_title(ui, expr.label());
                        if expr.is_required() {
                            widgets::pill(ui, "Required", LAVENDER_SOFT, LAVENDER_DEEP);
                        } else {
                            widgets::pill(ui, "Optional", TRACK, MUTED);
                        }
                    });
                    match &state {
                        ImageState::Unassigned => {
                            ui.label(muted(if expr.is_required() {
                                "No image yet. Add one so your avatar shows up."
                            } else {
                                "No image. Idle is shown while you talk."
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
                            st.begin_import(&ctx, expr);
                        }
                        if assigned && !expr.is_required() && ui.button("Remove").clicked() {
                            st.current_character_mut().clear_image(expr.key());
                            st.mark_dirty();
                        }
                    });
                });
            });
        });
    }
    ui.label(muted("Removing or replacing an image never deletes your original files."));
}
