//! Hotkey data model: actions, shortcuts and bindings. No GUI types.

pub mod hotkeys;

use std::fmt;
use std::str::FromStr;

use global_hotkey::hotkey::Code;
use serde::{Deserialize, Serialize};

/// Something a shortcut can do.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// Expression key (see `Expression::key`).
    SetExpression(String),
    Auto,
    NextCharacter,
    ToggleMic,
    /// Show or hide the floating avatar window.
    ToggleAvatar,
}

/// How an expression shortcut behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HotkeyMode {
    /// Press to switch on, press again to switch off (optionally after a hold time).
    #[default]
    Toggle,
    /// Active only while the keys are held down.
    Hold,
}

/// Modifiers plus one key. `key` uses egui's key names ("A", "F1", "ArrowUp").
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Shortcut {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub key: String,
}

const NO_MODIFIER_OK: &[&str] = &["Insert", "Delete", "Home", "End", "PageUp", "PageDown"];
const NAMED_KEYS: &[&str] = &[
    "Space", "Enter", "Tab", "Backspace", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight",
    "Insert", "Delete", "Home", "End", "PageUp", "PageDown",
];

fn is_function_key(key: &str) -> bool {
    key.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=24).contains(&n))
}

fn is_allowed_key(key: &str) -> bool {
    let mut chars = key.chars();
    let single = match (chars.next(), chars.next()) {
        (Some(c), None) => c.is_ascii_uppercase() || c.is_ascii_digit(),
        _ => false,
    };
    single || is_function_key(key) || NAMED_KEYS.contains(&key)
}

/// Map an egui key name to the key code used for OS-wide registration.
pub fn code_for(key: &str) -> Option<Code> {
    if !is_allowed_key(key) {
        return None;
    }
    let mut chars = key.chars();
    let name = match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_uppercase() => format!("Key{c}"),
        (Some(c), None) if c.is_ascii_digit() => format!("Digit{c}"),
        _ => key.to_owned(),
    };
    Code::from_str(&name).ok()
}

impl Shortcut {
    /// Build a shortcut, rejecting combinations that would hijack normal typing.
    pub fn new(ctrl: bool, shift: bool, alt: bool, key: &str) -> Result<Self, String> {
        if !is_allowed_key(key) {
            return Err(format!("\"{key}\" can't be used as a shortcut key."));
        }
        let free = is_function_key(key) || NO_MODIFIER_OK.contains(&key);
        if !(ctrl || shift || alt) && !free {
            return Err("Hold Ctrl, Shift or Alt too. A plain key would fire whenever you type in other apps.".into());
        }
        Ok(Self { ctrl, shift, alt, key: key.to_owned() })
    }

    pub fn matches(&self, key: &str, ctrl: bool, shift: bool, alt: bool) -> bool {
        self.key == key && self.ctrl == ctrl && self.shift == shift && self.alt == alt
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.ctrl {
            f.write_str("Ctrl+")?;
        }
        if self.shift {
            f.write_str("Shift+")?;
        }
        if self.alt {
            f.write_str("Alt+")?;
        }
        f.write_str(&self.key)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub action: Action,
    pub shortcut: Shortcut,
    /// For expression actions: revert to automatic after this many seconds.
    /// `None` means the expression stays until the shortcut is pressed again.
    #[serde(default)]
    pub duration_secs: Option<f32>,
    #[serde(default)]
    pub mode: HotkeyMode,
}

/// The binding (other than the one for `action`) that already uses `shortcut`.
pub fn find_conflict<'a>(bindings: &'a [Binding], action: &Action, shortcut: &Shortcut) -> Option<&'a Binding> {
    bindings.iter().find(|b| &b.action != action && &b.shortcut == shortcut)
}
