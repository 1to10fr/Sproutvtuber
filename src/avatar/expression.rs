//! Expression kinds and the rule that decides which one is on screen.

/// Built-in expressions for Milestone 0.1. More arrive in 0.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Expression {
    Idle,
    Talking,
}

impl Expression {
    pub const ALL: [Expression; 2] = [Expression::Idle, Expression::Talking];

    /// Stable key used in saved profiles.
    pub fn key(self) -> &'static str {
        match self {
            Expression::Idle => "idle",
            Expression::Talking => "talking",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Expression::Idle => "Idle",
            Expression::Talking => "Talking",
        }
    }

    /// Only Idle is mandatory.
    pub fn is_required(self) -> bool {
        self == Expression::Idle
    }
}

/// Who is driving the avatar right now.
///
/// `Locked` always beats the microphone, so automatic Talking can never
/// replace a manually chosen expression. Later milestones extend this with
/// temporary expressions that expire back to `Auto`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlMode {
    #[default]
    Auto,
    Locked(Expression),
}

impl ControlMode {
    pub fn resolve(self, talking: bool) -> Expression {
        match self {
            ControlMode::Locked(e) => e,
            ControlMode::Auto if talking => Expression::Talking,
            ControlMode::Auto => Expression::Idle,
        }
    }
}
