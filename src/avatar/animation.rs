//! Pure maths for expression transitions.

use std::time::Duration;

/// 0..=1 progress of a fade. A zero duration means "instant".
pub fn fade_progress(elapsed: Duration, total: Duration) -> f32 {
    if total.is_zero() {
        1.0
    } else {
        (elapsed.as_secs_f32() / total.as_secs_f32()).clamp(0.0, 1.0)
    }
}

/// Smoothstep easing so fades start and end gently.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
