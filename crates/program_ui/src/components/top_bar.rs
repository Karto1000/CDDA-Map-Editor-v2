use crate::{colors, UiState, ICON};
use bon::Builder;
use eframe::emath::{Align, Vec2};
use eframe::epaint::Margin;
use egui::{include_image, Button, Color32, Id, Layout, Ui};
use program_core::asset_path;

const TOP_PANEL_HEIGHT: f32 = 36.;

fn render_window_control_buttons(ui: &mut Ui, ui_state: &mut UiState, top_bar_options: &TopBarOptions) {
    if top_bar_options.should_render_close_button {
        ui.scope(|ui| {
            let visuals = ui.visuals_mut();
            visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            visuals.widgets.hovered.weak_bg_fill = colors::LIGHT_DELETE;
            visuals.widgets.active.weak_bg_fill = colors::DELETE;

            let close_button = ui.add(
                Button::image(include_image!(asset_path!("icons/close-small.png")))
                    .min_size(Vec2::new(TOP_PANEL_HEIGHT, TOP_PANEL_HEIGHT)),
            );
            if close_button.clicked() {
                (top_bar_options.on_close_click)(ui_state, ui, top_bar_options);
            }
        });
    }

    if top_bar_options.should_render_maximize_button {
        ui.scope(|ui| {
            let visuals = ui.visuals_mut();
            visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;

            let is_maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
            let window_img = if is_maximized {
                include_image!(asset_path!("icons/windowed-small.png"))
            } else {
                include_image!(asset_path!("icons/maximize-small.png"))
            };

            let window_button = ui
                .add(Button::image(window_img).min_size(Vec2::new(TOP_PANEL_HEIGHT, TOP_PANEL_HEIGHT)));
            if window_button.clicked() {
                ui.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
            };
        });
    }

    if top_bar_options.should_render_minimize_button {
        ui.scope(|ui| {
            let visuals = ui.visuals_mut();
            visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;

            let minimize_button = ui.add(
                Button::image(include_image!(asset_path!("icons/hide-small.png")))
                    .min_size(Vec2::new(TOP_PANEL_HEIGHT, TOP_PANEL_HEIGHT)),
            );

            if minimize_button.clicked() {
                ui.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
        });
    }
}

#[derive(Builder)]
pub struct TopBarOptions {
    #[builder(default = true)]
    should_render_icon: bool,

    #[builder(default = true)]
    should_render_minimize_button: bool,

    #[builder(default = true)]
    should_render_maximize_button: bool,

    #[builder(default = true)]
    should_render_close_button: bool,

    #[builder(default = Box::new(default_on_close_click))]
    on_close_click: Box<dyn Fn(&mut UiState, &mut Ui, &TopBarOptions)>,
}

fn default_on_close_click(_: &mut UiState, ui: &mut Ui, options: &TopBarOptions) {
    ui.send_viewport_cmd(egui::ViewportCommand::Close);
}

pub fn render_top_bar(ui: &mut Ui, title: impl Into<String>, ui_state: &mut UiState, options: TopBarOptions) {
    // We want to hide the title bar on linux when we go fullscreen
    #[cfg(target_os = "linux")]
    {
        let is_full_screen = ui.ctx().input(|i| i.viewport().fullscreen.unwrap_or(false));
        if is_full_screen {
            return;
        }
    }

    let top_bar_frame = egui::Frame::side_top_panel(&ui.style())
        .inner_margin(Margin::ZERO)
        .fill(colors::DARK);

    let title = title.into();

    egui::Panel::top("top_bar")
        .frame(top_bar_frame)
        .exact_size(TOP_PANEL_HEIGHT)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    render_window_control_buttons(ui, ui_state, &options);

                    let title_bar_rect = ui.available_rect_before_wrap();
                    let title_bar_response = ui.interact(
                        title_bar_rect,
                        Id::unique(title.clone() + "_custom_title_bar_drag"),
                        egui::Sense::drag(),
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
                            if options.should_render_icon {
                                egui::Frame::NONE
                                    .inner_margin(Margin::same(4))
                                    .show(ui, |ui| {
                                        ui.add(
                                            egui::Image::from_bytes("bytes://icon", ICON).max_size(
                                                Vec2::new(TOP_PANEL_HEIGHT, TOP_PANEL_HEIGHT),
                                            ),
                                        );
                                    });
                            }

                            let frame = match options.should_render_icon {
                                true => egui::Frame::NONE,
                                false => egui::Frame::NONE.inner_margin(Margin::symmetric(8, 0)),
                            };

                            frame.show(ui, |ui| {
                                ui.heading(title);
                            });
                        },
                    );
                });
            });
        });
}
