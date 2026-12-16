use egui::{Color32, RawInput, Ui};
use program_core::app_data::AppData;

pub enum AppColor {
    Light,
    LightBlue,
    DarkestBlue,
    Delete,
    LightDelete,
    Lightest,
    Disabled,
    Darker,
    Dark,
    DarkBlue,
    Selected,
    AccentHi,
    Grid,
    Text,
    TextDim,
}

pub mod dark {
    use super::AppColor;
    use egui::Color32;

    pub const LIGHT: Color32 = Color32::from_rgb(0x28, 0x28, 0x28);
    pub const LIGHT_BLUE: Color32 = Color32::from_rgb(0x32, 0x55, 0x8A);
    pub const DARKEST_BLUE: Color32 = Color32::from_rgb(0x1E, 0x29, 0x42);
    pub const DELETE: Color32 = Color32::from_rgb(0xCA, 0x33, 0x36);
    pub const LIGHT_DELETE: Color32 = Color32::from_rgb(0xED, 0x4E, 0x51);
    pub const LIGHTEST: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
    pub const DISABLED: Color32 = Color32::from_rgb(0x86, 0x85, 0x85);
    pub const DARKER: Color32 = Color32::from_rgb(0x0F, 0x0F, 0x0F);
    pub const DARK: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
    pub const DARK_BLUE: Color32 = Color32::from_rgb(0x23, 0x41, 0x6E);
    pub const SELECTED: Color32 = Color32::from_rgb(0x3B, 0x8B, 0xF3);
    pub const ACCENT_HI: Color32 = Color32::from_rgb(0x3B, 0xBE, 0xFC);
    pub const GRID: Color32 = Color32::from_rgb(0x28, 0x28, 0x28);
    pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xE6, 0xE6);
    pub const TEXT_DIM: Color32 = Color32::from_rgb(0x67, 0x67, 0x67);

    pub fn get_color_from_app_color(app_color: AppColor) -> Color32 {
        match app_color {
            AppColor::Light => LIGHT,
            AppColor::LightBlue => LIGHT_BLUE,
            AppColor::DarkestBlue => DARKEST_BLUE,
            AppColor::Delete => DELETE,
            AppColor::LightDelete => LIGHT_DELETE,
            AppColor::Lightest => LIGHTEST,
            AppColor::Disabled => DISABLED,
            AppColor::Darker => DARKER,
            AppColor::Dark => DARK,
            AppColor::DarkBlue => DARK_BLUE,
            AppColor::Selected => SELECTED,
            AppColor::AccentHi => ACCENT_HI,
            AppColor::Grid => GRID,
            AppColor::Text => TEXT,
            AppColor::TextDim => TEXT_DIM,
        }
    }
}

pub mod light {
    use super::AppColor;
    use egui::Color32;

    pub const LIGHT: Color32 = Color32::from_rgb(0x79, 0x79, 0x79);
    pub const DARK: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
    pub const DARKER: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
    pub const LIGHT_BLUE: Color32 = Color32::from_rgb(0x8b, 0xb6, 0xcc);
    pub const DARK_BLUE: Color32 = Color32::from_rgb(0xEA, 0xEA, 0xEA);
    pub const DARKEST_BLUE: Color32 = Color32::from_rgb(0x26, 0x80, 0xEB);
    pub const SELECTED: Color32 = Color32::from_rgb(0x4e, 0x8d, 0xe7);
    pub const DELETE: Color32 = Color32::from_rgb(0xE7, 0x4C, 0x3C);
    pub const LIGHT_DELETE: Color32 = Color32::from_rgb(0xF2, 0x8D, 0x8D);
    pub const LIGHTEST: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
    pub const DISABLED: Color32 = Color32::from_rgb(0xB3, 0xB3, 0xB3);
    pub const ACCENT_HI: Color32 = Color32::from_rgb(0x3B, 0xBE, 0xFC);
    pub const GRID: Color32 = Color32::from_rgb(0x28, 0x28, 0x28);
    pub const TEXT: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
    pub const TEXT_DIM: Color32 = Color32::from_rgb(0x67, 0x67, 0x67);

    pub fn get_color_from_app_color(app_color: AppColor) -> Color32 {
        match app_color {
            AppColor::Light => LIGHT,
            AppColor::LightBlue => LIGHT_BLUE,
            AppColor::DarkestBlue => DARKEST_BLUE,
            AppColor::Delete => DELETE,
            AppColor::LightDelete => LIGHT_DELETE,
            AppColor::Lightest => LIGHTEST,
            AppColor::Disabled => DISABLED,
            AppColor::Darker => DARKER,
            AppColor::Dark => DARK,
            AppColor::DarkBlue => DARK_BLUE,
            AppColor::Selected => SELECTED,
            AppColor::AccentHi => ACCENT_HI,
            AppColor::Grid => GRID,
            AppColor::Text => TEXT,
            AppColor::TextDim => TEXT_DIM,
        }
    }
}

pub trait GetAppColor {
    fn get_color(&self, color: AppColor) -> Color32;
}

impl GetAppColor for Ui {
    fn get_color(&self, color: AppColor) -> Color32 {
        match self.ctx().theme() {
            egui::Theme::Dark => dark::get_color_from_app_color(color),
            egui::Theme::Light => light::get_color_from_app_color(color),
        }
    }
}
