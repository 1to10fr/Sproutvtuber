//! Studio: live preview, voice status and quick controls.

use egui::{Align, Layout, RichText, Ui, vec2};

use super::theme::*;
use super::widgets::{self, Stage};
use crate::audio::detector::DB_FLOOR;
use crate::avatar::expression::{ControlMode, Expression};
use crate::state::{AppState, ImageState, Page, Visual};

pub fn show(ui: &mut Ui, st: &mut AppState) {
    page_title(ui, "Studio", "Talk and watch your avatar come to life.");
    let avail = ui.available_size();
    let gap = 18.0;
    let side_w = 330.0f32.min(avail.x * 0.4);
    let main_w = avail.x - side_w - gap;
    ui.spacing_mut().item_spacing.x = gap;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2(main_w, avail.y), Layout::top_down(Align::Min), |ui| stage_card(ui, st, avail.y));
        ui.allocate_ui_with_layout(vec2(side_w, avail.y), Layout::top_down(Align::Min), |ui| side_cards(ui, st));
    });
}

fn stage_card(ui: &mut Ui, st: &mut AppState, avail_h: f32) {
    let Visual { shown, image, fell_back, previous, blend, pose, mirror } = st.visual.clone();
    let talking = st.audio.talking;
    card(ui, |ui| {
        ui.horizontal(|ui| {
            card_title(ui, &st.current_character().name.clone());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (t, f, c) = if !st.audio.is_running() {
                    ("Mic off", TRACK, MUTED)
                } else if talking {
                    ("Talking", MINT, INK)
                } else {
                    ("Quiet", LAVENDER_SOFT, LAVENDER_DEEP)
                };
                widgets::pill(ui, t, f, c);
                if let Some(left) = st.mode.remaining(std::time::Instant::now()) {
                    widgets::pill(ui, &format!("Holding {}s", left.as_secs() + 1), PEACH_SOFT, PEACH_DEEP);
                }
                widgets::pill(ui, &st.current_character().label(&shown), LAVENDER_SOFT, LAVENDER_DEEP);
            });
        });
        let stage_h = (avail_h - 240.0).max(220.0);
        match &image {
            ImageState::Ready(tex) => widgets::avatar_stage(
                ui,
                vec2(ui.available_width(), stage_h),
                Stage::Image { tex, prev: previous.as_ref(), blend, pose, mirror },
                talking,
            ),
            _ => widgets::avatar_stage(ui, vec2(ui.available_width(), stage_h), Stage::Placeholder, talking),
        }
        match &image {
            ImageState::Unassigned => {
                ui.horizontal(|ui| {
                    ui.label(muted("No Idle image yet. Showing the sprout mascot."));
                    if ui.add(primary("Add images")).clicked() {
                        st.page = Page::Expressions;
                    }
                });
            }
            ImageState::Broken(msg) => {
                ui.label(RichText::new(msg).color(ROSE_DEEP));
            }
            ImageState::Ready(_) if fell_back => {
                ui.label(muted("No usable Talking image, so Idle stays on screen."));
            }
            ImageState::Ready(_) => {
                ui.label(muted(" "));
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(muted("Expression"));
            if widgets::chip(ui, "Auto", st.mode == ControlMode::Auto).clicked() {
                st.mode = ControlMode::Auto;
            }
            // Show expressions that have an image, plus the two basics.
            for e in st.current_character().all_expressions() {
                let usable = st.current_character().image_path(&e.key()).is_some()
                    || matches!(e, Expression::Idle | Expression::Talking);
                if !usable {
                    continue;
                }
                let selected = st.mode.manual_expression() == Some(&e);
                let label = st.current_character().label(&e);
                if widgets::chip(ui, &label, selected).clicked() {
                    st.mode = if selected { ControlMode::Auto } else { ControlMode::Locked(e) };
                }
            }
        });
    });
}

fn side_cards(ui: &mut Ui, st: &mut AppState) {
    egui::ScrollArea::vertical().id_salt("studio_side").auto_shrink([false, false]).show(ui, |ui| side_cards_inner(ui, st));
}

fn side_cards_inner(ui: &mut Ui, st: &mut AppState) {
    card(ui, |ui| {
        card_title(ui, "Voice");
        widgets::level_meter(ui, st.audio.level_db, st.settings.audio.threshold_db, st.audio.talking, 16.0);
        ui.horizontal(|ui| {
            let db = if st.audio.level_db <= DB_FLOOR + 0.5 { "-inf".to_owned() } else { format!("{:.0}", st.audio.level_db) };
            ui.label(muted(format!("{db} dB")));
            ui.label(muted(format!("threshold {:.0} dB", st.settings.audio.threshold_db)));
        });
        let device = st.audio.device_name().unwrap_or("No microphone running").to_owned();
        ui.label(RichText::new(device).strong());
        if st.audio.stalled {
            ui.label(RichText::new("No audio is arriving from this microphone.").color(PEACH_DEEP));
        }
        ui.horizontal(|ui| {
            if st.audio.is_running() {
                if ui.button("Stop mic").clicked() {
                    st.stop_capture();
                }
            } else if ui.add(primary("Start mic")).clicked() {
                st.start_capture();
            }
            if ui.button("Tune").clicked() {
                st.page = Page::Audio;
            }
        });
    });
    card(ui, |ui| {
        card_title(ui, "Character");
        let current = st.current_character().name.clone();
        let mut pick = None;
        egui::ComboBox::from_id_salt("studio_char").width(ui.available_width()).selected_text(current).show_ui(ui, |ui| {
            for c in &st.settings.characters {
                if ui.selectable_label(c.id == st.settings.current_character, &c.name).clicked() {
                    pick = Some(c.id.clone());
                }
            }
        });
        if let Some(id) = pick {
            st.select_character(&id);
        }
        ui.horizontal(|ui| {
            if ui.button("Edit character").clicked() {
                st.page = Page::Characters;
            }
            if ui.button("Images").clicked() {
                st.page = Page::Expressions;
            }
        });
        ui.separator();
        let m = &mut st.current_character_mut().motion;
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Bounce");
            changed |= ui.add(egui::Slider::new(&mut m.bounce, 0.0..=1.0).show_value(false)).changed();
        });
        ui.horizontal(|ui| {
            ui.label("Breathing");
            changed |= ui.add(egui::Slider::new(&mut m.breathing, 0.0..=1.0).show_value(false)).changed();
        });
        changed |= ui.checkbox(&mut m.mirror, "Mirror image").changed();
        if changed {
            st.mark_dirty();
        }
    });
    card(ui, |ui| {
        card_title(ui, "Avatar window");
        let open = st.settings.avatar_window.open;
        ui.horizontal(|ui| {
            let label = if open { "Hide floating window" } else { "Open floating window" };
            let clicked = if open { ui.button(label).clicked() } else { ui.add(primary(label)).clicked() };
            if clicked {
                st.toggle_avatar_window();
            }
            if ui.button("Options").clicked() {
                st.page = Page::Settings;
            }
        });
        ui.label(muted("A separate window with just your avatar, for OBS."));
    });
}
