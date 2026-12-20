//! All drawing code. Pages read and change `AppState` and nothing else.

pub mod audio_settings;
pub mod avatar_editor;
pub mod dashboard;
pub mod expressions;
pub mod pages;
pub mod theme;
pub mod widgets;

use egui::{Align, Frame, Layout, Margin, RichText, ScrollArea, Sense, Stroke, Ui, vec2};

use crate::state::{AppState, NoticeLevel, Page};
use theme::*;

pub fn show(ui: &mut Ui, st: &mut AppState) {
    egui::Panel::left("nav")
        .exact_size(212.0)
        .resizable(false)
        .frame(Frame::new().fill(SIDEBAR).inner_margin(Margin::symmetric(14, 18)))
        .show(ui, |ui| sidebar(ui, st));

    egui::CentralPanel::default()
        .frame(Frame::new().fill(CREAM).inner_margin(Margin::same(22)))
        .show(ui, |ui| {
            notices(ui, st);
            if st.page == Page::Studio {
                dashboard::show(ui, st);
            } else {
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match st.page {
                    Page::Characters => avatar_editor::show(ui, st),
                    Page::Expressions => expressions::show(ui, st),
                    Page::Audio => audio_settings::show(ui, st),
                    Page::Hotkeys => pages::hotkeys(ui),
                    Page::Settings => pages::settings(ui, st),
                    Page::Studio => {}
                });
            }
        });
}

fn sidebar(ui: &mut Ui, st: &mut AppState) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
        widgets::sprout_icon(ui.painter(), rect.center(), 34.0, false);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(RichText::new("SproutTuber").strong().size(18.0));
            ui.label(muted("v0.1  ·  PNGTuber"));
        });
    });
    ui.add_space(22.0);

    let dots = [MINT_DEEP, LAVENDER_DEEP, PEACH_DEEP, MINT_DEEP, LAVENDER_DEEP, MUTED];
    for (page, dot) in Page::ALL.into_iter().zip(dots) {
        let label = if page == Page::Hotkeys { "Hotkeys  (soon)" } else { page.label() };
        if widgets::nav_item(ui, label, dot, st.page == page).clicked() {
            st.page = page;
        }
    }

    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        let (text, color) = if st.audio.is_running() {
            if st.audio.talking { ("Hearing you", MINT_DEEP) } else { ("Mic listening", LAVENDER_DEEP) }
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
            NoticeLevel::Info => (MINT_SOFT, MINT_DEEP),
            NoticeLevel::Warning => (PEACH_SOFT, PEACH_DEEP),
            NoticeLevel::Error => (ROSE_SOFT, ROSE_DEEP),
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
