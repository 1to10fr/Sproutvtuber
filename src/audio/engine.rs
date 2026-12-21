//! `AudioRuntime` ties capture, the voice gate and the meter envelope together.
//! The UI polls it once per frame and reads plain fields; it has no GUI types.

use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, bounded};

use super::AudioEvent;
use super::capture::AudioCapture;
use super::detector::{linear_to_db, suggest_threshold_db};
use super::smoothing::{Envelope, GateConfig, VoiceGate};

pub struct AudioRuntime {
    capture: Option<AudioCapture>,
    rx: Receiver<AudioEvent>,
    gate: VoiceGate,
    meter: Envelope,
    last_poll: Instant,
    last_event: Instant,
    pending_error: Option<String>,
    /// (started, loudest rms heard) while measuring background noise.
    calibration: Option<(Instant, f32)>,
    calibration_result: Option<f32>,
    /// Smoothed input level in dBFS for the meter.
    pub level_db: f32,
    pub talking: bool,
    /// True once speech has been detected since capture started (for "test your mic").
    pub heard_voice: bool,
    /// True when capture is running but no audio buffers have arrived recently.
    pub stalled: bool,
}

impl AudioRuntime {
    pub fn new() -> Self {
        let (_tx, rx) = bounded(1);
        let now = Instant::now();
        Self {
            capture: None,
            rx,
            gate: VoiceGate::default(),
            meter: Envelope::default(),
            last_poll: now,
            last_event: now,
            pending_error: None,
            calibration: None,
            calibration_result: None,
            level_db: super::detector::DB_FLOOR,
            talking: false,
            heard_voice: false,
            stalled: false,
        }
    }

    pub fn is_running(&self) -> bool {
        self.capture.is_some()
    }

    pub fn device_name(&self) -> Option<&str> {
        self.capture.as_ref().map(|c| c.device_name.as_str())
    }

    /// Start capturing. Returns a user-facing message on failure.
    pub fn start(&mut self, device_id: Option<&str>) -> Result<(), String> {
        self.stop();
        let (tx, rx) = bounded(512);
        // Fresh channel so stale events from an old stream can't leak in.
        self.rx = rx;
        match AudioCapture::start(device_id, tx) {
            Ok(capture) => {
                self.capture = Some(capture);
                let now = Instant::now();
                self.last_poll = now;
                self.last_event = now;
                Ok(())
            }
            Err(e) => Err(format!("{e:#}")),
        }
    }

    pub fn stop(&mut self) {
        self.calibration = None;
        self.capture = None; // dropping the stream stops the microphone
        self.gate.reset();
        self.meter.reset();
        self.talking = false;
        self.heard_voice = false;
        self.stalled = false;
        self.level_db = super::detector::DB_FLOOR;
    }

    /// Measure background noise for a couple of seconds and suggest a threshold.
    pub fn begin_calibration(&mut self) {
        if self.is_running() {
            self.calibration = Some((Instant::now(), 0.0));
        }
    }

    /// 0..1 while calibrating.
    pub fn calibration_progress(&self) -> Option<f32> {
        self.calibration.map(|(t, _)| (t.elapsed().as_secs_f32() / Self::CALIBRATION_SECS).min(1.0))
    }

    /// The suggested threshold in dB once calibration has finished (returned once).
    pub fn take_calibration_result(&mut self) -> Option<f32> {
        self.calibration_result.take()
    }

    const CALIBRATION_SECS: f32 = 2.0;

    /// Take the latest stream error, if any (shown once to the user).
    pub fn take_error(&mut self) -> Option<String> {
        self.pending_error.take()
    }

    /// Drain pending audio events and advance the gate. Call once per frame.
    pub fn poll(&mut self, gate_config: GateConfig) {
        self.gate.set_config(gate_config);
        let now = Instant::now();
        let frame_dt = now.duration_since(self.last_poll).as_secs_f32().min(0.1);
        self.last_poll = now;

        let mut got_event = false;
        while let Ok(event) = self.rx.try_recv() {
            match event {
                AudioEvent::Level { rms, seconds } => {
                    got_event = true;
                    if let Some((_, loudest)) = &mut self.calibration {
                        *loudest = loudest.max(rms);
                    }
                    self.gate.update(rms, seconds);
                    self.meter.update(rms, seconds);
                }
                AudioEvent::Glitch => tracing::debug!("audio glitch ignored"),
                AudioEvent::Error(msg) => {
                    tracing::warn!(%msg, "audio stream error");
                    self.pending_error = Some(format!("Microphone stopped: {msg}."));
                    self.stop();
                    return;
                }
            }
        }

        if self.capture.is_some() {
            if got_event {
                self.last_event = now;
                self.stalled = false;
            } else if now.duration_since(self.last_event) > Duration::from_millis(500) {
                // No data: treat it as silence so we can't get stuck on Talking.
                self.stalled = true;
                self.gate.update(0.0, frame_dt);
                self.meter.update(0.0, frame_dt);
            }
        }

        if let Some((started, loudest)) = self.calibration {
            if started.elapsed().as_secs_f32() >= Self::CALIBRATION_SECS {
                self.calibration = None;
                self.calibration_result = Some(suggest_threshold_db(loudest));
            }
        }
        self.talking = self.gate.is_talking();
        self.heard_voice |= self.talking;
        self.level_db = linear_to_db(self.meter.value());
    }
}

impl Default for AudioRuntime {
    fn default() -> Self {
        Self::new()
    }
}
