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


/// Automatic blinking. Needs `idle_blink` / `talking_blink` images to do anything.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Blink {
    pub enabled: bool,
    pub min_secs: f32,
    pub max_secs: f32,
    pub duration_ms: u32,
}

impl Default for Blink {
    fn default() -> Self {
        Self { enabled: true, min_secs: 2.5, max_secs: 6.0, duration_ms: 130 }
    }
}

impl Blink {
    pub fn clamped(&self) -> Blink {
        let min = self.min_secs.clamp(0.5, 20.0);
        Blink {
            enabled: self.enabled,
            min_secs: min,
            max_secs: self.max_secs.clamp(min, 30.0),
            duration_ms: self.duration_ms.clamp(40, 600),
        }
    }
}

/// Decides when a blink is in progress. Pure: time is passed in, in seconds.
#[derive(Debug)]
pub struct Blinker {
    rng: u64,
    next_at: Option<f64>,
}

impl Blinker {
    pub fn new(seed: u64) -> Self {
        Self { rng: seed | 1, next_at: None }
    }

    fn rand01(&mut self) -> f64 {
        // xorshift64
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    fn schedule(&mut self, now: f64, cfg: &Blink) {
        let gap = f64::from(cfg.min_secs) + self.rand01() * f64::from(cfg.max_secs - cfg.min_secs);
        self.next_at = Some(now + gap);
    }

    /// True while the eyes should be shut.
    pub fn update(&mut self, now: f64, cfg: &Blink) -> bool {
        let cfg = cfg.clamped();
        if !cfg.enabled {
            self.next_at = None;
            return false;
        }
        let Some(at) = self.next_at else {
            self.schedule(now, &cfg);
            return false;
        };
        let end = at + f64::from(cfg.duration_ms) / 1000.0;
        if now < at {
            false
        } else if now < end {
            true
        } else {
            self.schedule(now, &cfg);
            false
        }
    }

    /// Seconds until the state next changes (for scheduling a repaint).
    pub fn next_change(&self, now: f64, cfg: &Blink) -> Option<f64> {
        let at = self.next_at?;
        let end = at + f64::from(cfg.clamped().duration_ms) / 1000.0;
        Some(if now < at { at - now } else { (end - now).max(0.0) })
    }
}

#[cfg(test)]
mod blink_tests {
    use super::*;

    #[test]
    fn blinks_within_bounds_and_for_the_set_duration() {
        let cfg = Blink { enabled: true, min_secs: 2.0, max_secs: 4.0, duration_ms: 100 };
        let mut b = Blinker::new(42);
        let mut t = 0.0;
        let (mut blink_start, mut starts) = (None, Vec::new());
        let mut last = false;
        while t < 60.0 {
            let now = b.update(t, &cfg);
            if now && !last {
                blink_start = Some(t);
                starts.push(t);
            }
            if !now && last {
                let d = t - blink_start.unwrap();
                assert!((0.09..0.13).contains(&d), "blink lasted {d}");
            }
            last = now;
            t += 0.01;
        }
        assert!(starts.len() >= 12, "too few blinks: {}", starts.len());
        for w in starts.windows(2) {
            assert!(w[1] - w[0] >= 1.95 && w[1] - w[0] <= 4.3, "gap {}", w[1] - w[0]);
        }
    }

    #[test]
    fn disabled_never_blinks() {
        let cfg = Blink { enabled: false, ..Blink::default() };
        let mut b = Blinker::new(1);
        for i in 0..2000 {
            assert!(!b.update(f64::from(i) * 0.01, &cfg));
        }
        assert!(b.next_change(0.0, &cfg).is_none());
    }
}
