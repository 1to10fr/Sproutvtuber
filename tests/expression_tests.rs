use std::time::{Duration, Instant};

use rustyvtuber::avatar::character::Character;
use rustyvtuber::avatar::expression::{ControlMode, Expression};
use rustyvtuber::config::Settings;

#[test]
fn auto_follows_voice() {
    let now = Instant::now();
    assert_eq!(ControlMode::Auto.resolve(false, now), Expression::Idle);
    assert_eq!(ControlMode::Auto.resolve(true, now), Expression::Talking);
}

#[test]
fn manual_lock_beats_voice() {
    let now = Instant::now();
    assert_eq!(ControlMode::Locked(Expression::Angry).resolve(true, now), Expression::Angry);
    assert_eq!(ControlMode::Locked(Expression::Idle).resolve(true, now), Expression::Idle);
}

#[test]
fn temporary_expression_beats_voice_then_expires_to_auto() {
    let now = Instant::now();
    let mut mode = ControlMode::temporary(Expression::Shocked, now, Duration::from_secs(3));
    assert_eq!(mode.resolve(true, now + Duration::from_secs(1)), Expression::Shocked);
    assert!(mode.remaining(now + Duration::from_secs(1)).is_some());
    // Even before expire() runs, a lapsed temporary never overrides the mic.
    assert_eq!(mode.resolve(true, now + Duration::from_secs(4)), Expression::Talking);
    assert!(!mode.expire(now + Duration::from_secs(1)));
    assert!(mode.expire(now + Duration::from_secs(4)));
    assert_eq!(mode, ControlMode::Auto);
}

#[test]
fn expression_keys_roundtrip_and_stay_compatible() {
    for e in Expression::built_in() {
        assert_eq!(Expression::from_key(&e.key()), Some(e));
    }
    assert_eq!(Expression::Idle.key(), "idle");
    assert_eq!(Expression::from_key("custom-abc"), Some(Expression::Custom("abc".into())));
    assert_eq!(Expression::from_key("nonsense"), None);
}

#[test]
fn custom_expressions_can_be_added_renamed_and_removed() {
    let mut c = Character::new("T");
    let e = c.add_custom("Smug");
    let Expression::Custom(id) = e.clone() else { panic!() };
    assert_eq!(c.label(&e), "Smug");
    assert_eq!(c.all_expressions().len(), 10);
    c.set_image(&e.key(), "x.png".into());
    c.remove_custom(&id);
    assert_eq!(c.all_expressions().len(), 9);
    assert!(c.image_path(&e.key()).is_none());
    assert!(!c.has_expression(&e));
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
    let dir = std::env::temp_dir().join(format!("rustyvtuber-test-{}-{name}", std::process::id()));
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
    assert_eq!(s.audio.release_ms, 250);
    assert_eq!(s.current_character, s.characters[0].id);
}

#[test]
fn avatar_window_defaults_survive_old_files_and_bad_values_are_fixed() {
    use rustyvtuber::config::AvatarBackground;
    let path = temp_file("window");
    // A 0.2-era file with no avatar_window section.
    std::fs::write(&path, r#"{"version":2}"#).unwrap();
    let s = Settings::load_from(&path).settings;
    assert!(!s.avatar_window.open);
    assert!(s.avatar_window.borderless);
    assert_eq!(s.avatar_window.background, AvatarBackground::Transparent);

    std::fs::write(&path, r#"{"avatar_window":{"size":[5.0,999999.0],"position":[1e9,0.0],"background":"Green"}}"#).unwrap();
    let w = Settings::load_from(&path).settings.avatar_window;
    assert_eq!(w.size, [120.0, 4000.0]);
    assert_eq!(w.position, None);
    assert_eq!(w.background, AvatarBackground::Green);
}

#[test]
fn fade_progress_and_easing() {
    use rustyvtuber::avatar::animation::{ease, fade_progress};
    assert_eq!(fade_progress(Duration::from_millis(50), Duration::ZERO), 1.0);
    assert_eq!(fade_progress(Duration::from_millis(50), Duration::from_millis(100)), 0.5);
    assert_eq!(fade_progress(Duration::from_millis(500), Duration::from_millis(100)), 1.0);
    assert_eq!((ease(0.0), ease(1.0), ease(0.5)), (0.0, 1.0, 0.5));
}

#[test]
fn characters_can_be_duplicated_and_reordered() {
    let mut s = Settings::default();
    let first = s.characters[0].id.clone();
    s.characters[0].set_image("idle", "characters/a/idle.png".into());
    let copy = s.duplicate_character(&first).unwrap();
    assert_eq!(s.characters.len(), 2);
    assert_ne!(copy, first);
    assert_eq!(s.characters[1].id, copy);
    assert!(s.characters[1].name.ends_with("copy"));
    assert_eq!(s.characters[1].image_path("idle"), Some("characters/a/idle.png"));
    s.move_character(&copy, -1);
    assert_eq!(s.characters[0].id, copy);
    s.move_character(&copy, -1); // already first: no change
    assert_eq!(s.characters[0].id, copy);
}

#[test]
fn appearance_values_are_clamped() {
    let path = temp_file("appearance");
    std::fs::write(&path, r#"{"appearance":{"transition_ms":99999,"ui_scale":50.0}}"#).unwrap();
    let a = Settings::load_from(&path).settings.appearance;
    assert_eq!((a.transition_ms, a.ui_scale), (1000, 1.6));
}

#[test]
fn motion_is_off_by_default_and_hops_with_the_voice() {
    use rustyvtuber::avatar::animation::{Motion, MotionRunner};
    let mut r = MotionRunner::default();
    let off = Motion::default();
    let p = r.update(0.016, 1.0, 0.0, &off);
    assert_eq!((p.dy, p.headroom), (0.0, 0.0));

    let on = Motion { bounce: 1.0, breathing: 0.0, mirror: false };
    let mut r = MotionRunner::default();
    let mut last = 0.0;
    for _ in 0..30 {
        last = r.update(0.016, 1.0, 0.0, &on).dy;
    }
    assert!(last < -0.05 && last >= -0.10, "hops up, bounded: {last}");
    // Falls back down when the voice stops.
    for _ in 0..120 {
        last = r.update(0.016, 0.0, 0.0, &on).dy;
    }
    assert!(last > -0.001);
    assert!(r.is_settled());
}

#[test]
fn breathing_scale_stays_in_a_small_range() {
    use rustyvtuber::avatar::animation::{Motion, MotionRunner};
    let m = Motion { bounce: 0.0, breathing: 1.0, mirror: false };
    let mut r = MotionRunner::default();
    for i in 0..200 {
        let s = r.update(0.016, 0.0, i as f32 * 0.05, &m).scale;
        assert!((1.0..=1.03).contains(&s), "{s}");
    }
}

#[test]
fn old_bindings_without_a_mode_default_to_toggle() {
    use rustyvtuber::input::{Binding, HotkeyMode};
    let b: Binding = serde_json::from_str(r#"{"action":"Auto","shortcut":{"ctrl":false,"shift":false,"alt":false,"key":"F1"}}"#).unwrap();
    assert_eq!(b.mode, HotkeyMode::Toggle);
}
