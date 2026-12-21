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
                            widgets::pill(ui, "Custom", ACCENT_DIM, ACCENT_HI);
                        } else {
                            card_title(ui, expr.default_label());
                            if expr.is_required() {
                                widgets::pill(ui, "Required", SUNKEN, HIGHLIGHT);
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
                            ui.label(RichText::new(m).color(ERR));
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
    blink_card(ui, st, &ctx);
    shout_card(ui, st, &ctx);
    flair_card(ui, st, &ctx);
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
        let color = if dragging { ACCENT_HI } else { RAISED };
        ui.painter().rect_stroke(*r, radius(20.0), egui::Stroke::new(width, color), egui::StrokeKind::Outside);
    }
    let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
    if let Some(path) = dropped.first() {
        let target = if rects.iter().any(|(e, _)| *e == st.drop_target) { st.drop_target.clone() } else { Expression::Idle };
        st.import_path(target, path);
    }
}

/// Optional "eyes closed" frames for Idle and Talking, shown now and then.
fn blink_card(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    card(ui, |ui| {
        card_title(ui, "Blinking");
        ui.label(muted("Add an eyes-closed version of Idle and/or Talking and the avatar blinks on its own."));
        let mut changed = false;
        let b = &mut st.current_character_mut().blink;
        changed |= ui.checkbox(&mut b.enabled, "Blink automatically").changed();
        ui.horizontal(|ui| {
            ui.label("Every");
            changed |= ui.add(egui::Slider::new(&mut b.min_secs, 0.5..=20.0).suffix(" s min")).changed();
            changed |= ui.add(egui::Slider::new(&mut b.max_secs, 0.5..=30.0).suffix(" s max")).changed();
        });
        if b.max_secs < b.min_secs {
            b.max_secs = b.min_secs;
        }
        ui.horizontal(|ui| {
            ui.label("Eyes closed for");
            changed |= ui.add(egui::Slider::new(&mut b.duration_ms, 40..=600).suffix(" ms")).changed();
        });
        if changed {
            st.mark_dirty();
        }
        if ui.button("Test blink").on_hover_text("Blink once right now").clicked() {
            st.test_blink();
            ctx.request_repaint();
        }
        for (key, label) in [("idle_blink", "Idle, eyes closed"), ("talking_blink", "Talking, eyes closed")] {
            let state = st.texture_for_key(ctx, key);
            ui.horizontal(|ui| {
                widgets::thumbnail(ui, if let ImageState::Ready(t) = &state { Some(t) } else { None }, 56.0);
                ui.vertical(|ui| {
                    ui.label(label);
                    if let ImageState::Broken(m) = &state {
                        ui.label(RichText::new(m).color(ERR));
                    }
                    ui.horizontal(|ui| {
                        let assigned = !matches!(state, ImageState::Unassigned);
                        let text = if assigned { "Replace image" } else { "Choose image" };
                        if ui.add_enabled(!st.import_pending(), primary(text)).clicked() {
                            st.begin_import_key(ctx, key.to_owned());
                        }
                        if assigned && ui.button("Remove image").clicked() {
                            st.current_character_mut().clear_image(key);
                            st.mark_dirty();
                        }
                    });
                });
            });
        }
    });
}

/// Optional image used when you get much louder than usual.
fn shout_card(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    card(ui, |ui| {
        card_title(ui, "Loud / shouting");
        ui.label(muted("An optional Talking image that shows when you're much louder than your normal talking level."));
        let key = "talking_loud";
        let mut changed = false;
        let sh = &mut st.current_character_mut().shout;
        changed |= ui.checkbox(&mut sh.enabled, "Switch to the loud image").changed();
        ui.horizontal(|ui| {
            ui.label("Louder than threshold by");
            changed |= ui.add(egui::Slider::new(&mut sh.extra_db, 3.0..=40.0).suffix(" dB")).changed();
        });
        if changed {
            st.mark_dirty();
        }
        let state = st.texture_for_key(ctx, key);
        ui.horizontal(|ui| {
            widgets::thumbnail(ui, if let ImageState::Ready(t) = &state { Some(t) } else { None }, 56.0);
            if let ImageState::Broken(m) = &state {
                ui.label(RichText::new(m).color(ERR));
            }
            let assigned = !matches!(state, ImageState::Unassigned);
            if ui.add_enabled(!st.import_pending(), primary(if assigned { "Replace image" } else { "Choose image" })).clicked() {
                st.begin_import_key(ctx, key.to_owned());
            }
            if assigned && ui.button("Remove image").clicked() {
                st.current_character_mut().clear_image(key);
                st.mark_dirty();
            }
        });
    });
}

/// Pop animation, sleeping image and talking flap.
fn flair_card(ui: &mut Ui, st: &mut AppState, ctx: &egui::Context) {
    card(ui, |ui| {
        card_title(ui, "Extras");
        let mut changed = false;
        let f = &mut st.current_character_mut().flair;
        ui.horizontal(|ui| {
            ui.label("Pop when you start talking");
            changed |= ui.add(egui::Slider::new(&mut f.pop, 0.0..=1.0).show_value(false)).changed();
        });
        changed |= ui.checkbox(&mut f.sleep_enabled, "Show the sleeping image when quiet for a while").changed();
        ui.horizontal(|ui| {
            ui.label("Fall asleep after");
            changed |= ui.add(egui::Slider::new(&mut f.sleep_after_secs, 5..=1800).suffix(" s")).changed();
        });
        changed |= ui.checkbox(&mut f.flap_enabled, "Flap between two talking images").changed();
        ui.horizontal(|ui| {
            ui.label("Swap every");
            changed |= ui.add(egui::Slider::new(&mut f.flap_ms, 60..=600).suffix(" ms")).changed();
        });
        if changed {
            st.mark_dirty();
        }
        for (key, label) in [("sleeping", "Sleeping (Idle, eyes shut)"), ("talking_alt", "Talking, second frame")] {
            let state = st.texture_for_key(ctx, key);
            ui.horizontal(|ui| {
                widgets::thumbnail(ui, if let ImageState::Ready(t) = &state { Some(t) } else { None }, 56.0);
                ui.vertical(|ui| {
                    ui.label(label);
                    if let ImageState::Broken(m) = &state {
                        ui.label(RichText::new(m).color(ERR));
                    }
                    ui.horizontal(|ui| {
                        let assigned = !matches!(state, ImageState::Unassigned);
                        if ui.add_enabled(!st.import_pending(), primary(if assigned { "Replace image" } else { "Choose image" })).clicked() {
                            st.begin_import_key(ctx, key.to_owned());
                        }
                        if assigned && ui.button("Remove image").clicked() {
                            st.current_character_mut().clear_image(key);
                            st.mark_dirty();
                        }
                    });
                });
            });
        }
    });
}
