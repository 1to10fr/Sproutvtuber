//! Application state shared by all pages. Holds no drawing code.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, TryRecvError, bounded};
use egui::{Context, TextureHandle};

use crate::audio::capture::{InputDeviceInfo, list_input_devices};
use crate::audio::detector::db_to_linear;
use crate::audio::engine::AudioRuntime;
use crate::audio::smoothing::GateConfig;
use crate::avatar::animation::{Blinker, Pop, ShoutHold, flap_phase, MotionRunner, Pose, ease, fade_progress};
use crate::avatar::character::Character;
use crate::avatar::expression::{ControlMode, Expression};
use crate::config::{Settings, bundle, paths};
use crate::input::hotkeys::HotkeyService;
use crate::input::{Action, Binding, HotkeyMode, Shortcut, find_conflict};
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

#[derive(Clone)]
pub enum ImageState {
    Unassigned,
    Ready(TextureHandle),
    Broken(String),
}

/// What both avatar views should draw this frame, including any cross-fade.
#[derive(Clone)]
pub struct Visual {
    pub shown: Expression,
    pub image: ImageState,
    pub fell_back: bool,
    /// Image being faded out underneath, while `blend` < 1.
    pub previous: Option<TextureHandle>,
    pub blend: f32,
    pub pose: Pose,
    pub mirror: bool,
}

/// Which extra image (if any) replaces the normal one this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Overlay {
    None,
    Flap,
    Blink,
    Shout,
    Sleep,
}

impl Overlay {
    /// Fast frame-to-frame swaps shouldn't cross-fade.
    fn snappy(self) -> bool {
        matches!(self, Overlay::Flap | Overlay::Blink)
    }
}

enum PendingKind {
    Image { character_id: String, key: String },
    Export { character_id: String },
    ImportCharacter,
}

