//! Microphone capture and voice detection. Nothing in here knows about the GUI.

pub mod capture;
pub mod detector;
pub mod engine;
pub mod smoothing;

/// Messages sent from the real-time audio callback to the application.
#[derive(Debug, Clone)]
pub enum AudioEvent {
    /// RMS level (linear, 0..1) of one callback buffer and how long it lasted.
    Level { rms: f32, seconds: f32 },
    /// The stream reported an error (for example the device was unplugged).
    Error(String),
    /// A harmless hiccup (for example a buffer underrun on a busy PC). Never stops capture.
    Glitch,
}
