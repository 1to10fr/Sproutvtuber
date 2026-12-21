//! CPAL microphone capture.
//!
//! The data callback only measures the buffer and does a non-blocking
//! `try_send`; it never allocates, locks or touches the UI.

use std::str::FromStr;

use anyhow::{Context, Result, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, DeviceId, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use crossbeam_channel::Sender;

use super::AudioEvent;
use super::detector::calculate_rms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputDeviceInfo {
    /// Stable id string that can be saved in settings.
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

/// List every input device the default audio host can see.
pub fn list_input_devices() -> Result<Vec<InputDeviceInfo>> {
    let host = cpal::default_host();
    let default_id = host
        .default_input_device()
        .and_then(|d| d.id().ok())
        .map(|id| id.to_string());

    let mut out = Vec::new();
    for device in host.input_devices().context("couldn't list audio input devices")? {
        let Ok(id) = device.id() else { continue };
        let id = id.to_string();
        let name = device
            .description()
            .map(|d| d.name().to_string())
            .unwrap_or_else(|_| id.clone());
        let is_default = default_id.as_deref() == Some(id.as_str());
        out.push(InputDeviceInfo { id, name, is_default });
    }
    Ok(out)
}

/// A running capture stream. Dropping it stops the microphone.
pub struct AudioCapture {
    _stream: Stream,
    pub device_name: String,
}

impl AudioCapture {
    /// Start capturing from `device_id`, or the system default when `None`.
    pub fn start(device_id: Option<&str>, tx: Sender<AudioEvent>) -> Result<Self> {
        let host = cpal::default_host();
        let device = match device_id {
            Some(raw) => {
                let id = DeviceId::from_str(raw)
                    .map_err(|e| anyhow::anyhow!("saved microphone id is invalid: {e}"))?;
                host.device_by_id(&id)
                    .context("the selected microphone isn't available any more")?
            }
            None => host
                .default_input_device()
                .context("no microphone found. Plug one in and press Refresh")?,
        };
        let device_name = device
            .description()
            .map(|d| d.name().to_string())
            .unwrap_or_else(|_| "Unknown microphone".into());

        let supported = device.default_input_config().map_err(|e| anyhow::anyhow!(friendly_error(&e)))?;
        let format = supported.sample_format();
        let config = supported.config();
        tracing::info!(device = %device_name, ?format, rate = config.sample_rate, channels = config.channels, "starting capture");

        let stream = match format {
            SampleFormat::F32 => build::<f32>(&device, &config, tx)?,
            SampleFormat::F64 => build::<f64>(&device, &config, tx)?,
            SampleFormat::I16 => build::<i16>(&device, &config, tx)?,
            SampleFormat::I32 => build::<i32>(&device, &config, tx)?,
            SampleFormat::I8 => build::<i8>(&device, &config, tx)?,
            SampleFormat::U8 => build::<u8>(&device, &config, tx)?,
            SampleFormat::U16 => build::<u16>(&device, &config, tx)?,
            other => bail!("this microphone uses an unsupported sample format ({other:?})"),
        };
        stream.play().map_err(|e| anyhow::anyhow!(friendly_error(&e)))?;
        Ok(Self { _stream: stream, device_name })
    }
}

fn build<T>(device: &Device, config: &StreamConfig, tx: Sender<AudioEvent>) -> Result<Stream>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = f32::from(config.channels.max(1));
    let rate = config.sample_rate as f32;
    let err_tx = tx.clone();

    device
        .build_input_stream::<T, _, _>(
            config.clone(),
            move |data: &[T], _| {
                if data.is_empty() {
                    return;
                }
                let rms = calculate_rms(data);
                let seconds = data.len() as f32 / channels / rate;
                // Never block the audio thread: drop the reading if the UI is behind.
                let _ = tx.try_send(AudioEvent::Level { rms, seconds });
            },
            move |err| {
                let event = if is_fatal(err.kind()) { AudioEvent::Error(friendly_error(&err)) } else { AudioEvent::Glitch };
                let _ = err_tx.try_send(event);
            },
            None,
        )
        .map_err(|e| anyhow::anyhow!(friendly_error(&e)))
}

/// Only these mean the stream is really gone. Underruns and the like are not fatal.
pub fn is_fatal(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated | ErrorKind::HostUnavailable | ErrorKind::PermissionDenied
    )
}

/// Turn a CPAL error into something a streamer can act on.
pub fn friendly_error(err: &cpal::Error) -> String {
    match err.kind() {
        ErrorKind::PermissionDenied => "microphone access was denied. On Windows open Settings > Privacy & security > Microphone and allow desktop apps; on Linux check your sound server's permissions".into(),
        ErrorKind::DeviceNotAvailable => "the microphone was disconnected or isn't available".into(),
        ErrorKind::DeviceBusy => "the microphone is busy. Another app may be using it exclusively".into(),
        ErrorKind::HostUnavailable => "the audio system isn't running (on Linux: is PipeWire/PulseAudio/ALSA available?)".into(),
        ErrorKind::StreamInvalidated => "the audio stream was interrupted".into(),
        ErrorKind::UnsupportedConfig => "this microphone's audio format isn't supported".into(),
        _ => format!("audio error: {err}"),
    }
}
