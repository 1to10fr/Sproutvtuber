//! All drawing code. Pages read and change `AppState` and nothing else.

pub mod audio_settings;
pub mod avatar_window;
pub mod avatar_editor;
pub mod dashboard;
pub mod expressions;
pub mod hotkeys;
pub mod pages;
pub mod theme;
pub mod widgets;

use egui::{Align, Frame, Layout, Margin, RichText, ScrollArea, Sense, Stroke, Ui, vec2};

use crate::state::{AppState, NoticeLevel, Page};
use theme::*;

/// App icon for window title bars and the taskbar.
pub fn app_icon() -> std::sync::Arc<egui::IconData> {
    static ICON: std::sync::OnceLock<std::sync::Arc<egui::IconData>> = std::sync::OnceLock::new();
    ICON.get_or_init(|| {
        let icon = image::load_from_memory(include_bytes!("../../assets/icons/icon.png")).ok().map(|img| {
            let rgba = img.to_rgba8();
            egui::IconData { width: rgba.width(), height: rgba.height(), rgba: rgba.into_raw() }
        });
        std::sync::Arc::new(icon.unwrap_or_default())
    })
    .clone()
}

pub fn show(ui: &mut Ui, st: &mut AppState) {
    // Opaque backdrop: the window is created transparent (for the floating avatar window's sake).
    ui.painter().rect_filled(ui.max_rect(), egui::CornerRadius::ZERO, BG);
    egui::Panel::left("nav")
        .exact_size(212.0)
        .resizable(false)
        .frame(Frame::new().fill(SIDEBAR).inner_margin(Margin::symmetric(14, 18)))
        .show(ui, |ui| sidebar(ui, st));

    egui::CentralPanel::default()
        .frame(Frame::new().fill(BG).inner_margin(Margin::same(22)))
        .show(ui, |ui| {
            notices(ui, st);
            if st.page == Page::Studio {
                dashboard::show(ui, st);
            } else {
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match st.page {
                    Page::Characters => avatar_editor::show(ui, st),
                    Page::Expressions => expressions::show(ui, st),
                    Page::Audio => audio_settings::show(ui, st),
                    Page::Hotkeys => hotkeys::show(ui, st),
                    Page::Settings => pages::settings(ui, st),
                    Page::Studio => {}
                });
            }
        });
}

fn sidebar(ui: &mut Ui, st: &mut AppState) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
        widgets::logo_mark(ui.painter(), rect.center(), 34.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(RichText::new("Rustyvtuber").strong().size(18.0));
            ui.label(muted("v0.1  ·  PNGTuber"));
        });
    });
    ui.add_space(22.0);

    let dots = [ACCENT_HI, HIGHLIGHT, WARN, ACCENT_HI, HIGHLIGHT, MUTED];
    for (page, dot) in Page::ALL.into_iter().zip(dots) {
        let label = page.label();
        if widgets::nav_item(ui, label, dot, st.page == page).clicked() {
            st.page = page;
        }
    }

    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        let (text, color) = if st.audio.is_running() {
            if st.audio.talking { ("Hearing you", ACCENT_HI) } else { ("Mic listening", HIGHLIGHT) }
        } else {
            ("Mic is off", MUTED)
        };
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 5.0, color);
            ui.label(muted(text));
        });
    });
}

fn notices(ui: &mut Ui, st: &mut AppState) {
    let mut dismiss = None;
    for (i, n) in st.notices.iter().enumerate() {
        let (fill, edge) = match n.level {
            NoticeLevel::Info => (ACCENT_DIM, ACCENT_HI),
            NoticeLevel::Warning => (WARN_SOFT, WARN),
            NoticeLevel::Error => (ERR_SOFT, ERR),
        };
        Frame::new()
            .fill(fill)
            .stroke(Stroke::new(1.0, edge))
            .corner_radius(radius(14.0))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(&n.text).wrap());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("Dismiss").clicked() {
                            dismiss = Some(i);
                        }
                    });
                });
            });
        ui.add_space(8.0);
    }
    if let Some(i) = dismiss {
        st.notices.remove(i);
    }
}
