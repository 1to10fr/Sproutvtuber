//! Assign keyboard shortcuts to expressions and actions.

use egui::{Event, RichText, Ui};

use super::theme::*;
use super::widgets;
use crate::input::{Action, Shortcut};
use crate::state::{AppState, NoticeLevel};

pub fn show(ui: &mut Ui, st: &mut AppState) {
    page_title(ui, "Hotkeys", "Press a shortcut to switch expressions, even while a game or OBS has focus.");
    capture_recording(ui, st);

    card(ui, |ui| {
        card_title(ui, "How it works");
        if let Some(e) = &st.hotkeys.init_error {
            ui.label(RichText::new(e).color(PEACH_DEEP));
        } else if cfg!(target_os = "linux") && std::env::var("XDG_SESSION_TYPE").is_ok_and(|v| v == "wayland") {
            ui.label(RichText::new("You're on Wayland, which doesn't let apps listen for keys globally. Shortcuts will work while SproutTuber is the active window. On an X11 session they work everywhere.").color(PEACH_DEEP));
        } else {
            ui.label("Shortcuts work system-wide.");
        }
        ui.label(muted("Pressing an expression's shortcut again goes back to automatic. \"Hold\" makes it return by itself after that many seconds (0 = stay until pressed again)."));
    });

    card(ui, |ui| {
        card_title(ui, "Expressions");
        let list = st.current_character().all_expressions();
        egui::Grid::new("hk_expr").num_columns(4).spacing([14.0, 10.0]).show(ui, |ui| {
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
            ] {
                row(ui, st, label, action, false);
                ui.end_row();
            }
        });
        ui.label(muted("Show/hide avatar arrives with the floating window in 0.3."));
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
            ui.label(RichText::new("!").strong().color(PEACH_DEEP)).on_hover_text(err);
        }
    });
    if with_hold {
        if let Some((_, hold)) = current {
            let mut secs = hold.unwrap_or(0.0);
            ui.horizontal(|ui| {
                ui.label(muted("Hold"));
                if ui.add(egui::DragValue::new(&mut secs).range(0.0..=600.0).speed(0.1).suffix(" s")).changed() {
                    st.set_hold_secs(&action, secs);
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
            Event::Key { key, pressed: true, repeat: false, modifiers, .. } => Some((key.name().to_owned(), *modifiers)),
            _ => None,
        })
    });
    let Some((key, m)) = pressed else { return };
    if key == "Escape" {
        st.recording = None;
        return;
    }
    if matches!(key.as_str(), "Ctrl" | "Shift" | "Alt") {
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
