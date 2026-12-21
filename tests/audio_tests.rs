use rustyvtuber::audio::detector::{calculate_rms, db_to_linear, is_talking, linear_to_db};
use rustyvtuber::audio::smoothing::{GateConfig, VoiceGate};

fn gate() -> VoiceGate {
    VoiceGate::new(GateConfig { open_threshold: 0.1, close_ratio: 0.7, attack: 0.04, release: 0.3 })
}

#[test]
fn rms_of_silence_and_square_wave() {
    assert_eq!(calculate_rms::<f32>(&[]), 0.0);
    assert_eq!(calculate_rms(&[0.0f32; 64]), 0.0);
    assert!((calculate_rms(&[0.5f32, -0.5, 0.5, -0.5]) - 0.5).abs() < 1e-6);
    // Integer samples are normalised too.
    assert!((calculate_rms(&[i16::MAX, i16::MIN + 1]) - 1.0).abs() < 1e-3);
}

#[test]
fn threshold_and_db_roundtrip() {
    assert!(is_talking(0.2, 0.1));
    assert!(!is_talking(0.05, 0.1));
    assert!((db_to_linear(linear_to_db(0.1)) - 0.1).abs() < 1e-4);
}

#[test]
fn short_blip_does_not_trigger_talking() {
    let mut g = gate();
    assert!(!g.update(0.5, 0.01)); // shorter than attack
    assert!(!g.update(0.0, 0.01));
    assert!(!g.is_talking());
}

#[test]
fn sustained_sound_triggers_and_release_holds_through_gaps() {
    let mut g = gate();
    for _ in 0..5 {
        g.update(0.5, 0.01);
    }
    assert!(g.is_talking());
    // A 100 ms pause is shorter than the 300 ms release: still talking.
    for _ in 0..10 {
        assert!(g.update(0.0, 0.01));
    }
    // Sound resumes and resets the release timer.
    g.update(0.5, 0.01);
    for _ in 0..20 {
        g.update(0.0, 0.01);
    }
    assert!(g.is_talking());
    for _ in 0..20 {
        g.update(0.0, 0.01);
    }
    assert!(!g.is_talking());
}

#[test]
fn hysteresis_keeps_talking_between_close_and_open_levels() {
    let mut g = gate();
    for _ in 0..5 {
        g.update(0.5, 0.01);
    }
    // 0.08 is below the open threshold (0.1) but above the close level (0.07).
    for _ in 0..200 {
        assert!(g.update(0.08, 0.01));
    }
}

#[test]
fn suggested_threshold_sits_above_noise_and_stays_in_range() {
    use rustyvtuber::audio::detector::suggest_threshold_db;
    let quiet = suggest_threshold_db(db_to_linear(-55.0));
    assert!((quiet - -45.0).abs() < 0.1);
    assert_eq!(suggest_threshold_db(0.0), -50.0);
    assert_eq!(suggest_threshold_db(1.0), -5.0);
}
