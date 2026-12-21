//! The floating avatar window (a second OS window) and its options card.

use egui::viewport::{ResizeDirection, ViewportBuilder, ViewportCommand, WindowLevel};
use egui::{Color32, Context, CornerRadius, CursorIcon, Pos2, Rect, RichText, Sense, Ui, ViewportId};

use super::theme::*;
use super::widgets;
use crate::config::AvatarBackground;
use crate::platform::{self, Support};
use crate::state::{AppState, ImageState, Visual};

const EDGE: f32 = 8.0;
const WINDOW_TITLE: &str = "Rustyvtuber Avatar";

fn background_color(bg: AvatarBackground, custom: [u8; 3]) -> Color32 {
    match bg {
        AvatarBackground::Custom => Color32::from_rgb(custom[0], custom[1], custom[2]),
        AvatarBackground::Transparent => Color32::TRANSPARENT,
        AvatarBackground::Black => Color32::BLACK,
        AvatarBackground::Green => Color32::from_rgb(0, 255, 0),
        AvatarBackground::Magenta => Color32::from_rgb(255, 0, 255),
        AvatarBackground::Blue => Color32::from_rgb(0, 0, 255),
    }
}

/// Draw the floating window if it is open. Call once per frame from the root UI.
pub fn show(ctx: &Context, st: &mut AppState) {
    if !st.settings.avatar_window.open {
        return;
    }
    let cfg = st.settings.avatar_window.clone();
    let caps = platform::capabilities();
    let visual = st.visual.clone();

    let mut builder = ViewportBuilder::default()
        .with_title(WINDOW_TITLE)
        .with_icon(super::app_icon())
        .with_inner_size(cfg.size)
        .with_min_inner_size([120.0, 120.0])
        .with_decorations(!cfg.borderless)
        .with_transparent(true)
        .with_mouse_passthrough(cfg.click_through && caps.click_through.is_usable())
        .with_window_level(if cfg.always_on_top && caps.always_on_top.is_usable() {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        });
    if let (Some(p), true) = (cfg.position, caps.positioning.is_usable()) {
        builder = builder.with_position(p);
    }

    ctx.show_viewport_immediate(ViewportId::from_hash_of("rustyvtuber_avatar_window"), builder, |ui, _class| {
        let info = ui.input(|i| i.viewport().clone());
        if info.close_requested() {
            st.settings.avatar_window.open = false;
            st.mark_dirty();
            return;
        }
        remember_geometry(st, &info);

        {
            let rect = ui.max_rect();
            ui.painter().rect_filled(rect, CornerRadius::ZERO, background_color(cfg.background, cfg.custom_color));
            let response = ui.interact(rect, ui.make_persistent_id("avatar_surface"), Sense::click_and_drag());
            draw_avatar(ui, rect, &visual);
            if cfg.borderless && !cfg.click_through {
                move_and_resize(ui, rect);
            }
            response.context_menu(|ui| context_menu(ui, st));
        }
    });
}

fn remember_geometry(st: &mut AppState, info: &egui::ViewportInfo) {
    let w = &mut st.settings.avatar_window;
    let mut changed = false;
    if let Some(inner) = info.inner_rect {
        let size = [inner.width().round(), inner.height().round()];
        if (size[0] - w.size[0]).abs() > 1.0 || (size[1] - w.size[1]).abs() > 1.0 {
            w.size = size;
            changed = true;
        }
    }
    if let Some(outer) = info.outer_rect {
        let pos = [outer.min.x.round(), outer.min.y.round()];
        if w.position.is_none_or(|p| (p[0] - pos[0]).abs() > 1.0 || (p[1] - pos[1]).abs() > 1.0) {
            w.position = Some(pos);
            changed = true;
        }
    }
    if changed {
        st.mark_dirty();
    }
}

fn draw_avatar(ui: &Ui, rect: Rect, visual: &Visual) {
    let painter = ui.painter();
    match &visual.image {
        ImageState::Ready(tex) => widgets::paint_blended(painter, rect, tex, visual.previous.as_ref(), visual.blend, visual.pose, visual.mirror),
        // No image yet: show the mascot so the window is never mysteriously empty.
        _ => widgets::logo_mark(painter, rect.center(), rect.width().min(rect.height()) * 0.8),
    }
}

/// Borderless windows have no title bar, so drag anywhere to move and grab an edge to resize.
fn move_and_resize(ui: &mut Ui, rect: Rect) {
    let Some(p) = ui.input(|i| i.pointer.hover_pos()) else { return };
    if !rect.contains(p) {
        return;
    }
    let dir = edge_direction(rect, p);
    if let Some(d) = dir {
        ui.ctx().set_cursor_icon(cursor_for(d));
    }
    if ui.input(|i| i.pointer.primary_pressed()) {
        let cmd = match dir {
            Some(d) => ViewportCommand::BeginResize(d),
            None => ViewportCommand::StartDrag,
        };
        ui.ctx().send_viewport_cmd(cmd);
    }
}

