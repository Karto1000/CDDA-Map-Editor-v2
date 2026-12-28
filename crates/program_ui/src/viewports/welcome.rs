use crate::EditorApp;
use crate::components::top_bar;
use crate::top_level_logic::handle_window_resize;
use crate::viewports::AppViewport;
use eframe::Frame;
use egui::{CentralPanel, Image, Margin, Rect, RichText, Ui, ViewportCommand, pos2};
use egui_i18n::tr;
use program_core::commands::Command;
use rfd::FileDialog;

pub fn show_welcome_window(editor_app: &mut EditorApp, ui: &mut Ui, frame: &mut Frame) {
    let builder = egui::ViewportBuilder::default()
        .with_inner_size([740.0, 580.0])
        .with_decorations(false);

    ui.ctx()
        .show_viewport_immediate(AppViewport::Welcome.get_id(), builder, |ui, class| {
            handle_window_resize(ui.ctx());

            top_bar::render_top_bar(
                ui,
                tr!("window.welcome.title"),
                editor_app,
                top_bar::TopBarOptions::builder()
                    .should_render_minimize_button(false)
                    .should_render_maximize_button(false)
                    .should_render_close_button(true)
                    .should_render_icon(false)
                    .on_close_click(Box::new(|editor_app, ui, _| {
                        if editor_app.app_data.saved_data.config.cdda_path.is_some() {
                            editor_app.app_data.saved_data.should_show_welcome_window = false;
                            ui.send_viewport_cmd(ViewportCommand::Close);
                        } else {
                            ui.send_viewport_cmd_to(
                                AppViewport::Root.get_id(),
                                ViewportCommand::Close,
                            );
                        }
                    }))
                    .build(),
            );

            render_background_picture(&editor_app, ui);

            CentralPanel::default()
                .frame(egui::Frame::NONE.inner_margin(Margin::same(16)))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.style_mut().spacing.item_spacing = egui::vec2(0.0, 16.0);

                        ui.heading(RichText::new(tr!("window.welcome.content.title")).size(32.));
                        ui.label(RichText::new(tr!("window.welcome.content.1")));
                        ui.label(tr!("window.welcome.content.2"));
                        ui.label(tr!("window.welcome.content.3"));

                        if ui
                            .button(tr!("window.welcome.content.select_install_directory"))
                            .clicked()
                        {
                            if let Some(chosen) = FileDialog::new().pick_folder() {
                                match editor_app
                                    .command_tx
                                    .send(Command::LoadCDDAData(chosen.clone()))
                                {
                                    Ok(_) => {
                                        editor_app.app_data.saved_data.config.cdda_path = Some(
                                            chosen.join(
                                                editor_app
                                                    .app_data
                                                    .saved_data
                                                    .config
                                                    .json_data_path
                                                    .clone(),
                                            ),
                                        );
                                    },
                                    Err(_) => {},
                                }
                            }
                        }

                        if editor_app.app_data.cdda_data.is_some() {
                            ui.label(tr!("window.welcome.content.4"));
                            ui.label(tr!("window.welcome.content.5"));
                        }
                    });
                });
        });
}

fn render_background_picture(editor_app: &&mut EditorApp, ui: &mut Ui) {
    let available = ui.available_size_before_wrap();
    let rect_aspect = available.x / available.y;
    let img_aspect = 1700. / 800.;

    let uv = if img_aspect > rect_aspect {
        // Image is wider than the container -> crop left & right equally
        let uv_width = rect_aspect / img_aspect;
        let u_offset = (1.0 - uv_width) * 0.5;
        Rect::from_min_max(pos2(u_offset, 0.0), pos2(1.0 - u_offset, 1.0))
    } else {
        // Image is taller than the container -> crop top & bottom equally
        let uv_height = img_aspect / rect_aspect;
        let v_offset = (1.0 - uv_height) * 0.5;
        Rect::from_min_max(pos2(0.0, v_offset), pos2(1.0, 1.0 - v_offset))
    };

    Image::new(&editor_app.welcome_bg_texture_handle)
        .uv(uv)
        .paint_at(ui, ui.available_rect_before_wrap());
}
