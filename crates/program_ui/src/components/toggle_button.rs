use crate::{
    TRANSPARENT_SPACER_IMAGE,
    colors::{self, AppColor, GetAppColor},
};
use egui::{Button, Rect, Stroke, StrokeKind, Ui, WidgetText, include_image};
use program_core::asset_path;

pub fn add_toggle_button(
    ui: &mut Ui,
    name: impl Into<WidgetText>,
    tooltip: impl Into<WidgetText>,
    active: &mut bool,
) {
    let response = ui
        .add(Button::image_and_text(TRANSPARENT_SPACER_IMAGE, name))
        .on_hover_text(tooltip);

    if response.clicked() {
        *active = !*active;
    }

    const CHECKBOX_SIZE: f32 = 12.;
    let rect_pos = response.rect.left_center() - egui::vec2(-2., CHECKBOX_SIZE / 2.);

    if *active {
        ui.painter().rect_filled(
            Rect::from_min_size(rect_pos, egui::Vec2::splat(CHECKBOX_SIZE)),
            0.0,
            ui.get_color(AppColor::Selected),
        );
    }

    let stroke_color = match *active {
        true => ui.get_color(AppColor::DarkestBlue),
        false => ui.get_color(AppColor::Light),
    };

    ui.painter().rect_stroke(
        Rect::from_min_size(rect_pos, egui::Vec2::splat(CHECKBOX_SIZE)),
        0.0,
        Stroke::new(1., stroke_color),
        StrokeKind::Inside,
    );
}
