//! Level maths: RMS, decibel conversion and the basic threshold test.

use cpal::FromSample;

/// Anything quieter than this is treated as silence on the meter.
pub const DB_FLOOR: f32 = -60.0;

/// Root-mean-square level of interleaved samples, normalised to 0..1.
///
/// Generic over the sample type so the audio callback can feed raw device
/// buffers without allocating a converted copy.
pub fn calculate_rms<T>(samples: &[T]) -> f32
where
    T: Copy,
    f32: FromSample<T>,
{
    if samples.is_empty() {
        return 0.0;
    }
    let energy: f32 = samples
        .iter()
        .map(|&s| {
            let v = f32::from_sample_(s);
            v * v
        })
        .sum();
    (energy / samples.len() as f32).sqrt()
}

/// Plain threshold test. Real detection uses `smoothing::VoiceGate`, which adds
/// attack/release timing and hysteresis on top of this.
pub fn is_talking(rms: f32, threshold: f32) -> bool {
    rms > threshold
}

/// Suggest a talking threshold from the loudest background noise measured:
/// comfortably above it, but never outside the slider range.
pub fn suggest_threshold_db(noise_rms: f32) -> f32 {
    (linear_to_db(noise_rms) + 10.0).clamp(-60.0, -5.0)
}

pub fn linear_to_db(linear: f32) -> f32 {
    if linear <= 1e-6 {
        DB_FLOOR
    } else {
        (20.0 * linear.log10()).max(DB_FLOOR)
    }
}

pub fn db_to_linear(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// Map a dB value to 0..1 for drawing a meter.
pub fn db_to_meter(db: f32) -> f32 {
    ((db - DB_FLOOR) / -DB_FLOOR).clamp(0.0, 1.0)
}
