//! Anti-flicker logic: a voice gate with attack, release and hysteresis, and a
//! smoothed envelope for the on-screen meter.

/// Parameters for [`VoiceGate`]. All times are in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateConfig {
    /// Linear RMS level that must be exceeded to start talking.
    pub open_threshold: f32,
    /// Once talking, the level must fall below `open_threshold * close_ratio`
    /// to count as quiet. A ratio below 1.0 is the hysteresis.
    pub close_ratio: f32,
    /// How long the level must stay loud before we switch to Talking.
    pub attack: f32,
    /// How long the level must stay quiet before we go back to Idle.
    pub release: f32,
}

impl Default for GateConfig {
    fn default() -> Self {
        Self { open_threshold: 0.01, close_ratio: 0.85, attack: 0.04, release: 0.25 }
    }
}

/// Decides "talking or not" from a stream of RMS readings.
#[derive(Debug, Default)]
pub struct VoiceGate {
    config: GateConfig,
    talking: bool,
    loud_for: f32,
    quiet_for: f32,
}

impl VoiceGate {
    pub fn new(config: GateConfig) -> Self {
        Self { config, ..Self::default() }
    }

    pub fn set_config(&mut self, config: GateConfig) {
        self.config = config;
    }

    pub fn is_talking(&self) -> bool {
        self.talking
    }

    pub fn reset(&mut self) {
        self.talking = false;
        self.loud_for = 0.0;
        self.quiet_for = 0.0;
    }

    /// Feed one reading that lasted `dt` seconds. Returns the new state.
    pub fn update(&mut self, rms: f32, dt: f32) -> bool {
        let c = self.config;
        if self.talking {
            if rms < c.open_threshold * c.close_ratio {
                self.quiet_for += dt;
                if self.quiet_for >= c.release {
                    self.talking = false;
                    self.quiet_for = 0.0;
                    self.loud_for = 0.0;
                }
            } else {
                self.quiet_for = 0.0;
            }
        } else if rms > c.open_threshold {
            self.loud_for += dt;
            if self.loud_for >= c.attack {
                self.talking = true;
                self.loud_for = 0.0;
                self.quiet_for = 0.0;
            }
        } else {
            self.loud_for = 0.0;
        }
        self.talking
    }
}

/// Fast-attack, slow-release follower used for the visual meter.
#[derive(Debug, Default)]
pub struct Envelope {
    value: f32,
}

impl Envelope {
    const ATTACK: f32 = 0.03;
    const RELEASE: f32 = 0.20;

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn reset(&mut self) {
        self.value = 0.0;
    }

    pub fn update(&mut self, input: f32, dt: f32) -> f32 {
        let tau = if input > self.value { Self::ATTACK } else { Self::RELEASE };
        let k = 1.0 - (-dt / tau).exp();
        self.value += (input - self.value) * k;
        self.value
    }
}
