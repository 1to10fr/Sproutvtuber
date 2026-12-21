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


/// Extra touches: a pop when you start talking, a sleeping image, and a two-frame talking flap.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Flair {
    /// 0..=1: how big the little "pop" is when you start speaking. 0 = off.
    pub pop: f32,
    /// Show the `sleeping` image after this long with no talking and nothing else going on.
    pub sleep_enabled: bool,
    pub sleep_after_secs: u32,
    /// Alternate between `talking` and `talking_alt` while you speak.
    pub flap_enabled: bool,
    pub flap_ms: u32,
}

impl Default for Flair {
    fn default() -> Self {
        Self { pop: 0.5, sleep_enabled: true, sleep_after_secs: 120, flap_enabled: true, flap_ms: 150 }
    }
}

impl Flair {
    pub fn clamped(&self) -> Flair {
        Flair {
            pop: self.pop.clamp(0.0, 1.0),
            sleep_after_secs: self.sleep_after_secs.clamp(5, 3600),
            flap_ms: self.flap_ms.clamp(60, 600),
            ..self.clone()
        }
    }
}

/// True when the flap should show its alternate frame at `now` (seconds).
pub fn flap_phase(now: f64, flap_ms: u32) -> bool {
    let step = f64::from(flap_ms.clamp(60, 600)) / 1000.0;
    ((now / step) as u64) % 2 == 1
}

/// Short scale bump, started when talking begins.
#[derive(Debug, Default)]
pub struct Pop {
    age: Option<f32>,
}

impl Pop {
    pub const SECS: f32 = 0.22;
    const MAX_GROW: f32 = 0.10;

    pub fn trigger(&mut self) {
        self.age = Some(0.0);
    }

    pub fn active(&self) -> bool {
        self.age.is_some()
    }

    /// Advance and return the scale multiplier (1.0 when idle).
    pub fn factor(&mut self, dt: f32, strength: f32) -> f32 {
        let Some(age) = self.age else { return 1.0 };
        let age = age + dt;
        if age >= Self::SECS {
            self.age = None;
            return 1.0;
        }
        self.age = Some(age);
        1.0 + strength.clamp(0.0, 1.0) * Self::MAX_GROW * (std::f32::consts::PI * age / Self::SECS).sin()
    }
}

#[cfg(test)]
mod flair_tests {
    use super::*;

    #[test]
    fn pop_rises_and_settles() {
        let mut p = Pop::default();
        assert_eq!(p.factor(0.016, 1.0), 1.0);
        p.trigger();
        let mid = p.factor(Pop::SECS / 2.0, 1.0);
        assert!(mid > 1.08 && mid <= 1.1001, "{mid}");
        assert_eq!(p.factor(Pop::SECS, 1.0), 1.0);
        assert!(!p.active());
        p.trigger();
        assert_eq!(p.factor(0.05, 0.0), 1.0); // strength 0 = off
    }

    #[test]
    fn flap_alternates() {
        assert!(!flap_phase(0.0, 150));
        assert!(flap_phase(0.16, 150));
        assert!(!flap_phase(0.31, 150));
    }
}

/// Switch to a `talking_loud` image when you get much louder than your talking threshold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shout {
    pub enabled: bool,
    /// How many dB above the voice threshold counts as loud.
    pub extra_db: f32,
}

impl Default for Shout {
    fn default() -> Self {
        Self { enabled: true, extra_db: 15.0 }
    }
}

/// Keeps the loud state on briefly so the image doesn't flicker.
#[derive(Debug, Default)]
pub struct ShoutHold {
    until: Option<f64>,
}

impl ShoutHold {
    pub const HOLD_SECS: f64 = 0.25;

    pub fn update(&mut self, now: f64, level_db: f32, threshold_db: f32, cfg: &Shout, talking: bool) -> bool {
        if !cfg.enabled || !talking {
            self.until = None;
            return false;
        }
        if level_db >= threshold_db + cfg.extra_db.clamp(3.0, 40.0) {
            self.until = Some(now + Self::HOLD_SECS);
        }
        matches!(self.until, Some(u) if now < u)
    }

    pub fn remaining(&self, now: f64) -> Option<f64> {
        self.until.map(|u| u - now).filter(|r| *r > 0.0)
    }
}

#[cfg(test)]
mod shout_tests {
    use super::*;

    #[test]
    fn loud_holds_briefly_then_releases() {
        let cfg = Shout::default();
        let mut h = ShoutHold::default();
        assert!(!h.update(0.0, -30.0, -40.0, &cfg, true)); // only 10 dB over
        assert!(h.update(0.1, -20.0, -40.0, &cfg, true)); // 20 dB over
        assert!(h.update(0.25, -30.0, -40.0, &cfg, true)); // still held
        assert!(!h.update(0.5, -30.0, -40.0, &cfg, true)); // released
        assert!(!h.update(0.6, -10.0, -40.0, &cfg, false)); // not talking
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
    /// Whether the current blink has been reported at least once.
    shown: bool,
    /// Set when frames were so slow the blink window passed unseen; blink on the next frame instead.
    late_until: Option<f64>,
}

impl Blinker {
    pub fn new(seed: u64) -> Self {
        Self { rng: seed | 1, next_at: None, shown: false, late_until: None }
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
        self.shown = false;
        self.late_until = None;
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
        let dur = f64::from(cfg.duration_ms) / 1000.0;
        if let Some(until) = self.late_until {
            if now < until {
                return true;
            }
            self.schedule(now, &cfg);
            return false;
        }
        let end = at + dur;
        if now < at {
            false
        } else if now < end {
            self.shown = true;
            true
        } else if !self.shown {
            // A slow PC skipped the whole window: still show one blink, from this frame.
            self.shown = true;
            self.late_until = Some(now + dur);
            true
        } else {
            self.schedule(now, &cfg);
            false
        }
    }

    /// Start a blink right away (the "Test blink" button).
    pub fn blink_now(&mut self, now: f64) {
        self.next_at = Some(now);
        self.shown = false;
        self.late_until = None;
    }

    /// Seconds until the state next changes (for scheduling a repaint).
    pub fn next_change(&self, now: f64, cfg: &Blink) -> Option<f64> {
        if let Some(u) = self.late_until {
            return Some((u - now).max(0.0));
        }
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
    fn a_blink_is_never_skipped_by_slow_frames() {
        let cfg = Blink { enabled: true, min_secs: 1.0, max_secs: 1.0, duration_ms: 100 };
        let mut b = Blinker::new(9);
        let mut t = 0.0;
        let (mut blinks, mut last) = (0, false);
        while t < 20.0 {
            let now = b.update(t, &cfg);
            if now && !last {
                blinks += 1;
            }
            last = now;
            t += 0.5; // 2 fps: far slower than the blink itself
        }
        assert!(blinks >= 10, "only {blinks} blinks at 2 fps");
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
