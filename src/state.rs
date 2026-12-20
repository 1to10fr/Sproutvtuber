//! Application state shared by all pages. Holds no drawing code.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, TryRecvError, bounded};
use egui::{Context, TextureHandle};

use crate::audio::capture::{InputDeviceInfo, list_input_devices};
use crate::audio::detector::db_to_linear;
use crate::audio::engine::AudioRuntime;
use crate::audio::smoothing::GateConfig;
use crate::avatar::character::Character;
use crate::avatar::expression::{ControlMode, Expression};
use crate::config::{Settings, paths};
use crate::rendering::image_loader::{TextureCache, load_color_image};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Studio,
    Characters,
    Expressions,
    Audio,
    Hotkeys,
    Settings,
}

impl Page {
    pub const ALL: [Page; 6] =
        [Page::Studio, Page::Characters, Page::Expressions, Page::Audio, Page::Hotkeys, Page::Settings];

    pub fn label(self) -> &'static str {
        match self {
            Page::Studio => "Studio",
            Page::Characters => "Characters",
            Page::Expressions => "Expressions",
            Page::Audio => "Audio",
            Page::Hotkeys => "Hotkeys",
            Page::Settings => "Settings",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeLevel {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct Notice {
    pub level: NoticeLevel,
    pub text: String,
}

pub enum ImageState {
    Unassigned,
    Ready(TextureHandle),
    Broken(String),
}

struct PendingImport {
    rx: Receiver<Option<PathBuf>>,
    character_id: String,
    expression: Expression,
}

pub struct AppState {
    pub settings: Settings,
    pub app_dir: PathBuf,
    pub audio: AudioRuntime,
    pub devices: Vec<InputDeviceInfo>,
    pub textures: TextureCache,
    pub mode: ControlMode,
    pub page: Page,
    pub notices: Vec<Notice>,
    /// Character id awaiting delete confirmation.
    pub confirm_delete: Option<String>,
    dirty_since: Option<Instant>,
    pending_import: Option<PendingImport>,
}

impl AppState {
    pub fn new() -> Self {
        let app_dir = paths::app_dir();
        if let Err(e) = std::fs::create_dir_all(&app_dir) {
            tracing::error!(error = %e, "couldn't create data folder");
        }
        let outcome = Settings::load_from(&paths::settings_file(&app_dir));
        let mut state = Self {
            settings: outcome.settings,
            app_dir,
            audio: AudioRuntime::new(),
            devices: Vec::new(),
            textures: TextureCache::default(),
            mode: ControlMode::Auto,
            page: Page::Studio,
            notices: Vec::new(),
            confirm_delete: None,
            dirty_since: None,
            pending_import: None,
        };
        if let Some(w) = outcome.warning {
            state.notify(NoticeLevel::Warning, w);
        }
        state.refresh_devices();
        if state.settings.audio.capture_on_launch {
            state.start_capture();
        }
        state
    }

    pub fn notify(&mut self, level: NoticeLevel, text: impl Into<String>) {
        let text = text.into();
        if !self.notices.iter().any(|n| n.text == text) {
            self.notices.push(Notice { level, text });
        }
    }

    // ----- audio -----

    pub fn refresh_devices(&mut self) {
        match list_input_devices() {
            Ok(d) => self.devices = d,
            Err(e) => {
                self.devices.clear();
                self.notify(NoticeLevel::Error, format!("Couldn't list microphones: {e:#}"));
            }
        }
    }

    pub fn gate_config(&self) -> GateConfig {
        let a = &self.settings.audio;
        GateConfig {
            open_threshold: db_to_linear(a.threshold_db),
            close_ratio: 0.7,
            attack: a.attack_ms as f32 / 1000.0,
            release: a.release_ms as f32 / 1000.0,
        }
    }

    pub fn start_capture(&mut self) {
        let wanted = self.settings.audio.device_id.clone();
        match self.audio.start(wanted.as_deref()) {
            Ok(()) => {}
            Err(first) if wanted.is_some() => match self.audio.start(None) {
                Ok(()) => self.notify(
                    NoticeLevel::Warning,
                    format!("Couldn't open your saved microphone ({first}). Using the system default instead."),
                ),
                Err(e) => self.notify(NoticeLevel::Error, format!("Couldn't start the microphone: {e}.")),
            },
            Err(e) => self.notify(NoticeLevel::Error, format!("Couldn't start the microphone: {e}.")),
        }
    }

    pub fn stop_capture(&mut self) {
        self.audio.stop();
    }

    pub fn select_device(&mut self, id: Option<String>) {
        self.settings.audio.device_id = id;
        self.mark_dirty();
        if self.audio.is_running() {
            self.start_capture();
        }
    }

    // ----- characters / images -----

    pub fn current_character(&self) -> &Character {
        self.settings
            .characters
            .iter()
            .find(|c| c.id == self.settings.current_character)
            .unwrap_or(&self.settings.characters[0])
    }

    pub fn current_character_mut(&mut self) -> &mut Character {
        let id = self.settings.current_character.clone();
        let idx = self.settings.characters.iter().position(|c| c.id == id).unwrap_or(0);
        &mut self.settings.characters[idx]
    }

    pub fn select_character(&mut self, id: &str) {
        if self.settings.current_character != id {
            self.settings.current_character = id.to_owned();
            self.mark_dirty();
        }
    }

    pub fn add_character(&mut self) {
        let n = self.settings.characters.len() + 1;
        let c = Character::new(format!("New sprout {n}"));
        self.settings.current_character = c.id.clone();
        self.settings.characters.push(c);
        self.mark_dirty();
    }

    /// Remove a profile. Its image files stay on disk.
    pub fn delete_character(&mut self, id: &str) {
        if self.settings.characters.len() > 1 {
            self.settings.characters.retain(|c| c.id != id);
            self.settings.validate();
            self.mark_dirty();
        }
    }

    pub fn texture_for(&mut self, ctx: &Context, expr: Expression) -> ImageState {
        let Some(rel) = self.current_character().image_path(expr.key()).map(str::to_owned) else {
            return ImageState::Unassigned;
        };
        let path = paths::resolve(&self.app_dir, &rel);
        match self.textures.get(ctx, &path) {
            Ok(t) => ImageState::Ready(t),
            Err(e) => ImageState::Broken(e),
        }
    }

    /// What the stage should show: the wanted expression, or Idle if that has no usable image.
    /// The bool is true when we fell back.
    pub fn stage_image(&mut self, ctx: &Context) -> (Expression, ImageState, bool) {
        let want = self.mode.resolve(self.audio.talking);
        match self.texture_for(ctx, want) {
            ImageState::Ready(t) => (want, ImageState::Ready(t), false),
            other if want == Expression::Idle => (want, other, false),
            _ => (Expression::Idle, self.texture_for(ctx, Expression::Idle), true),
        }
    }

    pub fn import_pending(&self) -> bool {
        self.pending_import.is_some()
    }

    /// Open a file picker on a helper thread so the UI never freezes.
    pub fn begin_import(&mut self, ctx: &Context, expression: Expression) {
        if self.pending_import.is_some() {
            return;
        }
        let (tx, rx) = bounded(1);
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .set_title("Choose a transparent PNG")
                .add_filter("PNG image", &["png"])
                .pick_file();
            let _ = tx.send(picked);
            ctx2.request_repaint();
        });
        self.pending_import =
            Some(PendingImport { rx, character_id: self.current_character().id.clone(), expression });
    }

    fn poll_import(&mut self) {
        let Some(p) = &self.pending_import else { return };
        let result = match p.rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        let (character_id, expression) = (p.character_id.clone(), p.expression);
        self.pending_import = None;
        if let Some(src) = result {
            self.finish_import(&character_id, expression, &src);
        }
    }

    fn finish_import(&mut self, character_id: &str, expression: Expression, src: &std::path::Path) {
        if let Err(e) = load_color_image(src) {
            self.notify(NoticeLevel::Error, format!("That file isn't a usable PNG: {e:#}"));
            return;
        }
        match paths::copy_into_library(&self.app_dir, character_id, expression.key(), src) {
            Ok(rel) => {
                if let Some(c) = self.settings.characters.iter_mut().find(|c| c.id == character_id) {
                    c.set_image(expression.key(), rel);
                }
                self.mark_dirty();
            }
            Err(e) => self.notify(NoticeLevel::Error, format!("Couldn't import the image: {e:#}")),
        }
    }

    // ----- persistence & frame tick -----

    pub fn mark_dirty(&mut self) {
        self.dirty_since.get_or_insert_with(Instant::now);
    }

    pub fn save_now(&mut self) {
        self.dirty_since = None;
        if let Err(e) = self.settings.save_to(&paths::settings_file(&self.app_dir)) {
            tracing::error!(error = %e, "saving settings failed");
            self.notify(NoticeLevel::Error, format!("Couldn't save your settings: {e:#}"));
        }
    }

    /// Per-frame housekeeping. Cheap: no file or device access unless something changed.
    pub fn tick(&mut self, ctx: &Context) {
        let gate = self.gate_config();
        self.audio.poll(gate);
        if let Some(msg) = self.audio.take_error() {
            self.notify(NoticeLevel::Error, msg);
            self.refresh_devices();
        }
        self.poll_import();
        if let Some(since) = self.dirty_since {
            if since.elapsed() > Duration::from_millis(600) {
                self.save_now();
            } else {
                ctx.request_repaint_after(Duration::from_millis(650));
            }
        }
        if self.audio.is_running() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }

    pub fn shutdown(&mut self) {
        self.audio.stop();
        self.save_now();
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
