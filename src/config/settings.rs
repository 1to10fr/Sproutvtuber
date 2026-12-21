//! Versioned JSON settings with graceful recovery.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::avatar::character::Character;
use crate::input::Binding;

pub const SETTINGS_VERSION: u32 = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSettings {
    /// Saved microphone id; `None` means the system default.
    pub device_id: Option<String>,
    /// Talking threshold in dBFS.
    pub threshold_db: f32,
    pub attack_ms: u32,
    pub release_ms: u32,
    pub capture_on_launch: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self { device_id: None, threshold_db: -40.0, attack_ms: 40, release_ms: 250, capture_on_launch: true }
    }
}

/// Which graphics backend draws the app. Changing it needs a restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RendererChoice {
    /// wgpu with an opaque main window. The safest choice.
    #[default]
    Wgpu,
    /// wgpu with a transparent-capable window; may make the floating avatar window see-through.
    WgpuTransparent,
    /// OpenGL. Makes the avatar window transparent on many PCs, but some graphics drivers draw the main window wrongly.
    Glow,
}

impl RendererChoice {
    pub const ALL: [RendererChoice; 3] = [RendererChoice::Wgpu, RendererChoice::WgpuTransparent, RendererChoice::Glow];

    pub fn label(self) -> &'static str {
        match self {
            RendererChoice::Wgpu => "Standard",
            RendererChoice::WgpuTransparent => "Transparent avatar (wgpu)",
            RendererChoice::Glow => "OpenGL",
        }
    }

    /// Value accepted by `--renderer` and `RUSTYVTUBER_RENDERER`.
    pub fn arg(self) -> &'static str {
        match self {
            RendererChoice::Wgpu => "wgpu",
            RendererChoice::WgpuTransparent => "wgpu-transparent",
            RendererChoice::Glow => "glow",
        }
    }

    pub fn from_arg(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "wgpu" | "standard" => Some(Self::Wgpu),
            "wgpu-transparent" | "transparent" => Some(Self::WgpuTransparent),
            "glow" | "opengl" | "gl" => Some(Self::Glow),
            _ => None,
        }
    }
}

/// Fill drawn behind the avatar in the floating window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AvatarBackground {
    #[default]
    Transparent,
    Black,
    /// The colour picked in `custom_color`.
    Custom,
    /// Solid colours for OBS Chroma Key when transparent capture doesn't work.
    Green,
    Magenta,
    Blue,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AvatarWindowSettings {
    pub open: bool,
    pub borderless: bool,
    pub always_on_top: bool,
    pub click_through: bool,
    pub background: AvatarBackground,
    pub custom_color: [u8; 3],
    pub size: [f32; 2],
    /// Last known top-left of the window; `None` lets the OS choose.
    pub position: Option<[f32; 2]>,
}

