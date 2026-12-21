//! Pure maths for expression transitions.

use std::time::Duration;

use serde::{Deserialize, Serialize};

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

/// Per-character motion settings. Everything defaults to off.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Motion {
    /// 0..=1: how far the avatar hops up while you speak (louder = higher).
    pub bounce: f32,
    /// 0..=1: gentle idle "breathing" scale pulse.
    pub breathing: f32,
    /// Flip the image left/right.
    pub mirror: bool,
}

impl Default for Motion {
    fn default() -> Self {
        Self { bounce: 0.0, breathing: 0.0, mirror: false }
    }
}

/// Where to draw the avatar this frame, relative to its resting position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// Vertical shift as a fraction of the drawing area's height (negative = up).
    pub dy: f32,
    /// Scale around the bottom-centre of the image.
    pub scale: f32,
    /// Fraction of the area's height reserved at the top so a bounce never leaves the window.
    pub headroom: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self { dy: 0.0, scale: 1.0, headroom: 0.0 }
    }
}

const MAX_HOP: f32 = 0.10;
const BREATH_HZ: f32 = 0.3;
const BREATH_DEPTH: f32 = 0.025;

/// Smooths the voice level so the avatar hops instead of jittering.
#[derive(Debug, Default)]
pub struct MotionRunner {
    level: f32,
}

impl MotionRunner {
    pub fn is_settled(&self) -> bool {
        self.level < 0.001
    }

    /// `voice_level` is 0..=1 (0 when silent). `time` is seconds since start.
    pub fn update(&mut self, dt: f32, voice_level: f32, time: f32, m: &Motion) -> Pose {
        let tau = if voice_level > self.level { 0.03 } else { 0.14 };
        self.level += (voice_level - self.level) * (1.0 - (-dt / tau).exp());
        let bounce = m.bounce.clamp(0.0, 1.0);
        let breathing = m.breathing.clamp(0.0, 1.0);
        Pose {
            dy: -bounce * MAX_HOP * self.level,
            scale: 1.0 + breathing * BREATH_DEPTH * (0.5 + 0.5 * (std::f32::consts::TAU * BREATH_HZ * time).sin()),
            headroom: bounce * MAX_HOP,
        }
    }
}
