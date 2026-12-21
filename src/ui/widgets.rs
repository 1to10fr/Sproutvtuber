//! Small custom-painted widgets: meter, stage, pills, nav items, sprout mascot.

use egui::{
    Color32, Frame, Margin, Painter, Pos2, Rect, Response, RichText, Sense, Stroke, TextureHandle, Ui, Vec2,
    pos2, vec2,
};

use super::theme::*;
use crate::audio::detector::db_to_meter;
use crate::avatar::animation::Pose;

pub fn pill(ui: &mut Ui, text: &str, fill: Color32, fg: Color32) -> Response {
    Frame::new()
        .fill(fill)
        .corner_radius(radius(20.0))
        .inner_margin(Margin::symmetric(11, 4))
        .show(ui, |ui| ui.label(RichText::new(text).color(fg).size(13.0).strong()))
        .response
}

/// Selectable rounded chip.
pub fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let (fill, stroke, color) = if selected {
        (ACCENT, Stroke::new(1.5, ACCENT_HI), ON_ACCENT)
    } else {
        (SUNKEN, Stroke::new(1.0, BORDER), MUTED)
    };
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(color))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(radius(16.0)),
    )
}

pub fn nav_item(ui: &mut Ui, label: &str, dot: Color32, selected: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id, selected || resp.hovered(), 0.12);
    let base = if selected { RAISED } else { SUNKEN };
    let fill = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (t * 255.0) as u8);
    ui.painter().rect_filled(rect, radius(13.0), fill);
    ui.painter().circle_filled(pos2(rect.left() + 18.0, rect.center().y), 5.0, dot);
    ui.painter().text(
        pos2(rect.left() + 34.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(15.0),
        if selected { INK } else { MUTED },
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Horizontal level meter with a lavender threshold marker.
pub fn level_meter(ui: &mut Ui, level_db: f32, threshold_db: f32, talking: bool, height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let p = ui.painter();
    let r = radius(height / 2.0);
    p.rect_filled(rect, r, TRACK);
    let frac = db_to_meter(level_db);
    if frac > 0.01 {
        let w = (rect.width() * frac).max(height);
        p.rect_filled(Rect::from_min_size(rect.min, vec2(w, height)), r, if talking { ACCENT_HI } else { ACCENT });
    }
    let x = rect.left() + rect.width() * db_to_meter(threshold_db);
    p.line_segment([pos2(x, rect.top() - 3.0), pos2(x, rect.bottom() + 3.0)], Stroke::new(2.5, HIGHLIGHT));
    p.circle_filled(pos2(x, rect.top() - 3.0), 3.5, HIGHLIGHT);
}

pub enum Stage<'a> {
    /// `prev` is faded out underneath while `blend` runs from 0 to 1.
    Image { tex: &'a TextureHandle, prev: Option<&'a TextureHandle>, blend: f32, pose: Pose, mirror: bool },
    Placeholder,
}

/// Preview area: soft dotted backdrop, image fitted without stretching.
pub fn avatar_stage(ui: &mut Ui, size: Vec2, content: Stage<'_>) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, radius(18.0), SUNKEN);
    p.rect_stroke(rect, radius(18.0), Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);

    let area = rect.shrink(16.0);
    match content {
        Stage::Image { tex, prev, blend, pose, mirror } => paint_blended(&p, area, tex, prev, blend, pose, mirror),
        Stage::Placeholder => {
            let s = area.width().min(area.height()).min(260.0);
            logo_mark(&p, area.center(), s);
        }
    }
}

/// Draw `tex` fitted into `area`, cross-fading over `prev` if there is one.
pub fn paint_blended(p: &Painter, area: Rect, tex: &TextureHandle, prev: Option<&TextureHandle>, blend: f32, pose: Pose, mirror: bool) {
    let uv = if mirror { Rect::from_min_max(pos2(1.0, 0.0), pos2(0.0, 1.0)) } else { Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)) };
    let usable = Rect::from_min_max(pos2(area.left(), area.top() + area.height() * pose.headroom), area.max);
    let fit = |t: &TextureHandle| {
        let ts = t.resolution_vec2();
        let r = Rect::from_center_size(usable.center(), ts * (usable.width() / ts.x).min(usable.height() / ts.y));
        // Scale around the bottom-centre so breathing looks like the body rising, then shift for the bounce.
        let anchor = pos2(r.center().x, r.bottom());
        let tf = |q: Pos2| anchor + (q - anchor) * pose.scale + vec2(0.0, pose.dy * area.height());
        Rect::from_min_max(tf(r.min), tf(r.max))
    };
    if let Some(old) = prev {
        p.image(old.id(), fit(old), uv, Color32::WHITE);
    }
    let alpha = if prev.is_some() { (blend.clamp(0.0, 1.0) * 255.0) as u8 } else { 255 };
    p.image(tex.id(), fit(tex), uv, Color32::from_white_alpha(alpha));
}

static LOGO: std::sync::OnceLock<TextureHandle> = std::sync::OnceLock::new();

/// Load the app logo as a texture once. Cheap to call every frame.
pub fn init_logo(ctx: &egui::Context) {
    LOGO.get_or_init(|| {
        let img = image::load_from_memory(include_bytes!("../../assets/icons/logo.png"))
            .map(|i| i.to_rgba8())
            .unwrap_or_else(|_| image::RgbaImage::new(1, 1));
        let size = [img.width() as usize, img.height() as usize];
        ctx.load_texture("rustyvtuber-logo", egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()), egui::TextureOptions::LINEAR)
    });
}

/// Draw the logo centred in a square of `size`. Used wherever there is no avatar image yet.
pub fn logo_mark(p: &Painter, c: Pos2, size: f32) {
    if let Some(tex) = LOGO.get() {
        p.image(tex.id(), Rect::from_center_size(c, vec2(size, size)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
}

/// Small checker-free thumbnail of an image on the soft backdrop.
pub fn thumbnail(ui: &mut Ui, tex: Option<&TextureHandle>, side: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, radius(14.0), SUNKEN);
    p.rect_stroke(rect, radius(14.0), Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    if let Some(t) = tex {
        let ts = t.resolution_vec2();
        let area = rect.shrink(6.0);
        let s = (area.width() / ts.x).min(area.height() / ts.y);
        p.image(t.id(), Rect::from_center_size(area.center(), ts * s), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        logo_mark(&p, rect.center(), side * 0.7);
    }
}
