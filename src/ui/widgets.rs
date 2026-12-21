//! Small custom-painted widgets: meter, stage, pills, nav items, sprout mascot.

use egui::epaint::PathShape;
use egui::{
    Color32, Frame, Margin, Painter, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, TextureHandle, Ui, Vec2,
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
        (MINT, Stroke::new(1.5, MINT_DEEP), INK)
    } else {
        (LAVENDER_SOFT, Stroke::new(1.0, BORDER), MUTED)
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
    let base = if selected { LAVENDER } else { LAVENDER_SOFT };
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
        p.rect_filled(Rect::from_min_size(rect.min, vec2(w, height)), r, if talking { MINT_DEEP } else { MINT });
    }
    let x = rect.left() + rect.width() * db_to_meter(threshold_db);
    p.line_segment([pos2(x, rect.top() - 3.0), pos2(x, rect.bottom() + 3.0)], Stroke::new(2.5, LAVENDER_DEEP));
    p.circle_filled(pos2(x, rect.top() - 3.0), 3.5, LAVENDER_DEEP);
}

pub enum Stage<'a> {
    /// `prev` is faded out underneath while `blend` runs from 0 to 1.
    Image { tex: &'a TextureHandle, prev: Option<&'a TextureHandle>, blend: f32, pose: Pose, mirror: bool },
    Placeholder,
}

/// Preview area: soft dotted backdrop, image fitted without stretching.
pub fn avatar_stage(ui: &mut Ui, size: Vec2, content: Stage<'_>, talking: bool) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, radius(18.0), MINT_SOFT);
    let dot = Color32::from_rgba_unmultiplied(46, 148, 115, 40);
    let inner = rect.shrink(14.0);
    let mut y = inner.top();
    while y <= inner.bottom() {
        let mut x = inner.left();
        while x <= inner.right() {
            p.circle_filled(pos2(x, y), 1.4, dot);
            x += 22.0;
        }
        y += 22.0;
    }
    p.rect_stroke(rect, radius(18.0), Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);

    let area = rect.shrink(16.0);
    match content {
        Stage::Image { tex, prev, blend, pose, mirror } => paint_blended(&p, area, tex, prev, blend, pose, mirror),
        Stage::Placeholder => {
            let s = area.width().min(area.height()).min(260.0);
            sprout_icon(&p, area.center(), s, talking);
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

/// Little round sprout mascot. Mouth opens while `talking`.
pub fn sprout_icon(p: &Painter, c: Pos2, size: f32, talking: bool) {
    let u = size / 100.0;
    let leaf = |angle: f32, color: Color32| {
        let dir = vec2(angle.sin(), -angle.cos());
        let mid = c + vec2(0.0, -34.0 * u) + dir * 14.0 * u;
        let (a, b) = (15.0 * u, 7.0 * u);
        let pts: Vec<Pos2> = (0..24)
            .map(|i| {
                let t = i as f32 / 24.0 * std::f32::consts::TAU;
                let (x, y) = (a * t.cos(), b * t.sin());
                let (s, co) = ((angle - std::f32::consts::FRAC_PI_2).sin(), (angle - std::f32::consts::FRAC_PI_2).cos());
                mid + vec2(x * co - y * s, x * s + y * co)
            })
            .collect();
        p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    };
    p.line_segment([c + vec2(0.0, -28.0 * u), c + vec2(0.0, -40.0 * u)], Stroke::new(3.0 * u.max(0.3), MINT_DEEP));
    leaf(-0.9, MINT);
    leaf(0.9, LAVENDER);
    p.circle_filled(c + vec2(0.0, 8.0 * u), 36.0 * u, MINT);
    p.circle_stroke(c + vec2(0.0, 8.0 * u), 36.0 * u, Stroke::new(1.5, MINT_DEEP));
    for dx in [-12.0, 12.0] {
        p.circle_filled(c + vec2(dx * u, 2.0 * u), 3.6 * u, INK);
    }
    p.circle_filled(c + vec2(-20.0 * u, 14.0 * u), 5.0 * u, Color32::from_rgba_unmultiplied(255, 150, 160, 120));
    p.circle_filled(c + vec2(20.0 * u, 14.0 * u), 5.0 * u, Color32::from_rgba_unmultiplied(255, 150, 160, 120));
    if talking {
        p.circle_filled(c + vec2(0.0, 18.0 * u), 5.5 * u, INK);
    } else {
        let pts: Vec<Pos2> = (0..=10)
            .map(|i| {
                let t = i as f32 / 10.0;
                pos2(c.x + (t - 0.5) * 14.0 * u, c.y + 16.0 * u + (t - 0.5).abs().mul_add(-8.0, 2.5) * u * 1.0)
            })
            .collect();
        p.add(Shape::Path(PathShape::line(pts, Stroke::new(2.0 * u.max(0.4), INK))));
    }
}

/// Small checker-free thumbnail of an image on the soft backdrop.
pub fn thumbnail(ui: &mut Ui, tex: Option<&TextureHandle>, side: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, radius(14.0), MINT_SOFT);
    p.rect_stroke(rect, radius(14.0), Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    if let Some(t) = tex {
        let ts = t.resolution_vec2();
        let area = rect.shrink(6.0);
        let s = (area.width() / ts.x).min(area.height() / ts.y);
        p.image(t.id(), Rect::from_center_size(area.center(), ts * s), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        sprout_icon(&p, rect.center(), side * 0.6, false);
    }
}
