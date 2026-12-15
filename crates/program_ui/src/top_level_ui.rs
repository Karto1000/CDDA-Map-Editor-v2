use crate::components::{menu_bar, top_bar};
use crate::world_render;
use eframe::Frame;
use eframe::emath::Align;
use egui::{Id, Layout, Ui, emath};
use egui_toast::Toasts;
use program_core::app_data::AppData;

pub fn ui_delegate(editor_app: &mut AppData, ui: &mut Ui, frame: &mut Frame) {
    let mut toasts = Toasts::new()
        .anchor(emath::align::Align2::RIGHT_TOP, [0.0, 75.0])
        .order(egui::layers::Order::Tooltip);

    top_bar::render_top_bar(editor_app, ui, frame);
    menu_bar::render_menu_bar(editor_app, ui, &mut toasts);

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                world_render::render_world(ui);

                #[cfg(debug_assertions)]
                egui::Area::new(Id::unique("debug_build_warning"))
                    .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(10.0, -10.0))
                    .interactable(false)
                    .show(ui.ctx(), |ui| {
                        egui::warn_if_debug_build(ui);
                    });
            });
        });

    toasts.show(ui);
}
