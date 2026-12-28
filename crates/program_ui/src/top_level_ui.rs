use crate::components::top_bar::TopBarOptions;
use crate::components::{menu_bar, top_bar};
use crate::{EditorApp, PROGRAM_NAME, viewports, world_render};
use eframe::Frame;
use eframe::emath::Align;
use egui::{Id, Layout, Ui, emath};
use egui_toast::{Toast, ToastKind, ToastOptions, Toasts};

fn display_errors(editor_app: &mut EditorApp, toasts: &mut Toasts) {
    while let Some(e) = editor_app.error_queue.pop_front() {
        toasts.add(
            Toast::new()
                .kind(ToastKind::Error)
                .options(ToastOptions::default().duration_in_seconds(2.))
                .text(e.to_string()),
        );
    }
}

pub fn ui_delegate(editor_app: &mut EditorApp, ui: &mut Ui, frame: &mut Frame) {
    let mut toasts = Toasts::new()
        .anchor(emath::align::Align2::RIGHT_TOP, [0.0, 75.0])
        .order(egui::layers::Order::Tooltip);

    display_errors(editor_app, &mut toasts);
    top_bar::render_top_bar(
        ui,
        PROGRAM_NAME,
        editor_app,
        TopBarOptions::builder().build(),
    );
    menu_bar::render_menu_bar(&mut editor_app.app_data, ui, &mut toasts);

    if editor_app.app_data.saved_data.should_show_welcome_window {
        viewports::welcome::show_welcome_window(editor_app, ui, frame);
    }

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
