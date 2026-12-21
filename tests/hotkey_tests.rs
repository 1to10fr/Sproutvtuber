use rustyvtuber::input::{Action, Binding, Shortcut, code_for, find_conflict};

fn binding(action: Action, sc: Shortcut) -> Binding {
    Binding { action, shortcut: sc, duration_secs: None, mode: Default::default() }
}

#[test]
fn plain_letters_are_rejected_but_function_keys_are_fine() {
    assert!(Shortcut::new(false, false, false, "A").is_err());
    assert!(Shortcut::new(true, false, false, "A").is_ok());
    assert!(Shortcut::new(false, false, false, "F5").is_ok());
    assert!(Shortcut::new(false, false, false, "Escape").is_err());
    assert!(Shortcut::new(true, false, false, "Semicolon").is_err());
}

#[test]
fn display_is_readable() {
    let sc = Shortcut::new(true, true, false, "F1").unwrap();
    assert_eq!(sc.to_string(), "Ctrl+Shift+F1");
}

#[test]
fn egui_key_names_map_to_key_codes() {
    for k in ["A", "Z", "0", "9", "F1", "F12", "ArrowUp", "Space", "PageDown"] {
        assert!(code_for(k).is_some(), "{k}");
    }
    assert!(code_for("Escape").is_none());
    assert!(code_for("a").is_none());
}

#[test]
fn conflicts_are_found_but_rebinding_the_same_action_is_not_one() {
    let f1 = Shortcut::new(false, false, false, "F1").unwrap();
    let f2 = Shortcut::new(false, false, false, "F2").unwrap();
    let list = vec![binding(Action::SetExpression("angry".into()), f1.clone())];
    assert!(find_conflict(&list, &Action::Auto, &f1).is_some());
    assert!(find_conflict(&list, &Action::Auto, &f2).is_none());
    assert!(find_conflict(&list, &Action::SetExpression("angry".into()), &f1).is_none());
}

#[test]
fn bindings_survive_json_and_duplicates_are_dropped_on_load() {
    let mut s = rustyvtuber::config::Settings::default();
    let f1 = Shortcut::new(false, false, false, "F1").unwrap();
    s.hotkeys = vec![binding(Action::Auto, f1.clone()), binding(Action::ToggleMic, f1)];
    let json = serde_json::to_string(&s).unwrap();
    let mut back: rustyvtuber::config::Settings = serde_json::from_str(&json).unwrap();
    back.validate();
    assert_eq!(back.hotkeys.len(), 1);
    assert_eq!(back.hotkeys[0].action, Action::Auto);
}
