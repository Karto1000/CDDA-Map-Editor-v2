use crate::components::{menu_bar, top_bar};
use eframe::Frame;
use eframe::emath::Align;
use egui::{emath, Layout, Ui};
use egui_toast::Toasts;
use program_core::app_data::AppData;

pub fn ui_delegate(editor_app: &mut AppData, ui: &mut Ui, frame: &mut Frame) {
    let mut toasts = Toasts::new()
        .anchor(emath::align::Align2::RIGHT_TOP, [0.0, 75.0])
        .order(egui::layers::Order::Tooltip);

    top_bar::render_top_bar(editor_app, ui, frame);
    menu_bar::render_menu_bar(editor_app, ui, &mut toasts);

    egui::CentralPanel::default().show(ui, |ui| {
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            egui::warn_if_debug_build(ui);
        });
    });

    toasts.show(ui);
}
