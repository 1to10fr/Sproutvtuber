//! Microphone choice, sensitivity and timing.

use egui::{RichText, Ui};

use super::theme::*;
use super::widgets;
use crate::config::AudioSettings;
use crate::state::AppState;

pub fn show(ui: &mut Ui, st: &mut AppState) {
    page_title(ui, "Audio", "Pick your microphone and tell Rustyvtuber what counts as talking.");

    card(ui, |ui| {
        card_title(ui, "Microphone");
        let selected = match &st.settings.audio.device_id {
            None => "System default".to_owned(),
            Some(id) => st.devices.iter().find(|d| &d.id == id).map(|d| d.name.clone()).unwrap_or_else(|| "Saved microphone (not found)".into()),
        };
        let mut choice: Option<Option<String>> = None;
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("mic").width(340.0).selected_text(selected).show_ui(ui, |ui| {
                if ui.selectable_label(st.settings.audio.device_id.is_none(), "System default").clicked() {
                    choice = Some(None);
                }
                for d in &st.devices {
                    let label = if d.is_default { format!("{} (default)", d.name) } else { d.name.clone() };
                    if ui.selectable_label(st.settings.audio.device_id.as_deref() == Some(d.id.as_str()), label).clicked() {
                        choice = Some(Some(d.id.clone()));
                    }
                }
            });
            if ui.button("Refresh").clicked() {
                st.refresh_devices();
            }
        });
        if let Some(c) = choice {
            st.select_device(c);
        }
        if st.devices.is_empty() {
            ui.label(RichText::new("No microphones found. Plug one in and press Refresh.").color(PEACH_DEEP));
        }
        ui.horizontal(|ui| {
            if st.audio.is_running() {
                if ui.button("Stop microphone").clicked() {
                    st.stop_capture();
                }
            } else if ui.add(primary("Start microphone")).clicked() {
                st.start_capture();
            }
            let mut on = st.settings.audio.capture_on_launch;
            if ui.checkbox(&mut on, "Start automatically").changed() {
                st.settings.audio.capture_on_launch = on;
                st.mark_dirty();
            }
        });
    });

    card(ui, |ui| {
        card_title(ui, "Test your microphone");
        ui.label(muted("Say something. The bar should jump past the lavender marker."));
        widgets::level_meter(ui, st.audio.level_db, st.settings.audio.threshold_db, st.audio.talking, 22.0);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if !st.audio.is_running() {
                widgets::pill(ui, "Microphone is off", TRACK, MUTED);
            } else if st.audio.talking {
                widgets::pill(ui, "Talking detected", MINT, INK);
            } else if st.audio.heard_voice {
                widgets::pill(ui, "Heard you. All good!", MINT_SOFT, MINT_DEEP);
            } else {
                widgets::pill(ui, "Listening...", LAVENDER_SOFT, LAVENDER_DEEP);
            }
        });
        if st.audio.stalled {
            ui.label(RichText::new("No audio is arriving. Check the device or its OS privacy permission.").color(PEACH_DEEP));
        }
    });

    card(ui, |ui| {
        card_title(ui, "Sensitivity and timing");
        let a = &mut st.settings.audio;
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Threshold");
            changed |= ui.add(egui::Slider::new(&mut a.threshold_db, -60.0..=-5.0).suffix(" dB")).changed();
        });
        ui.horizontal(|ui| {
            ui.label("Attack");
            changed |= ui.add(egui::Slider::new(&mut a.attack_ms, 0..=300).suffix(" ms")).changed();
            ui.label(muted("loud this long before Talking"));
        });
        ui.horizontal(|ui| {
            ui.label("Release");
            changed |= ui.add(egui::Slider::new(&mut a.release_ms, 50..=1500).suffix(" ms")).changed();
            ui.label(muted("quiet this long before Idle"));
        });
        ui.horizontal(|ui| {
            let busy = st.audio.calibration_progress();
            let label = if busy.is_some() { "Listening..." } else { "Auto-set threshold" };
            if ui.add_enabled(st.audio.is_running() && busy.is_none(), primary(label)).clicked() {
                st.audio.begin_calibration();
            }
            ui.label(muted("Stay quiet for 2 seconds; the threshold lands just above your background noise."));
        });
        if let Some(p) = st.audio.calibration_progress() {
            ui.add(egui::ProgressBar::new(p).desired_width(260.0));
        }
        let a = &mut st.settings.audio;
        if ui.button("Reset to defaults").clicked() {
            let d = AudioSettings::default();
            a.threshold_db = d.threshold_db;
            a.attack_ms = d.attack_ms;
            a.release_ms = d.release_ms;
            changed = true;
        }
        if changed {
            st.mark_dirty();
        }
    });
}
