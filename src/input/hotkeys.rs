//! OS-wide shortcut registration.
//!
//! Windows and X11 are supported by the `global-hotkey` crate. Wayland does not
//! allow apps to grab keys globally, so there registration may succeed without
//! ever firing; the app also listens for the same shortcuts while its own window
//! is focused (handled in `state.rs`), which works everywhere.

use std::collections::HashMap;

use global_hotkey::hotkey::{HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use super::{Binding, code_for};

pub struct HotkeyService {
    manager: Option<GlobalHotKeyManager>,
    registered: Vec<HotKey>,
    by_id: HashMap<u32, usize>,
    /// Set when the OS refused to start global shortcuts at all.
    pub init_error: Option<String>,
}

impl HotkeyService {
    /// Must be created on the main (UI) thread: Windows delivers hotkey messages there.
    pub fn new() -> Self {
        match GlobalHotKeyManager::new() {
            Ok(m) => Self { manager: Some(m), registered: Vec::new(), by_id: HashMap::new(), init_error: None },
            Err(e) => {
                tracing::warn!(error = %e, "global hotkeys unavailable");
                Self {
                    manager: None,
                    registered: Vec::new(),
                    by_id: HashMap::new(),
                    init_error: Some(format!("Global shortcuts aren't available here ({e}). Shortcuts still work while SproutTuber is the active window.")),
                }
            }
        }
    }

    pub fn is_global_available(&self) -> bool {
        self.manager.is_some()
    }

    /// Replace all registrations with `bindings`. Returns `(binding index, message)` for each failure.
    pub fn sync(&mut self, bindings: &[Binding]) -> Vec<(usize, String)> {
        let Some(manager) = &self.manager else { return Vec::new() };
        if let Err(e) = manager.unregister_all(&self.registered) {
            tracing::warn!(error = %e, "unregistering old hotkeys failed");
        }
        self.registered.clear();
        self.by_id.clear();

        let mut failures = Vec::new();
        for (i, b) in bindings.iter().enumerate() {
            let Some(code) = code_for(&b.shortcut.key) else {
                failures.push((i, "This key isn't supported.".to_owned()));
                continue;
            };
            let mut mods = Modifiers::empty();
            if b.shortcut.ctrl {
                mods |= Modifiers::CONTROL;
            }
            if b.shortcut.shift {
                mods |= Modifiers::SHIFT;
            }
            if b.shortcut.alt {
                mods |= Modifiers::ALT;
            }
            let hotkey = HotKey::new(if mods.is_empty() { None } else { Some(mods) }, code);
            match manager.register(hotkey) {
                Ok(()) => {
                    self.by_id.insert(hotkey.id(), i);
                    self.registered.push(hotkey);
                }
                Err(e) => {
                    tracing::warn!(shortcut = %b.shortcut, error = %e, "hotkey registration failed");
                    failures.push((i, "Another program is probably using this shortcut. It still works while SproutTuber is focused.".to_owned()));
                }
            }
        }
        failures
    }

    /// Indices of bindings pressed since the last call.
    pub fn poll(&self) -> Vec<usize> {
        let mut out = Vec::new();
        if self.manager.is_none() {
            return out;
        }
        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if ev.state == HotKeyState::Pressed {
                if let Some(&i) = self.by_id.get(&ev.id) {
                    out.push(i);
                }
            }
        }
        out
    }
}

impl Default for HotkeyService {
    fn default() -> Self {
        Self::new()
    }
}
