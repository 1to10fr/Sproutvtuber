use sprouttuber::avatar::character::Character;
use sprouttuber::avatar::expression::{ControlMode, Expression};
use sprouttuber::config::Settings;

#[test]
fn auto_follows_voice() {
    assert_eq!(ControlMode::Auto.resolve(false), Expression::Idle);
    assert_eq!(ControlMode::Auto.resolve(true), Expression::Talking);
}

#[test]
fn manual_lock_beats_voice() {
    assert_eq!(ControlMode::Locked(Expression::Idle).resolve(true), Expression::Idle);
    assert_eq!(ControlMode::Locked(Expression::Talking).resolve(false), Expression::Talking);
}

#[test]
fn clearing_an_image_only_unassigns_it() {
    let mut c = Character::new("Test");
    c.set_image("talking", "characters/x/talking.png".into());
    assert!(c.image_path("talking").is_some());
    c.clear_image("talking");
    assert!(c.image_path("talking").is_none());
}

fn temp_file(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("sprouttuber-test-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("settings.json")
}

#[test]
fn settings_roundtrip() {
    let path = temp_file("roundtrip");
    let mut s = Settings::default();
    s.audio.threshold_db = -33.0;
    s.save_to(&path).unwrap();
    let loaded = Settings::load_from(&path);
    assert!(loaded.warning.is_none());
    assert_eq!(loaded.settings, s);
}

#[test]
fn corrupt_settings_recover_and_are_kept() {
    let path = temp_file("corrupt");
    std::fs::write(&path, "{ not json").unwrap();
    let loaded = Settings::load_from(&path);
    assert!(loaded.warning.is_some());
    assert_eq!(loaded.settings.characters.len(), 1);
    assert!(!path.exists(), "broken file should be moved aside, not deleted");
}

#[test]
fn missing_fields_and_bad_values_are_repaired() {
    let path = temp_file("partial");
    std::fs::write(&path, r#"{"audio":{"threshold_db":999.0},"current_character":"gone"}"#).unwrap();
    let s = Settings::load_from(&path).settings;
    assert_eq!(s.audio.threshold_db, -5.0);
    assert_eq!(s.audio.release_ms, 350);
    assert_eq!(s.current_character, s.characters[0].id);
}
