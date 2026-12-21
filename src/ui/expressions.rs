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

    ui.label(muted("Tip: click a card, then drag a PNG file anywhere onto this window to set that expression."));
    let mut delete_custom: Option<String> = None;
    let mut rects: Vec<(Expression, egui::Rect)> = Vec::new();
    for expr in st.current_character().all_expressions() {
        let state = st.texture_for(&ctx, &expr);
        let custom_id = if let Expression::Custom(id) = &expr { Some(id.clone()) } else { None };
        let (_, rect) = card_with_rect(ui, |ui| {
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
        rects.push((expr.clone(), rect));
    }
    handle_drops(ui, st, &rects);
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

/// Click a card to choose where dropped files go; draw a highlight around it.
fn handle_drops(ui: &mut Ui, st: &mut AppState, rects: &[(Expression, egui::Rect)]) {
    let ctx = ui.ctx().clone();
    if ctx.input(|i| i.pointer.primary_clicked()) {
        if let Some(p) = ctx.input(|i| i.pointer.interact_pos()) {
            if let Some((e, _)) = rects.iter().find(|(_, r)| r.contains(p)) {
                st.drop_target = e.clone();
            }
        }
    }
    let dragging = ctx.input(|i| !i.raw.hovered_files.is_empty());
    if let Some((_, r)) = rects.iter().find(|(e, _)| *e == st.drop_target) {
        let width = if dragging { 4.0 } else { 1.5 };
        let color = if dragging { MINT_DEEP } else { LAVENDER };
        ui.painter().rect_stroke(*r, radius(20.0), egui::Stroke::new(width, color), egui::StrokeKind::Outside);
    }
    let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
    if let Some(path) = dropped.first() {
        let target = if rects.iter().any(|(e, _)| *e == st.drop_target) { st.drop_target.clone() } else { Expression::Idle };
        st.import_path(target, path);
    }
}
