//! Black and orange look.

use egui::epaint::Shadow;
use egui::{Color32, Context, CornerRadius, FontId, Frame, Margin, RichText, Stroke, TextStyle, Ui};

pub const BG: Color32 = Color32::from_rgb(0x0D, 0x0E, 0x12);
pub const SURFACE: Color32 = Color32::from_rgb(0x16, 0x18, 0x1F);
pub const SIDEBAR: Color32 = Color32::from_rgb(0x10, 0x11, 0x16);
pub const ACCENT: Color32 = Color32::from_rgb(0xF2, 0x6A, 0x1B);
pub const ACCENT_HI: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x3D);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(0x2A, 0x1A, 0x10);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x1A, 0x0D, 0x05);
pub const RAISED: Color32 = Color32::from_rgb(0x2A, 0x2E, 0x38);
pub const HIGHLIGHT: Color32 = Color32::from_rgb(0xFF, 0xA4, 0x5E);
pub const SUNKEN: Color32 = Color32::from_rgb(0x1D, 0x20, 0x27);
pub const WARN_SOFT: Color32 = Color32::from_rgb(0x33, 0x26, 0x0F);
pub const WARN: Color32 = Color32::from_rgb(0xFF, 0xB4, 0x54);
pub const ERR_SOFT: Color32 = Color32::from_rgb(0x33, 0x15, 0x19);
pub const ERR: Color32 = Color32::from_rgb(0xFF, 0x6B, 0x7A);
pub const INK: Color32 = Color32::from_rgb(0xEC, 0xE6, 0xE0);
pub const MUTED: Color32 = Color32::from_rgb(0x8B, 0x91, 0xA0);
pub const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2E, 0x38);
pub const TRACK: Color32 = Color32::from_rgb(0x23, 0x26, 0x2E);

pub fn radius(r: f32) -> CornerRadius {
    CornerRadius::same(r.clamp(0.0, 255.0) as u8)
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(MUTED).size(13.0)
}

pub fn apply(ctx: &Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        let v = &mut style.visuals;
        v.dark_mode = true;
        v.panel_fill = BG;
        v.window_fill = SURFACE;
        v.extreme_bg_color = Color32::from_rgb(0x0A, 0x0B, 0x0F);
        v.faint_bg_color = SUNKEN;
        v.selection.bg_fill = ACCENT_DIM;
        v.selection.stroke = Stroke::new(1.0, ACCENT_HI);
        v.hyperlink_color = ACCENT_HI;
        v.window_corner_radius = radius(16.0);
        v.menu_corner_radius = radius(10.0);
        v.window_stroke = Stroke::new(1.0, BORDER);
        v.window_shadow = Shadow::NONE;
        v.popup_shadow = Shadow::NONE;
        let r = radius(10.0);
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = r;
        }
        v.widgets.noninteractive.bg_fill = SURFACE;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
        v.widgets.inactive.bg_fill = SUNKEN;
        v.widgets.inactive.weak_bg_fill = SUNKEN;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, INK);
        v.widgets.hovered.bg_fill = RAISED;
        v.widgets.hovered.weak_bg_fill = RAISED;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        v.widgets.hovered.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        v.widgets.active.bg_fill = ACCENT_DIM;
        v.widgets.active.weak_bg_fill = ACCENT_DIM;
        v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT_HI);
        v.widgets.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        v.widgets.open.bg_fill = RAISED;
        v.widgets.open.weak_bg_fill = RAISED;

        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 7.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.slider_width = 220.0;
        style.text_styles.insert(TextStyle::Heading, FontId::proportional(26.0));
        style.text_styles.insert(TextStyle::Body, FontId::proportional(15.0));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(15.0));
        style.text_styles.insert(TextStyle::Small, FontId::proportional(12.5));
    });
}

/// A rounded panel. Flat (no blurred shadow) because shadows are costly to redraw on slow PCs.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_with_rect(ui, add).0
}

/// Like [`card`], also returning the screen rectangle the card occupies.
pub fn card_with_rect<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> (R, egui::Rect) {
    const MARGIN: i8 = 16;
    let width = ui.available_width();
    let out = Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(radius(16.0))
        .inner_margin(Margin::same(MARGIN))
        .show(ui, |ui| {
            ui.set_width(width - 2.0 * f32::from(MARGIN) - 2.0);
            add(ui)
        });
    (out.inner, out.response.rect)
}

pub fn card_title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).strong().size(17.0));
}

pub fn page_title(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).heading().strong());
    ui.label(muted(subtitle));
    ui.add_space(8.0);
}

/// The main call-to-action button style.
pub fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_owned()).strong().color(ON_ACCENT))
        .fill(ACCENT)
        .stroke(Stroke::new(1.0, ACCENT_HI))
        .corner_radius(radius(12.0))
}
