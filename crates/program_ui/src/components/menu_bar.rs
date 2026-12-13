use crate::colors::DARK_BLUE;
use crate::{colors, show_not_implemented_toast};
use eframe::emath::Align;
use eframe::epaint::Margin;
use egui::menu::{MenuButton, SubMenuButton};
use egui::{Button, Image, Layout, OpenUrl, Ui, include_image};
use egui_i18n::tr;
use egui_toast::Toasts;
use program_core::app_data::AppData;
use program_core::asset_path;

const MENU_BAR_HEIGHT: f32 = 24.;
const MENU_BUTTON_SIZE: egui::Vec2 = egui::vec2(30., MENU_BAR_HEIGHT);
const EDITOR_GITHUB_URL: &'static str = "https://github.com/Karto1000/CDDA-Map-Editor-v2";
const CDDA_GITHUB_URL: &'static str = "https://github.com/CleverRaven/Cataclysm-DDA";

fn add_menu_button<R>(ui: &mut Ui, name: impl Into<String>, content: impl FnOnce(&mut Ui) -> R) {
    let button = Button::new(name.into()).min_size(MENU_BUTTON_SIZE);
    MenuButton::from_button(button).ui(ui, |ui| {
        ui.set_min_width(215.);
        content(ui)
    });
}

fn add_blue_separator(ui: &mut Ui) {
    ui.scope(|ui| {
        ui.visuals_mut().widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, DARK_BLUE);
        ui.separator();
    });
}

fn add_sub_menu_button(
    ui: &mut Ui,
    name: impl Into<String>,
    content: impl FnOnce(&mut Ui) -> () + 'static,
) {
    let arrow_icon = Image::new(include_image!(asset_path!("icons/chevron-right-small.png")))
        .fit_to_exact_size(egui::vec2(8.0, 8.0));
    let open_recent_button = Button::new(name.into()).right_text(arrow_icon);

    SubMenuButton::from_button(open_recent_button).ui(ui, content);
}

pub fn render_menu_bar(editor_app: &mut AppData, ui: &mut Ui, toasts: &mut Toasts) {
    let menu_bar_frame = egui::Frame::side_top_panel(&ui.style())
        .inner_margin(Margin::symmetric(4, 0))
        .fill(colors::DARKER);

    egui::Panel::top("menu_bar")
        .exact_size(MENU_BAR_HEIGHT)
        .frame(menu_bar_frame)
        .show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    add_menu_button(ui, tr!("menu.file.name"), |ui| {
                        // TODO: Use a shortcuts map here instead of hardcoding everything
                        let new_button =
                            Button::new(tr!("menu.file.new.name")).shortcut_text("Ctrl+n");
                        if ui
                            .add(new_button)
                            .on_hover_text(tr!("menu.file.new.tooltip"))
                            .clicked()
                        {
                            show_not_implemented_toast(toasts);
                        }

                        let open_button =
                            Button::new(tr!("menu.file.open.name")).shortcut_text("Ctrl+o");
                        if ui
                            .add(open_button)
                            .on_hover_text(tr!("menu.file.open.tooltip"))
                            .clicked()
                        {
                            show_not_implemented_toast(toasts);
                        }

                        add_sub_menu_button(ui, tr!("menu.file.open_recent.name"), |ui| {
                            ui.button(tr!("menu.file.open_recent.name"));
                        });

                        add_blue_separator(ui);

                        let save_button =
                            Button::new(tr!("menu.file.save.name")).shortcut_text("Ctrl+s");
                        if ui
                            .add(save_button)
                            .on_hover_text(tr!("menu.file.save.tooltip"))
                            .clicked()
                        {
                            show_not_implemented_toast(toasts);
                        }

                        let close_button =
                            Button::new(tr!("menu.file.close.name")).shortcut_text("Ctrl+w");
                        if ui
                            .add(close_button)
                            .on_hover_text(tr!("menu.file.close.tooltip"))
                            .clicked()
                        {
                            show_not_implemented_toast(toasts);
                        }

                        let close_all_button = Button::new(tr!("menu.file.close_all.name"))
                            .shortcut_text("Ctrl+Shift+w");
                        if ui
                            .add(close_all_button)
                            .on_hover_text(tr!("menu.file.close_all.tooltip"))
                            .clicked()
                        {
                            show_not_implemented_toast(toasts);
                        }

                        add_blue_separator(ui);

                        let import_button =
                            Button::new(tr!("menu.file.import.name")).shortcut_text("Ctrl+i");
                        if ui
                            .add(import_button)
                            .on_hover_text(tr!("menu.file.import.tooltip"))
                            .clicked()
                        {
                            show_not_implemented_toast(toasts);
                        }

                        let export_button =
                            Button::new(tr!("menu.file.export.name")).shortcut_text("Ctrl+e");
                        if ui
                            .add(export_button)
                            .on_hover_text(tr!("menu.file.export.tooltip"))
                            .clicked()
                        {
                            show_not_implemented_toast(toasts);
                        }

                        add_blue_separator(ui);

                        let exit_button = Button::new(tr!("menu.file.exit.name"));
                        if ui
                            .add(exit_button)
                            .on_hover_text(tr!("menu.file.exit.tooltip"))
                            .clicked()
                        {
                            show_not_implemented_toast(toasts);
                        }
                    });
                    add_menu_button(ui, tr!("menu.edit.name"), |ui| {});
                    add_menu_button(ui, tr!("menu.view.name"), |ui| {});
                    add_menu_button(ui, tr!("menu.help.name"), |ui| {
                        let editor_github_button = Button::new(tr!("menu.help.github.name"));
                        if ui
                            .add(editor_github_button)
                            .on_hover_text(tr!("menu.help.github.tooltip"))
                            .clicked()
                        {
                            ui.ctx().open_url(OpenUrl::same_tab(EDITOR_GITHUB_URL));
                        };

                        let cdda_github_button = Button::new(tr!("menu.help.cdda.name"));
                        if ui
                            .add(cdda_github_button)
                            .on_hover_text(tr!("menu.help.cdda.tooltip"))
                            .clicked()
                        {
                            ui.ctx().open_url(OpenUrl::same_tab(CDDA_GITHUB_URL));
                        };

                        add_blue_separator(ui);

                        if ui.button(tr!("menu.help.about.name")).clicked() {
                            show_not_implemented_toast(toasts);
                        }
                    });
                })
            });
        });
}
