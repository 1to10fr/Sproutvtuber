//! Expression kinds and the rule that decides which one is on screen.

use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Expression {
    Idle,
    Talking,
    Laughing,
    Angry,
    Shocked,
    Crying,
    Embarrassed,
    DeadInside,
    Goofy,
    /// User-defined; the string is a stable id, the display name lives on the character.
    Custom(String),
}

impl Expression {
    pub fn built_in() -> [Expression; 9] {
        use Expression::*;
        [Idle, Talking, Laughing, Angry, Shocked, Crying, Embarrassed, DeadInside, Goofy]
    }

    /// Stable key used in saved profiles. Idle/Talking keys match Milestone 0.1 files.
    pub fn key(&self) -> String {
        match self {
            Expression::Idle => "idle".into(),
            Expression::Talking => "talking".into(),
            Expression::Laughing => "laughing".into(),
            Expression::Angry => "angry".into(),
            Expression::Shocked => "shocked".into(),
            Expression::Crying => "crying".into(),
            Expression::Embarrassed => "embarrassed".into(),
            Expression::DeadInside => "dead_inside".into(),
            Expression::Goofy => "goofy".into(),
            Expression::Custom(id) => format!("custom-{id}"),
        }
    }

    pub fn from_key(key: &str) -> Option<Expression> {
        if let Some(id) = key.strip_prefix("custom-") {
            return Some(Expression::Custom(id.to_owned()));
        }
        Self::built_in().into_iter().find(|e| e.key() == key)
    }

    /// Display name for built-ins. Custom names come from `Character::label`.
    pub fn default_label(&self) -> &str {
        match self {
            Expression::Idle => "Idle",
            Expression::Talking => "Talking",
            Expression::Laughing => "Laughing",
            Expression::Angry => "Angry",
            Expression::Shocked => "Shocked",
            Expression::Crying => "Crying",
            Expression::Embarrassed => "Embarrassed",
            Expression::DeadInside => "Dead Inside",
            Expression::Goofy => "Goofy",
            Expression::Custom(_) => "Custom",
        }
    }

    /// Only Idle is mandatory.
    pub fn is_required(&self) -> bool {
        *self == Expression::Idle
    }
}

/// Who is driving the avatar right now. Priority, highest first:
/// a temporary expression, then a locked one, then the microphone (`Auto`).
/// Automatic Talking can therefore never replace a manual expression.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ControlMode {
    #[default]
    Auto,
    /// Stays until the user switches back to Auto.
    Locked(Expression),
    /// Reverts to Auto by itself when `until` passes.
    Temporary { expr: Expression, until: Instant },
}

impl ControlMode {
    pub fn temporary(expr: Expression, now: Instant, duration: Duration) -> Self {
        ControlMode::Temporary { expr, until: now + duration }
    }

    pub fn resolve(&self, talking: bool, now: Instant) -> Expression {
        match self {
            ControlMode::Locked(e) => e.clone(),
            ControlMode::Temporary { expr, until } if now < *until => expr.clone(),
            ControlMode::Temporary { .. } | ControlMode::Auto if talking => Expression::Talking,
            ControlMode::Temporary { .. } | ControlMode::Auto => Expression::Idle,
        }
    }

    /// Drop an expired temporary expression. Returns true if the mode changed.
    pub fn expire(&mut self, now: Instant) -> bool {
        if matches!(self, ControlMode::Temporary { until, .. } if now >= *until) {
            *self = ControlMode::Auto;
            true
        } else {
            false
        }
    }

    pub fn remaining(&self, now: Instant) -> Option<Duration> {
        match self {
            ControlMode::Temporary { until, .. } if now < *until => Some(*until - now),
            _ => None,
        }
    }

    /// The expression a manual mode is holding, if any.
    pub fn manual_expression(&self) -> Option<&Expression> {
        match self {
            ControlMode::Locked(e) | ControlMode::Temporary { expr: e, .. } => Some(e),
            ControlMode::Auto => None,
        }
    }
}
