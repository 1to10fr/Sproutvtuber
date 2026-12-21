//! Assign keyboard shortcuts to expressions and actions.

use egui::{Event, RichText, Ui};

use super::theme::*;
use super::widgets;
use crate::input::{Action, HotkeyMode, Shortcut};
use crate::state::{AppState, NoticeLevel};

pub fn show(ui: &mut Ui, st: &mut AppState) {
    page_title(ui, "Hotkeys", "Press a shortcut to switch expressions, even while a game or OBS has focus.");
    capture_recording(ui, st);

    card(ui, |ui| {
        card_title(ui, "How it works");
        if let Some(e) = &st.hotkeys.init_error {
            ui.label(RichText::new(e).color(WARN));
        } else if cfg!(target_os = "linux") && std::env::var("XDG_SESSION_TYPE").is_ok_and(|v| v == "wayland") {
            ui.label(RichText::new("You're on Wayland, which doesn't let apps listen for keys globally. Shortcuts will work while Rustyvtuber is the active window. On an X11 session they work everywhere.").color(WARN));
        } else {
            ui.label("Shortcuts work system-wide.");
        }
        ui.label(muted("Toggle: press to switch on, press again to switch off, or set a number of seconds for it to revert by itself (0 = stay). While held: the expression is active only as long as you hold the keys."));
    });

    card(ui, |ui| {
        card_title(ui, "Expressions");
        let list = st.current_character().all_expressions();
        egui::Grid::new("hk_expr").num_columns(3).spacing([14.0, 10.0]).show(ui, |ui| {
            for e in list {
                let action = Action::SetExpression(e.key());
                let label = st.current_character().label(&e);
                row(ui, st, &label, action, true);
                ui.end_row();
            }
        });
    });

    card(ui, |ui| {
        card_title(ui, "General");
        egui::Grid::new("hk_general").num_columns(4).spacing([14.0, 10.0]).show(ui, |ui| {
            for (label, action) in [
                ("Back to automatic", Action::Auto),
                ("Next character", Action::NextCharacter),
                ("Toggle microphone", Action::ToggleMic),
                ("Show/hide avatar window", Action::ToggleAvatar),
            ] {
                row(ui, st, label, action, false);
                ui.end_row();
            }
        });
    });
}

fn row(ui: &mut Ui, st: &mut AppState, label: &str, action: Action, with_hold: bool) {
    ui.label(label);
    let recording = st.recording.as_ref() == Some(&action);
    let current = st.binding_for(&action).map(|b| (b.shortcut.clone(), b.duration_secs));
    let text = if recording {
        "Press keys...  (Esc cancels)".to_owned()
    } else {
        current.as_ref().map_or("Not set".to_owned(), |(s, _)| s.to_string())
    };
    ui.horizontal(|ui| {
        if widgets::chip(ui, &text, recording).clicked() {
            st.recording = if recording { None } else { Some(action.clone()) };
        }
        if current.is_some() && ui.small_button("Clear").clicked() {
            st.clear_binding(&action);
        }
        if let Some(err) = st.hotkey_errors.get(&action) {
            ui.label(RichText::new("!").strong().color(WARN)).on_hover_text(err);
        }
    });
    if with_hold {
        if let Some((_, hold)) = current {
            let mode = st.binding_for(&action).map(|b| b.mode).unwrap_or_default();
            ui.horizontal(|ui| {
                if widgets::chip(ui, "Toggle", mode == HotkeyMode::Toggle).clicked() {
                    st.set_hotkey_mode(&action, HotkeyMode::Toggle);
                }
                if widgets::chip(ui, "While held", mode == HotkeyMode::Hold).clicked() {
                    st.set_hotkey_mode(&action, HotkeyMode::Hold);
                }
                if mode == HotkeyMode::Toggle {
                    let mut secs = hold.unwrap_or(0.0);
                    ui.label(muted("revert after"));
                    if ui.add(egui::DragValue::new(&mut secs).range(0.0..=600.0).speed(0.1).suffix(" s")).changed() {
                        st.set_hold_secs(&action, secs);
                    }
                }
            });
        } else {
            ui.label("");
        }
    }
}

/// While recording, take the next key press as the new shortcut.
fn capture_recording(ui: &mut Ui, st: &mut AppState) {
    let Some(action) = st.recording.clone() else { return };
    let pressed = ui.input(|i| {
        i.events.iter().find_map(|e| match e {
            Event::Key { key, physical_key, pressed: true, repeat: false, modifiers, .. } => {
                Some((physical_key.unwrap_or(*key).name().to_owned(), *modifiers))
            }
            _ => None,
        })
    });
    let Some((key, m)) = pressed else { return };
    if key == "Escape" {
        st.recording = None;
        return;
    }
    // Pressing a modifier on its own just means "keep waiting for the real key".
    let lower = key.to_ascii_lowercase();
    if ["ctrl", "control", "shift", "alt", "option", "meta", "super", "command", "cmd", "win"].iter().any(|m| lower.contains(m)) {
        return;
    }
    match Shortcut::new(m.ctrl, m.shift, m.alt, &key).and_then(|sc| st.set_binding(action, sc)) {
        Ok(()) => st.recording = None,
        Err(msg) => {
            st.recording = None;
            st.notify(NoticeLevel::Error, msg);
        }
    }
}
