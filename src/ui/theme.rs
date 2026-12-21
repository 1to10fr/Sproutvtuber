//! Mint + lavender + cream look.

use egui::epaint::Shadow;
use egui::{Color32, Context, CornerRadius, FontId, Frame, Margin, RichText, Stroke, TextStyle, Ui};

pub const CREAM: Color32 = Color32::from_rgb(0xFF, 0xF8, 0xEC);
pub const CARD: Color32 = Color32::from_rgb(0xFF, 0xFD, 0xF9);
pub const SIDEBAR: Color32 = Color32::from_rgb(0xF1, 0xEB, 0xFB);
pub const MINT: Color32 = Color32::from_rgb(0x9F, 0xE0, 0xC6);
pub const MINT_DEEP: Color32 = Color32::from_rgb(0x2E, 0x94, 0x73);
pub const MINT_SOFT: Color32 = Color32::from_rgb(0xE3, 0xF6, 0xEE);
pub const LAVENDER: Color32 = Color32::from_rgb(0xD9, 0xCC, 0xF5);
pub const LAVENDER_DEEP: Color32 = Color32::from_rgb(0x7E, 0x62, 0xCC);
pub const LAVENDER_SOFT: Color32 = Color32::from_rgb(0xEF, 0xE8, 0xFB);
pub const PEACH_SOFT: Color32 = Color32::from_rgb(0xFF, 0xEB, 0xDF);
pub const PEACH_DEEP: Color32 = Color32::from_rgb(0xD9, 0x72, 0x4A);
pub const ROSE_SOFT: Color32 = Color32::from_rgb(0xFC, 0xE4, 0xE8);
pub const ROSE_DEEP: Color32 = Color32::from_rgb(0xC9, 0x4A, 0x66);
pub const INK: Color32 = Color32::from_rgb(0x3A, 0x33, 0x51);
pub const MUTED: Color32 = Color32::from_rgb(0x7E, 0x77, 0x95);
pub const BORDER: Color32 = Color32::from_rgb(0xE6, 0xDD, 0xF1);
pub const TRACK: Color32 = Color32::from_rgb(0xEC, 0xE6, 0xF5);

pub fn radius(r: f32) -> CornerRadius {
    CornerRadius::same(r.clamp(0.0, 255.0) as u8)
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(MUTED).size(13.0)
}

pub fn apply(ctx: &Context) {
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|style| {
        let v = &mut style.visuals;
        v.panel_fill = CREAM;
        v.window_fill = CARD;
        v.extreme_bg_color = Color32::WHITE;
        v.faint_bg_color = LAVENDER_SOFT;
        v.override_text_color = Some(INK);
        v.selection.bg_fill = LAVENDER;
        v.selection.stroke = Stroke::new(1.0, LAVENDER_DEEP);
        v.window_corner_radius = radius(18.0);
        v.menu_corner_radius = radius(12.0);
        v.window_stroke = Stroke::new(1.0, BORDER);
        let r = radius(12.0);
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = r;
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.inactive.bg_fill = LAVENDER_SOFT;
        v.widgets.inactive.weak_bg_fill = LAVENDER_SOFT;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.hovered.bg_fill = LAVENDER;
        v.widgets.hovered.weak_bg_fill = LAVENDER;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, LAVENDER_DEEP);
        v.widgets.active.bg_fill = LAVENDER;
        v.widgets.active.weak_bg_fill = LAVENDER;
        v.widgets.active.bg_stroke = Stroke::new(1.0, LAVENDER_DEEP);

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

/// A rounded, softly shadowed panel. Fills the width it is given.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_with_rect(ui, add).0
}

/// Like [`card`], also returning the screen rectangle the card occupies.
pub fn card_with_rect<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> (R, egui::Rect) {
    const MARGIN: i8 = 16;
    let width = ui.available_width();
    let out = Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(radius(20.0))
        .inner_margin(Margin::same(MARGIN))
        .shadow(Shadow { offset: [0, 3], blur: 14, spread: 0, color: Color32::from_rgba_unmultiplied(110, 90, 160, 22) })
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
    egui::Button::new(RichText::new(text.to_owned()).strong().color(INK))
        .fill(MINT)
        .stroke(Stroke::new(1.0, MINT_DEEP))
        .corner_radius(radius(14.0))
}
