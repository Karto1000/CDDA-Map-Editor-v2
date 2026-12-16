use crate::colors::{AppColor, GetAppColor};
use crate::components::toggle_button::add_toggle_button;
use crate::{TRANSPARENT_SPACER_IMAGE, colors, show_not_implemented_toast};
use eframe::emath::Align;
use eframe::epaint::Margin;
use egui::menu::{MenuButton, SubMenuButton};
use egui::{Button, Image, Layout, OpenUrl, RichText, Ui, include_image};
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
        ui.visuals_mut().widgets.noninteractive.bg_stroke =
            egui::Stroke::new(1.0, ui.get_color(AppColor::DarkBlue));
        ui.separator();
    });
}

fn add_sub_menu_button(ui: &mut Ui, name: impl Into<String>, content: impl FnOnce(&mut Ui) -> ()) {
    let arrow_icon = Image::new(include_image!(asset_path!("icons/chevron-right-small.png")))
        .fit_to_exact_size(egui::vec2(8.0, 8.0));
    let open_recent_button =
        Button::image_and_text(TRANSPARENT_SPACER_IMAGE, name.into()).right_text(arrow_icon);

    SubMenuButton::from_button(open_recent_button).ui(ui, content);
}

fn file_menu(ui: &mut Ui, toasts: &mut Toasts) {
    add_menu_button(ui, tr!("menu.file.name"), |ui| {
        // TODO: Use a shortcuts map here instead of hardcoding everything
        let new_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.file.new.name"))
                .shortcut_text("Ctrl+n");
        if ui
            .add(new_button)
            .on_hover_text(tr!("menu.file.new.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        let open_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.file.open.name"))
                .shortcut_text("Ctrl+o");
        if ui
            .add(open_button)
            .on_hover_text(tr!("menu.file.open.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        add_sub_menu_button(ui, tr!("menu.file.open_recent.name"), |ui| {
            let no_recent_projects = RichText::new(tr!("menu.file.open_recent.none"))
                .color(ui.get_color(colors::AppColor::Disabled));
            ui.label(no_recent_projects);
        });

        add_blue_separator(ui);

        let save_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.file.save.name"))
                .shortcut_text("Ctrl+s");
        if ui
            .add(save_button)
            .on_hover_text(tr!("menu.file.save.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        let close_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.file.close.name"))
                .shortcut_text("Ctrl+w");
        if ui
            .add(close_button)
            .on_hover_text(tr!("menu.file.close.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        let close_all_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.file.close_all.name"))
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
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.file.import.name"))
                .shortcut_text("Ctrl+i");
        if ui
            .add(import_button)
            .on_hover_text(tr!("menu.file.import.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        let export_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.file.export.name"))
                .shortcut_text("Ctrl+e");
        if ui
            .add(export_button)
            .on_hover_text(tr!("menu.file.export.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        add_blue_separator(ui);

        let exit_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.file.exit.name"));
        if ui
            .add(exit_button)
            .on_hover_text(tr!("menu.file.exit.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }
    });
}

fn edit_menu(ui: &mut Ui, toasts: &mut Toasts) {
    add_menu_button(ui, tr!("menu.edit.name"), |ui| {
        let undo_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.edit.undo.name"))
                .shortcut_text("Ctrl+z");
        if ui
            .add(undo_button)
            .on_hover_text(tr!("menu.edit.undo.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        let redo_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.edit.redo.name"))
                .shortcut_text("Ctrl+y");
        if ui
            .add(redo_button)
            .on_hover_text(tr!("menu.edit.redo.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        add_blue_separator(ui);

        let copy_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.edit.copy.name"))
                .shortcut_text("Ctrl+c");
        if ui
            .add(copy_button)
            .on_hover_text(tr!("menu.edit.copy.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        let paste_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.edit.paste.name"))
                .shortcut_text("Ctrl+v");
        if ui
            .add(paste_button)
            .on_hover_text(tr!("menu.edit.paste.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        add_blue_separator(ui);

        add_sub_menu_button(ui, tr!("menu.edit.select.name"), |ui| {
            add_toggle_button(
                ui,
                tr!("menu.edit.select.rectangle.name"),
                "Rectangle",
                &mut false,
            );
            add_toggle_button(
                ui,
                tr!("menu.edit.select.cursor.name"),
                "Cursor",
                &mut false,
            );
        });

        let draw_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.edit.draw.name"))
                .shortcut_text("d");
        if ui
            .add(draw_button)
            .on_hover_text(tr!("menu.edit.draw.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        let fill_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.edit.fill.name"))
                .shortcut_text("f");
        if ui
            .add(fill_button)
            .on_hover_text(tr!("menu.edit.fill.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        let erase_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.edit.erase.name"))
                .shortcut_text("e");
        if ui
            .add(erase_button)
            .on_hover_text(tr!("menu.edit.erase.tooltip"))
            .clicked()
        {
            show_not_implemented_toast(toasts);
        }

        add_sub_menu_button(ui, tr!("menu.edit.shape.name"), |ui| {
            add_toggle_button(
                ui,
                tr!("menu.edit.shape.rectangle.name"),
                "Rectangle",
                &mut false,
            );
            add_toggle_button(ui, tr!("menu.edit.shape.circle.name"), "Circle", &mut false);
        })
    });
}

fn view_menu(ui: &mut Ui, app_data: &mut AppData, toasts: &mut Toasts) {
    add_menu_button(ui, tr!("menu.view.name"), |ui| {
        add_toggle_button(
            ui,
            tr!("menu.view.show_grid.name"),
            tr!("menu.view.show_grid.tooltip"),
            &mut app_data.saved_data.config.is_grid_visible,
        );

        add_blue_separator(ui);

        add_sub_menu_button(ui, tr!("menu.view.tileset.name"), |ui| {
            let default_tileset_button = Button::new(tr!("menu.view.tileset.default.name"));
            if ui.add(default_tileset_button).clicked() {
                show_not_implemented_toast(toasts);
            }

            // TODO: Display all tileset and make them clickable

            add_blue_separator(ui);

            if ui
                .button(tr!("menu.view.tileset.select_new.name"))
                .clicked()
            {
                show_not_implemented_toast(toasts);
            };
        });
    });
}

fn help_menu(ui: &mut Ui, toasts: &mut Toasts) {
    add_menu_button(ui, tr!("menu.help.name"), |ui| {
        let editor_github_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.help.github.name"));
        if ui
            .add(editor_github_button)
            .on_hover_text(tr!("menu.help.github.tooltip"))
            .clicked()
        {
            ui.ctx().open_url(OpenUrl::same_tab(EDITOR_GITHUB_URL));
        };

        let cdda_github_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.help.cdda.name"));
        if ui
            .add(cdda_github_button)
            .on_hover_text(tr!("menu.help.cdda.tooltip"))
            .clicked()
        {
            ui.ctx().open_url(OpenUrl::same_tab(CDDA_GITHUB_URL));
        };

        add_blue_separator(ui);

        let about_button =
            Button::image_and_text(TRANSPARENT_SPACER_IMAGE, tr!("menu.help.about.name"));
        if ui.add(about_button).clicked() {
            show_not_implemented_toast(toasts);
        }
    });
}

pub fn render_menu_bar(app_data: &mut AppData, ui: &mut Ui, toasts: &mut Toasts) {
    let menu_bar_frame = egui::Frame::side_top_panel(&ui.style())
        .inner_margin(Margin::symmetric(4, 0))
        .fill(ui.get_color(AppColor::Darker));

    egui::Panel::top("menu_bar")
        .exact_size(MENU_BAR_HEIGHT)
        .frame(menu_bar_frame)
        .show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    file_menu(ui, toasts);
                    edit_menu(ui, toasts);
                    view_menu(ui, app_data, toasts);
                    help_menu(ui, toasts);
                })
            });
        });
}