impl Default for AvatarWindowSettings {
    fn default() -> Self {
        Self {
            open: false,
            borderless: true,
            always_on_top: false,
            click_through: false,
            background: AvatarBackground::Transparent,
            custom_color: [0, 177, 64],
            size: [420.0, 520.0],
            position: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    /// Cross-fade between expression images; 0 switches instantly.
    pub transition_ms: u32,
    /// Interface zoom factor.
    pub ui_scale: f32,
    /// Redraw cap while animating or listening. Lower is lighter on slow PCs.
    pub max_fps: u32,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self { transition_ms: 120, ui_scale: 1.0, max_fps: 30 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub version: u32,
    pub audio: AudioSettings,
    pub characters: Vec<Character>,
    pub current_character: String,
    pub hotkeys: Vec<Binding>,
    pub avatar_window: AvatarWindowSettings,
    pub appearance: AppearanceSettings,
    pub renderer: RendererChoice,
}

impl Default for Settings {
    fn default() -> Self {
        let first = Character::default();
        Self {
            version: SETTINGS_VERSION,
            audio: AudioSettings::default(),
            current_character: first.id.clone(),
            characters: vec![first],
            hotkeys: Vec::new(),
            avatar_window: AvatarWindowSettings::default(),
            appearance: AppearanceSettings::default(),
            renderer: RendererChoice::default(),
        }
    }
}

pub struct LoadOutcome {
    pub settings: Settings,
    /// Something the user should be told about (e.g. a corrupt file was set aside).
    pub warning: Option<String>,
}

impl Settings {
    /// Fix up anything out of range or inconsistent after loading.
    pub fn validate(&mut self) {
        // v5: quicker end-of-speech default. Only touch values still at the old default.
        if self.version < 5 && self.audio.release_ms == 350 {
            self.audio.release_ms = 250;
        }
        self.version = SETTINGS_VERSION;
        self.audio.threshold_db = self.audio.threshold_db.clamp(-60.0, -5.0);
        self.audio.attack_ms = self.audio.attack_ms.min(500);
        self.audio.release_ms = self.audio.release_ms.clamp(50, 3000);
        // One binding per action and per shortcut; keep the first of any duplicates.
        let mut seen_actions = std::collections::HashSet::new();
        let mut seen_shortcuts = std::collections::HashSet::new();
        self.hotkeys.retain(|b| {
            crate::input::code_for(&b.shortcut.key).is_some()
                && seen_actions.insert(b.action.clone())
                && seen_shortcuts.insert(b.shortcut.clone())
        });
        for b in &mut self.hotkeys {
            b.duration_secs = b.duration_secs.filter(|d| *d > 0.0).map(|d| d.min(600.0));
        }
        self.appearance.transition_ms = self.appearance.transition_ms.min(1000);
        self.appearance.max_fps = self.appearance.max_fps.clamp(10, 120);
        self.appearance.ui_scale =
            if self.appearance.ui_scale.is_finite() { self.appearance.ui_scale.clamp(0.8, 1.6) } else { 1.0 };
        let w = &mut self.avatar_window;
        w.size = w.size.map(|v| if v.is_finite() { v.clamp(120.0, 4000.0) } else { 400.0 });
        if w.position.is_some_and(|p| p.iter().any(|v| !v.is_finite() || v.abs() > 30000.0)) {
            w.position = None;
        }
        if self.characters.is_empty() {
            self.characters.push(Character::default());
        }
        if !self.characters.iter().any(|c| c.id == self.current_character) {
            self.current_character = self.characters[0].id.clone();
        }
    }

    /// Copy a character (images are shared, never duplicated or moved). Returns the new id.
    pub fn duplicate_character(&mut self, id: &str) -> Option<String> {
        let idx = self.characters.iter().position(|c| c.id == id)?;
        let mut copy = self.characters[idx].clone();
        copy.id = crate::avatar::character::new_id();
        copy.name = format!("{} copy", copy.name);
        let new_id = copy.id.clone();
        self.characters.insert(idx + 1, copy);
        Some(new_id)
    }

    /// Move a character earlier (`-1`) or later (`1`) in the list.
    pub fn move_character(&mut self, id: &str, delta: i32) {
        let Some(i) = self.characters.iter().position(|c| c.id == id) else { return };
        let j = i as i32 + delta;
        if (0..self.characters.len() as i32).contains(&j) {
            self.characters.swap(i, j as usize);
        }
    }

    pub fn load_from(path: &Path) -> LoadOutcome {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return LoadOutcome { settings: Settings::default(), warning: None };
            }
            Err(e) => {
                return LoadOutcome {
                    settings: Settings::default(),
                    warning: Some(format!("Couldn't read your settings ({e}). Starting fresh.")),
                };
            }
        };
        match serde_json::from_str::<Settings>(&text) {
            Ok(mut settings) => {
                if settings.version > SETTINGS_VERSION {
                    tracing::warn!(found = settings.version, "settings written by a newer Rustyvtuber");
                }
                settings.validate();
                LoadOutcome { settings, warning: None }
            }
            Err(e) => {
                // Keep the broken file so nothing is lost, then start from defaults.
                let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                let backup = path.with_extension(format!("json.corrupt-{stamp}"));
                let kept = std::fs::rename(path, &backup).is_ok();
                tracing::error!(error = %e, "settings file is corrupt");
                let note = if kept {
                    format!("Your settings file was damaged, so I started fresh. The old one was kept as {}.", backup.display())
                } else {
                    "Your settings file was damaged, so I started fresh.".to_owned()
                };
                LoadOutcome { settings: Settings::default(), warning: Some(note) }
            }
        }
    }

    /// Write atomically (temp file then rename) so a crash can't leave half a file.
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&tmp, json).with_context(|| format!("couldn't write {}", tmp.display()))?;
        std::fs::rename(&tmp, path).with_context(|| format!("couldn't replace {}", path.display()))?;
        Ok(())
    }
}
