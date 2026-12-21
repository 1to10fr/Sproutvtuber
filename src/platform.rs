//! What the floating avatar window can do on this platform.
//!
//! eframe applies window flags (transparency, always-on-top, click-through) from the
//! window description we give it every frame, so there is no imperative
//! `show()/hide()` layer to abstract. The part that really differs between
//! Windows, X11 and Wayland is *what is possible*, and that lives here so the UI
//! can say so honestly instead of silently doing nothing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    Yes,
    Limited(&'static str),
    No(&'static str),
}

impl Support {
    pub fn is_usable(self) -> bool {
        !matches!(self, Support::No(_))
    }

    pub fn note(self) -> Option<&'static str> {
        match self {
            Support::Yes => None,
            Support::Limited(n) | Support::No(n) => Some(n),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OverlayCapabilities {
    pub transparency: Support,
    pub always_on_top: Support,
    pub click_through: Support,
    /// Restoring the window's last position.
    pub positioning: Support,
    pub obs_hint: &'static str,
}

static ACTIVE_RENDERER: std::sync::OnceLock<crate::config::RendererChoice> = std::sync::OnceLock::new();

/// Remember which renderer this run started with (set once by `main`).
pub fn set_active_renderer(r: crate::config::RendererChoice) {
    let _ = ACTIVE_RENDERER.set(r);
}

pub fn active_renderer() -> crate::config::RendererChoice {
    ACTIVE_RENDERER.get().copied().unwrap_or_default()
}

pub fn is_wayland() -> bool {
    cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some()
}

pub fn capabilities() -> OverlayCapabilities {
    if cfg!(target_os = "windows") {
        OverlayCapabilities {
            transparency: Support::Yes,
            always_on_top: Support::Yes,
            click_through: Support::Yes,
            positioning: Support::Yes,
            obs_hint: "In OBS add a Window Capture source and pick \"Rustyvtuber Avatar\". If your OBS offers \"Allow Transparency\", tick it. If the background comes through black, switch the avatar background to Green and add a Chroma Key filter.",
        }
    } else if is_wayland() {
        OverlayCapabilities {
            transparency: Support::Limited("Depends on your compositor; most support it."),
            always_on_top: Support::No("Wayland has no standard way for apps to stay on top. Use a window rule in your compositor."),
            click_through: Support::Limited("Works on most compositors."),
            positioning: Support::No("Wayland compositors choose where windows appear. Drag it where you want each time."),
            obs_hint: "In OBS use a PipeWire window capture and pick \"Rustyvtuber Avatar\". Transparency through capture varies, so the Green background with a Chroma Key filter is the dependable option.",
        }
    } else if cfg!(target_os = "linux") {
        OverlayCapabilities {
            transparency: Support::Limited("Needs a compositing window manager (most desktops have one)."),
            always_on_top: Support::Limited("Depends on your window manager."),
            click_through: Support::Yes,
            positioning: Support::Yes,
            obs_hint: "In OBS use Window Capture (Xcomposite) and pick \"Rustyvtuber Avatar\". If transparency doesn't come through, use the Green background with a Chroma Key filter.",
        }
    } else {
        OverlayCapabilities {
            transparency: Support::Limited("Untested on this platform."),
            always_on_top: Support::Limited("Untested on this platform."),
            click_through: Support::Limited("Untested on this platform."),
            positioning: Support::Limited("Untested on this platform."),
            obs_hint: "Use a window capture and, if transparency fails, the Green background with a Chroma Key filter.",
        }
    }
}