fn edge_direction(r: Rect, p: Pos2) -> Option<ResizeDirection> {
    use ResizeDirection::*;
    let (l, rt) = (p.x - r.left() < EDGE, r.right() - p.x < EDGE);
    let (t, b) = (p.y - r.top() < EDGE, r.bottom() - p.y < EDGE);
    match (l, rt, t, b) {
        (true, _, true, _) => Some(NorthWest),
        (_, true, true, _) => Some(NorthEast),
        (true, _, _, true) => Some(SouthWest),
        (_, true, _, true) => Some(SouthEast),
        (true, ..) => Some(West),
        (_, true, ..) => Some(East),
        (_, _, true, _) => Some(North),
        (_, _, _, true) => Some(South),
        _ => None,
    }
}

fn cursor_for(d: ResizeDirection) -> CursorIcon {
    use ResizeDirection::*;
    match d {
        North | South => CursorIcon::ResizeVertical,
        East | West => CursorIcon::ResizeHorizontal,
        NorthWest | SouthEast => CursorIcon::ResizeNwSe,
        NorthEast | SouthWest => CursorIcon::ResizeNeSw,
    }
}

fn context_menu(ui: &mut Ui, st: &mut AppState) {
    if ui.button("Hide avatar window").clicked() {
        st.settings.avatar_window.open = false;
        st.mark_dirty();
        ui.close();
    }
    let w = &mut st.settings.avatar_window;
    let mut changed = false;
    changed |= ui.checkbox(&mut w.always_on_top, "Always on top").changed();
    let mut titlebar = !w.borderless;
    if ui.checkbox(&mut titlebar, "Show title bar").changed() {
        w.borderless = !titlebar;
        changed = true;
    }
    if changed {
        st.mark_dirty();
    }
}

/// Full set of window options, shown on the Settings page.
pub fn options_card(ui: &mut Ui, st: &mut AppState) {
    let caps = platform::capabilities();
    card(ui, |ui| {
        card_title(ui, "Avatar window");
        let mut changed = false;
        let w = &mut st.settings.avatar_window;
        changed |= ui.checkbox(&mut w.open, "Show the floating avatar window").changed();
        ui.horizontal(|ui| {
            ui.label("Background");
            for (label, bg) in [
                ("Transparent", AvatarBackground::Transparent),
                ("Black", AvatarBackground::Black),
                ("Green", AvatarBackground::Green),
                ("Magenta", AvatarBackground::Magenta),
                ("Blue", AvatarBackground::Blue),
                ("Custom", AvatarBackground::Custom),
            ] {
                if widgets::chip(ui, label, w.background == bg).clicked() {
                    w.background = bg;
                    changed = true;
                }
            }
        });
        if w.background == AvatarBackground::Custom {
            ui.horizontal(|ui| {
                ui.label("Colour");
                changed |= ui.color_edit_button_srgb(&mut w.custom_color).changed();
            });
        }
        if let Some(n) = caps.transparency.note() {
            ui.label(muted(format!("Transparent: {n}")));
        }
        let mut titlebar = !w.borderless;
        if ui.checkbox(&mut titlebar, "Show title bar (easier to move and resize)").changed() {
            w.borderless = !titlebar;
            changed = true;
        }
        changed |= support_checkbox(ui, &mut w.always_on_top, "Always on top", caps.always_on_top);
        changed |= support_checkbox(ui, &mut w.click_through, "Click-through (mouse passes to windows behind)", caps.click_through);
        if w.click_through {
            ui.label(RichText::new("While click-through is on you can't click the avatar window. Turn it off here, or use the Show/hide hotkey.").color(WARN));
        }
        ui.horizontal(|ui| {
            ui.label("Size");
            changed |= ui.add(egui::DragValue::new(&mut w.size[0]).range(120.0..=4000.0).suffix(" px")).changed();
            ui.label("x");
            changed |= ui.add(egui::DragValue::new(&mut w.size[1]).range(120.0..=4000.0).suffix(" px")).changed();
        });
        ui.label(muted("If the window shows a black background instead of see-through, choose Green here and add a Chroma Key filter in OBS, or try another mode under Graphics."));
        ui.label(muted("Borderless: drag anywhere to move, drag an edge to resize, right-click for a menu."));
        if let Some(n) = caps.positioning.note() {
            ui.label(muted(n));
        }
        ui.separator();
        ui.label(muted("OBS tip (not verified on your setup yet):"));
        ui.label(muted(caps.obs_hint));
        if changed {
            st.mark_dirty();
        }
    });
}

fn support_checkbox(ui: &mut Ui, value: &mut bool, label: &str, support: Support) -> bool {
    let changed = ui.add_enabled(support.is_usable(), egui::Checkbox::new(value, label)).changed();
    if let Some(n) = support.note() {
        ui.label(muted(n));
    }
    changed
}
