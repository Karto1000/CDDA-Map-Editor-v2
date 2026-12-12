use crate::{ICON, PROGRAM_NAME, colors};
use eframe::Frame;
use eframe::emath::{Align, Vec2};
use eframe::epaint::Margin;
use egui::{Button, CursorIcon, Id, Layout, Ui, include_image};
use program_core::app_data::AppData;
use program_core::asset_path;

fn render_window_control_buttons(ui: &mut Ui) {
    let close_button = ui.add(
        Button::image(include_image!(asset_path!("icons/close-small.png")))
            .min_size(Vec2::new(32., 32.)),
    );
    if close_button.clicked() {
        ui.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    let window_button = ui.add(
        Button::image(include_image!(asset_path!("icons/windowed-small.png")))
            .min_size(Vec2::new(32., 32.)),
    );
    if window_button.clicked() {
        let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
    };

    let minimize_button = ui.add(
        Button::image(include_image!(asset_path!("icons/hide-small.png")))
            .min_size(Vec2::new(32., 32.)),
    );
    if minimize_button.clicked() {
        ui.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }
}

fn render_top_bar(editor_app: &mut AppData, ui: &mut Ui, frame: &mut Frame) {
    let top_bar_frame = egui::Frame::side_top_panel(&ui.style())
        .inner_margin(Margin::ZERO)
        .fill(colors::DARK);

    egui::Panel::top("top_bar")
        .frame(top_bar_frame)
        .exact_size(32.)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    render_window_control_buttons(ui);

                    let title_bar_rect = ui.available_rect_before_wrap();
                    let title_bar_response = ui.interact(
                        title_bar_rect,
                        Id::new("custom_title_bar_drag"),
                        egui::Sense::click_and_drag(),
                    );

                    if title_bar_response.drag_started_by(egui::PointerButton::Primary) {
                        ui.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }

                    if title_bar_response.double_clicked() {
                        let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                        ui.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                    }

                    ui.allocate_ui_with_layout(
                        ui.available_size(),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            egui::Frame::NONE
                                .inner_margin(Margin::same(4))
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Image::from_bytes("bytes://icon", ICON)
                                            .max_size(Vec2::new(32., 32.)),
                                    );
                                });

                            ui.heading(PROGRAM_NAME);
                        },
                    );
                });
            });
        });
}

pub fn ui_delegate(editor_app: &mut AppData, ui: &mut Ui, frame: &mut Frame) {
    render_top_bar(editor_app, ui, frame);

    egui::CentralPanel::default().show(ui, |ui| {
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            egui::warn_if_debug_build(ui);
        });
    });
}
