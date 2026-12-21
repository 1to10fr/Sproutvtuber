use std::time::{Duration, Instant};

use rustyvtuber::avatar::expression::Expression;
use rustyvtuber::config::paths;
use rustyvtuber::state::{AppState, ImageState};

fn png(path: &std::path::Path, rgb: [u8; 3]) {
    image::RgbaImage::from_pixel(8, 8, image::Rgba([rgb[0], rgb[1], rgb[2], 255])).save(path).unwrap();
}

#[test]
fn idle_blink_image_actually_shows_up() {
    let home = std::env::temp_dir().join(format!("rv-blinkstate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe { std::env::set_var("RUSTYVTUBER_HOME", &home) };
    let mut st = AppState::new();
    let id = st.current_character().id.clone();
    for (key, rgb) in [("idle", [255, 0, 0]), ("idle_blink", [0, 0, 255])] {
        let src = home.join(format!("{key}-src.png"));
        png(&src, rgb);
        let rel = paths::copy_into_library(&st.app_dir, &id, key, &src).unwrap();
        st.current_character_mut().set_image(key, rel);
    }
    st.current_character_mut().blink.min_secs = 0.5;
    st.current_character_mut().blink.max_secs = 0.5;
    let ctx = egui::Context::default();
    let idle_id = match st.texture_for(&ctx, &Expression::Idle) {
        ImageState::Ready(t) => t.id(),
        _ => panic!("idle not ready"),
    };
    let start = Instant::now();
    let mut saw_blink = false;
    while start.elapsed() < Duration::from_secs(3) {
        st.tick(&ctx);
        if let ImageState::Ready(t) = &st.visual.image {
            if t.id() != idle_id {
                saw_blink = true;
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(saw_blink, "blink image never displayed");
}