struct PendingImport {
    rx: Receiver<Option<PathBuf>>,
    kind: PendingKind,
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
    pub visual: Visual,
    shown_texture: Option<egui::TextureId>,
    blinker: Blinker,
    shout: ShoutHold,
    was_overlay: Overlay,
    pop: Pop,
    was_talking: bool,
    last_active: Instant,
    motion: MotionRunner,
    last_frame: Instant,
    started: Instant,
    held: HashMap<Action, Instant>,
    /// Expression a dropped PNG file is assigned to.
    pub drop_target: Expression,
    fade_start: Instant,
    reconnect_at: Option<Instant>,
    reconnect_tries: u32,
    pub hotkeys: HotkeyService,
    /// Action whose shortcut is being recorded on the Hotkeys page.
    pub recording: Option<Action>,
    /// Per-action registration problems from the OS.
    pub hotkey_errors: HashMap<Action, String>,
    last_fired: HashMap<Action, Instant>,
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
            visual: Visual { shown: Expression::Idle, image: ImageState::Unassigned, fell_back: false, previous: None, blend: 1.0, pose: Pose::default(), mirror: false },
            shown_texture: None,
            blinker: Blinker::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7)),
            was_overlay: Overlay::None,
            pop: Pop::default(),
            was_talking: false,
            last_active: Instant::now(),
            shout: ShoutHold::default(),
            motion: MotionRunner::default(),
            last_frame: Instant::now(),
            started: Instant::now(),
            held: HashMap::new(),
            drop_target: Expression::Idle,
            fade_start: Instant::now(),
            reconnect_at: None,
            reconnect_tries: 0,
            hotkeys: HotkeyService::new(),
            recording: None,
            hotkey_errors: HashMap::new(),
            last_fired: HashMap::new(),
            dirty_since: None,
            pending_import: None,
        };
        if let Some(w) = outcome.warning {
            state.notify(NoticeLevel::Warning, w);
        }
        state.refresh_devices();
        state.sync_hotkeys();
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
            close_ratio: 0.85,
            attack: a.attack_ms as f32 / 1000.0,
            release: a.release_ms as f32 / 1000.0,
        }
    }

    pub fn start_capture(&mut self) {
        self.reconnect_at = None;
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
        self.reconnect_at = None;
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

    pub fn texture_for(&mut self, ctx: &Context, expr: &Expression) -> ImageState {
        self.texture_for_key(ctx, &expr.key())
    }

    pub fn texture_for_key(&mut self, ctx: &Context, key: &str) -> ImageState {
        let Some(rel) = self.current_character().image_path(key).map(str::to_owned) else {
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
        let want = self.mode.resolve(self.audio.talking, Instant::now());
        match self.texture_for(ctx, &want) {
            ImageState::Ready(t) => (want, ImageState::Ready(t), false),
            other if want == Expression::Idle => (want, other, false),
            _ => (Expression::Idle, self.texture_for(ctx, &Expression::Idle), true),
        }
    }

    /// Decide what to draw and advance the cross-fade. Runs once per frame for all windows.
    fn update_visual(&mut self, ctx: &Context) {
        let (shown, mut image, fell_back) = self.stage_image(ctx);
        let now_i = Instant::now();
        if self.audio.talking || shown != Expression::Idle {
            self.last_active = now_i;
        }
        if self.audio.talking && !self.was_talking {
            self.pop.trigger();
        }
        self.was_talking = self.audio.talking;
        let overlay = if self.apply_sleep(ctx, &shown, fell_back, &mut image) {
            Overlay::Sleep
        } else if self.apply_shout(ctx, &shown, fell_back, &mut image) {
            Overlay::Shout
        } else {
            let flapping = self.apply_flap(ctx, &shown, fell_back, &mut image);
            if self.apply_blink(ctx, &shown, fell_back, &mut image) {
                Overlay::Blink
            } else if flapping {
                Overlay::Flap
            } else {
                Overlay::None
            }
        };
        let new_tex = if let ImageState::Ready(t) = &image { Some(t.id()) } else { None };
        if new_tex != self.shown_texture {
            let instant = overlay != self.was_overlay && (overlay.snappy() || self.was_overlay.snappy());
            self.visual.previous = match (&self.visual.image, new_tex) {
                (ImageState::Ready(old), Some(_)) if !instant => Some(old.clone()),
                _ => None,
            };
            // Blinks snap; expression changes cross-fade.
            self.fade_start = if instant { Instant::now() - Duration::from_secs(10) } else { Instant::now() };
            self.shown_texture = new_tex;
        }
        self.was_overlay = overlay;
        let total = Duration::from_millis(u64::from(self.settings.appearance.transition_ms));
        let progress = fade_progress(self.fade_start.elapsed(), total);
        self.visual.blend = ease(progress);
        if progress >= 1.0 {
            self.visual.previous = None;
        } else {
            ctx.request_repaint_after(self.frame_interval());
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        let m = self.current_character().motion.clone();
        let level = if self.audio.talking { ((self.audio.level_db - self.settings.audio.threshold_db) / 20.0).clamp(0.0, 1.0) } else { 0.0 };
        self.visual.pose = self.motion.update(dt, level, self.started.elapsed().as_secs_f32(), &m);
        self.visual.mirror = m.mirror;
        let pop = self.current_character().flair.pop;
        self.visual.pose.scale *= self.pop.factor(dt, pop);
        if self.pop.active() {
            ctx.request_repaint_after(self.frame_interval());
        }
        if m.breathing > 0.0 || (m.bounce > 0.0 && !self.motion.is_settled()) {
            ctx.request_repaint_after(self.frame_interval());
        }
        self.visual.shown = shown;
        self.visual.image = image;
        self.visual.fell_back = fell_back;
    }

    /// Show the sleeping image after a long quiet spell. Returns whether it is showing.
    fn apply_sleep(&mut self, ctx: &Context, shown: &Expression, fell_back: bool, image: &mut ImageState) -> bool {
        let fl = self.current_character().flair.clamped();
        if !fl.sleep_enabled || *shown != Expression::Idle || fell_back || self.audio.talking {
            return false;
        }
        let ImageState::Ready(t) = self.texture_for_key(ctx, "sleeping") else { return false };
        let limit = Duration::from_secs(u64::from(fl.sleep_after_secs));
        let idle_for = self.last_active.elapsed();
        if idle_for < limit {
            ctx.request_repaint_after(limit - idle_for);
            return false;
        }
        *image = ImageState::Ready(t);
        true
    }

    /// Alternate talking frames while speaking. Returns whether the alternate frame is up.
    fn apply_flap(&mut self, ctx: &Context, shown: &Expression, fell_back: bool, image: &mut ImageState) -> bool {
        let fl = self.current_character().flair.clamped();
        if !fl.flap_enabled || *shown != Expression::Talking || fell_back {
            return false;
        }
        let ImageState::Ready(t) = self.texture_for_key(ctx, "talking_alt") else { return false };
        ctx.request_repaint_after(Duration::from_millis(u64::from(fl.flap_ms)).max(self.frame_interval()));
        let on = flap_phase(self.started.elapsed().as_secs_f64(), fl.flap_ms);
        if on {
            *image = ImageState::Ready(t);
        }
        on
    }

    /// Swap in the loud image while you're shouting. Returns whether it is showing.
    fn apply_shout(&mut self, ctx: &Context, shown: &Expression, fell_back: bool, image: &mut ImageState) -> bool {
        let cfg = self.current_character().shout.clone();
        let on = *shown == Expression::Talking && !fell_back && cfg.enabled;
        let tex = if on { self.texture_for_key(ctx, "talking_loud") } else { ImageState::Unassigned };
        let ImageState::Ready(t) = tex else {
            self.shout = ShoutHold::default();
            return false;
        };
        let now = self.started.elapsed().as_secs_f64();
        let loud = self.shout.update(now, self.audio.level_db, self.settings.audio.threshold_db, &cfg, self.audio.talking);
        if let Some(r) = self.shout.remaining(now) {
            ctx.request_repaint_after(Duration::from_secs_f64(r).max(self.frame_interval()));
        }
        if loud {
            *image = ImageState::Ready(t);
        }
        loud
    }

    /// Blink right now, so you can check your eyes-closed image works.
    pub fn test_blink(&mut self) {
        let now = self.started.elapsed().as_secs_f64();
        self.blinker.blink_now(now);
    }

    /// Swap in the blink frame when it's time. Returns whether a blink is showing.
    fn apply_blink(&mut self, ctx: &Context, shown: &Expression, fell_back: bool, image: &mut ImageState) -> bool {
        let key = match shown {
            Expression::Idle => "idle_blink",
            Expression::Talking => "talking_blink",
            _ => "",
        };
        let cfg = self.current_character().blink.clone();
        let usable = !key.is_empty() && !fell_back && cfg.enabled && matches!(image, ImageState::Ready(_));
        let blink_tex = if usable { self.texture_for_key(ctx, key) } else { ImageState::Unassigned };
        let mut blinking = false;
        if let ImageState::Ready(t) = blink_tex {
            let now = self.started.elapsed().as_secs_f64();
            blinking = self.blinker.update(now, &cfg);
            if let Some(wait) = self.blinker.next_change(now, &cfg) {
                ctx.request_repaint_after(Duration::from_secs_f64(wait).max(self.frame_interval()));
            }
            if blinking {
                *image = ImageState::Ready(t);
            }
        }
        blinking
    }

    /// After the microphone drops out, keep trying the same device every few seconds.
    fn try_reconnect(&mut self, ctx: &Context) {
        let Some(at) = self.reconnect_at else { return };
        let now = Instant::now();
        if now < at {
            ctx.request_repaint_after(at - now);
            return;
        }
        let wanted = self.settings.audio.device_id.clone();
        if self.audio.start(wanted.as_deref()).is_ok() {
            self.reconnect_at = None;
            self.notices.retain(|n| !n.text.starts_with("Microphone stopped"));
            self.notify(NoticeLevel::Info, "Microphone reconnected.");
        } else {
            // Back off (3s, 6s, ... up to 15s) so a missing device isn't hammered.
            self.reconnect_tries += 1;
            let wait = Duration::from_secs((3 * self.reconnect_tries.min(5)) as u64);
            self.reconnect_at = Some(now + wait);
            ctx.request_repaint_after(wait);
        }
    }

    /// Time between redraws while something is animating or the mic is live.
    fn frame_interval(&self) -> Duration {
        Duration::from_secs_f32(1.0 / self.settings.appearance.max_fps.max(1) as f32)
    }

    pub fn duplicate_current_character(&mut self) {
        let id = self.settings.current_character.clone();
        if let Some(new_id) = self.settings.duplicate_character(&id) {
            self.settings.current_character = new_id;
            self.mark_dirty();
        }
    }

    pub fn move_current_character(&mut self, delta: i32) {
        let id = self.settings.current_character.clone();
        self.settings.move_character(&id, delta);
        self.mark_dirty();
    }

    /// Forget cached images so files that were moved back or fixed load again.
    pub fn reload_images(&mut self) {
        self.textures.clear();
    }

    pub fn import_pending(&self) -> bool {
        self.pending_import.is_some()
    }

    /// Open a file picker on a helper thread so the UI never freezes.
    pub fn begin_import(&mut self, ctx: &Context, expression: Expression) {
        self.begin_import_key(ctx, expression.key());
    }

    pub fn begin_import_key(&mut self, ctx: &Context, key: String) {
        let character_id = self.current_character().id.clone();
        self.spawn_dialog(ctx, PendingKind::Image { character_id, key }, || {
            rfd::FileDialog::new().set_title("Choose a transparent PNG").add_filter("PNG image", &["png"]).pick_file()
        });
    }

    pub fn begin_export(&mut self, ctx: &Context) {
        let c = self.current_character();
        let name: String = c.name.chars().filter(|ch| ch.is_alphanumeric() || *ch == ' ' || *ch == '-').collect();
        let file = format!("{}.rustyvtuber", name.trim());
        let kind = PendingKind::Export { character_id: c.id.clone() };
        self.spawn_dialog(ctx, kind, move || {
            rfd::FileDialog::new()
                .set_title("Export character")
                .set_file_name(file)
                .add_filter("Rustyvtuber character", &["rustyvtuber"])
                .save_file()
        });
    }

    pub fn begin_import_character(&mut self, ctx: &Context) {
        self.spawn_dialog(ctx, PendingKind::ImportCharacter, || {
            rfd::FileDialog::new()
                .set_title("Import character")
                .add_filter("Rustyvtuber character", &["rustyvtuber"])
                .pick_file()
        });
    }

    fn spawn_dialog(&mut self, ctx: &Context, kind: PendingKind, dialog: impl FnOnce() -> Option<PathBuf> + Send + 'static) {
        if self.pending_import.is_some() {
            return;
        }
        let (tx, rx) = bounded(1);
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(dialog());
            ctx2.request_repaint();
        });
        self.pending_import = Some(PendingImport { rx, kind });
    }

    fn poll_import(&mut self) {
        let Some(p) = &self.pending_import else { return };
        let result = match p.rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        let Some(PendingImport { kind, .. }) = self.pending_import.take() else { return };
        let Some(path) = result else { return };
        match kind {
            PendingKind::Image { character_id, key } => self.finish_import(&character_id, &key, &path),
            PendingKind::Export { character_id } => self.finish_export(&character_id, path),
            PendingKind::ImportCharacter => self.finish_import_character(&path),
        }
    }

    fn finish_export(&mut self, character_id: &str, mut dest: PathBuf) {
        if dest.extension().is_none() {
            dest.set_extension("rustyvtuber");
        }
        let Some(c) = self.settings.characters.iter().find(|c| c.id == character_id).cloned() else { return };
        match bundle::export_character(&self.app_dir, &c, &dest) {
            Ok(w) if w.is_empty() => self.notify(NoticeLevel::Info, format!("Exported to {}", dest.display())),
            Ok(w) => self.notify(NoticeLevel::Warning, format!("Exported with warnings: {}", w.join("; "))),
            Err(e) => self.notify(NoticeLevel::Error, format!("Couldn't export: {e:#}")),
        }
    }

    fn finish_import_character(&mut self, src: &std::path::Path) {
        match bundle::import_character(&self.app_dir, src) {
            Ok((c, warnings)) => {
                let id = c.id.clone();
                self.settings.characters.push(c);
                self.select_character(&id);
                self.mark_dirty();
                if warnings.is_empty() {
                    self.notify(NoticeLevel::Info, "Character imported.");
                } else {
                    self.notify(NoticeLevel::Warning, format!("Imported with warnings: {}", warnings.join("; ")));
                }
            }
            Err(e) => self.notify(NoticeLevel::Error, format!("Couldn't import that file: {e:#}")),
        }
    }

    fn finish_import(&mut self, character_id: &str, key: &str, src: &std::path::Path) {
        if let Err(e) = load_color_image(src) {
            self.notify(NoticeLevel::Error, format!("That file isn't a usable PNG: {e:#}"));
            return;
        }
        match paths::copy_into_library(&self.app_dir, character_id, key, src) {
            Ok(rel) => {
                if let Some(c) = self.settings.characters.iter_mut().find(|c| c.id == character_id) {
                    c.set_image(key, rel);
                }
                self.mark_dirty();
            }
            Err(e) => self.notify(NoticeLevel::Error, format!("Couldn't import the image: {e:#}")),
        }
    }

    pub fn toggle_avatar_window(&mut self) {
        let w = &mut self.settings.avatar_window;
        w.open = !w.open;
        self.mark_dirty();
    }

    // ----- expressions & hotkeys -----

    /// Switch to `expr`. Pressing the same expression again returns to Auto.
    /// `hold_secs` makes it temporary; otherwise it stays until changed.
    pub fn activate(&mut self, expr: Expression, hold_secs: Option<f32>) {
        if self.mode.manual_expression() == Some(&expr) {
            self.mode = ControlMode::Auto;
        } else if let Some(secs) = hold_secs.filter(|s| *s > 0.0) {
            self.mode = ControlMode::temporary(expr, Instant::now(), Duration::from_secs_f32(secs));
        } else {
            self.mode = ControlMode::Locked(expr);
        }
    }

    pub fn action_label(&self, action: &Action) -> String {
        match action {
            Action::SetExpression(key) => match Expression::from_key(key) {
                Some(e) if self.current_character().has_expression(&e) => self.current_character().label(&e),
                _ => "an expression of another character".to_owned(),
            },
            Action::Auto => "Back to automatic".to_owned(),
            Action::NextCharacter => "Next character".to_owned(),
            Action::ToggleMic => "Toggle microphone".to_owned(),
            Action::ToggleAvatar => "Show/hide avatar window".to_owned(),
        }
    }

    pub fn binding_for(&self, action: &Action) -> Option<&Binding> {
        self.settings.hotkeys.iter().find(|b| &b.action == action)
    }

    pub fn sync_hotkeys(&mut self) {
        let failures = self.hotkeys.sync(&self.settings.hotkeys);
        self.hotkey_errors = failures
            .into_iter()
            .filter_map(|(i, msg)| self.settings.hotkeys.get(i).map(|b| (b.action.clone(), msg)))
            .collect();
    }

    /// Assign a shortcut, refusing (with an explanation) if another action already uses it.
    pub fn set_binding(&mut self, action: Action, shortcut: Shortcut) -> Result<(), String> {
        if let Some(other) = find_conflict(&self.settings.hotkeys, &action, &shortcut) {
            let name = self.action_label(&other.action);
            return Err(format!("{shortcut} is already used by \"{name}\". Clear that one first or pick another shortcut."));
        }
        let (duration_secs, mode) = self.binding_for(&action).map(|b| (b.duration_secs, b.mode)).unwrap_or_default();
        self.settings.hotkeys.retain(|b| b.action != action);
        self.settings.hotkeys.push(Binding { action, shortcut, duration_secs, mode });
        self.sync_hotkeys();
        self.mark_dirty();
        Ok(())
    }

    pub fn clear_binding(&mut self, action: &Action) {
        self.settings.hotkeys.retain(|b| &b.action != action);
        self.sync_hotkeys();
        self.mark_dirty();
    }

    pub fn set_hotkey_mode(&mut self, action: &Action, mode: HotkeyMode) {
        if let Some(b) = self.settings.hotkeys.iter_mut().find(|b| &b.action == action) {
            b.mode = mode;
            self.mark_dirty();
        }
    }

    /// Assign an image file (e.g. dropped onto the window) to an expression of the current character.
    pub fn import_path(&mut self, expression: Expression, path: &std::path::Path) {
        let id = self.current_character().id.clone();
        self.finish_import(&id, &expression.key(), path);
    }

    pub fn set_hold_secs(&mut self, action: &Action, secs: f32) {
        if let Some(b) = self.settings.hotkeys.iter_mut().find(|b| &b.action == action) {
            b.duration_secs = (secs > 0.0).then_some(secs);
            self.mark_dirty();
        }
    }

    fn run_action(&mut self, binding: Binding, pressed: bool) {
        let now = Instant::now();
        if !pressed {
            self.held.remove(&binding.action);
            // Releasing a Hold shortcut returns to automatic.
            if let (HotkeyMode::Hold, Action::SetExpression(key)) = (binding.mode, &binding.action) {
                if Expression::from_key(key).as_ref() == self.mode.manual_expression() {
                    self.mode = ControlMode::Auto;
                }
            }
            return;
        }
        // Global and in-window detection can both report one press, and key-repeat can
        // report it many times: accept a press only if it isn't a duplicate.
        let recent = self.last_fired.get(&binding.action).is_some_and(|t| now.duration_since(*t) < Duration::from_millis(250));
        let still_held = self.held.get(&binding.action).is_some_and(|t| now.duration_since(*t) < Duration::from_secs(3));
        if recent || still_held {
            return;
        }
        self.last_fired.insert(binding.action.clone(), now);
        self.held.insert(binding.action.clone(), now);
        match &binding.action {
            Action::SetExpression(key) => {
                if let Some(e) = Expression::from_key(key).filter(|e| self.current_character().has_expression(e)) {
                    match binding.mode {
                        HotkeyMode::Hold => self.mode = ControlMode::Locked(e),
                        HotkeyMode::Toggle => self.activate(e, binding.duration_secs),
                    }
                }
            }
            Action::Auto => self.mode = ControlMode::Auto,
            Action::NextCharacter => {
                let chars = &self.settings.characters;
                let i = chars.iter().position(|c| c.id == self.settings.current_character).unwrap_or(0);
                let next = chars[(i + 1) % chars.len()].id.clone();
                self.select_character(&next);
            }
            Action::ToggleAvatar => self.toggle_avatar_window(),
            Action::ToggleMic => {
                if self.audio.is_running() {
                    self.stop_capture();
                } else {
                    self.start_capture();
                }
            }
        }
    }

    fn handle_hotkeys(&mut self, ctx: &Context) {
        let global = self.hotkeys.poll();
        if self.recording.is_some() {
            return; // while recording, key presses must not trigger anything
        }
        let mut fired: Vec<(Binding, bool)> =
            global.into_iter().filter_map(|(i, down)| self.settings.hotkeys.get(i).cloned().map(|b| (b, down))).collect();
        if !ctx.egui_wants_keyboard_input() {
            let events: Vec<(String, bool, egui::Modifiers)> = ctx.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Key { key, physical_key, pressed, repeat: false, modifiers, .. } => {
                            Some((physical_key.unwrap_or(*key).name().to_owned(), *pressed, *modifiers))
                        }
                        _ => None,
                    })
                    .collect()
            });
            for (name, down, m) in events {
                for b in &self.settings.hotkeys {
                    // Modifiers are often released before the main key, so match releases by key alone.
                    let hit = if down { b.shortcut.matches(&name, m.ctrl, m.shift, m.alt) } else { b.shortcut.key == name };
                    if hit {
                        fired.push((b.clone(), down));
                    }
                }
            }
        }
        for (b, down) in fired {
            self.run_action(b, down);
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
            self.notify(NoticeLevel::Error, format!("{msg} Trying to reconnect..."));
            self.refresh_devices();
            self.reconnect_tries = 0;
            self.reconnect_at = Some(Instant::now() + Duration::from_secs(3));
        }
        self.try_reconnect(ctx);
        if let Some(db) = self.audio.take_calibration_result() {
            self.settings.audio.threshold_db = db;
            self.mark_dirty();
            self.notify(NoticeLevel::Info, format!("Threshold set to {db:.0} dB, just above your background noise."));
        }
        let scale = self.settings.appearance.ui_scale;
        if (ctx.zoom_factor() - scale).abs() > 0.001 {
            ctx.set_zoom_factor(scale);
        }
        self.update_visual(ctx);
        self.poll_import();
        let now = Instant::now();
        if self.mode.expire(now) {
            ctx.request_repaint();
        }
        if let Some(left) = self.mode.remaining(now) {
            ctx.request_repaint_after(left.min(Duration::from_millis(250)));
        }
        self.handle_hotkeys(ctx);
        if let Some(since) = self.dirty_since {
            if since.elapsed() > Duration::from_millis(600) {
                self.save_now();
            } else {
                ctx.request_repaint_after(Duration::from_millis(650));
            }
        }
        if self.audio.is_running() {
            ctx.request_repaint_after(self.frame_interval());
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
