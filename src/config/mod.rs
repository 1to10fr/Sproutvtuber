//! Settings, persistence and the on-disk image library. Independent of the GUI.

pub mod paths;
pub mod settings;

pub use settings::{RendererChoice, AppearanceSettings, AudioSettings, AvatarBackground, AvatarWindowSettings, Settings};
