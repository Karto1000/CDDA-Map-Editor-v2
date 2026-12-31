use crate::components::top_bar::TopBarOptions;
use crate::components::{menu_bar, top_bar};
use crate::world_render::ShaderResources;
use crate::{PROGRAM_NAME, UiState, UiTask, viewports, world_render};
use eframe::Frame;
use eframe::emath::Align;
use egui::{Id, Layout, Ui, emath};
use egui_toast::{Toast, ToastKind, ToastOptions, Toasts};
use log::{error, info};
use program_core::toast::{ToastMessage, ToastType};
use std::collections::HashMap;

fn handle_toasts(ui_state: &mut UiState, toasts: &mut Toasts) {
    while let Some(message) = ui_state.toast_queue.pop_front() {
        let kind = match message.ty {
            ToastType::Success => ToastKind::Success,
            ToastType::Error => ToastKind::Error,
            ToastType::Info => ToastKind::Info,
        };

        toasts.add(
            Toast::new()
                .kind(kind)
                .options(ToastOptions::default().duration_in_seconds(5.))
                .text(message.message),
        );
    }
}

fn handle_tasks(ui_state: &mut UiState, toasts: &mut Toasts) {
    while let Some(t) = ui_state.ui_tasks.pop_front() {
        match t {
            UiTask::UpdateGPUTextures => {
                let path = match &ui_state.cdda_path {
                    Some(p) => p,
                    None => {
                        error!("Cannot update tileset because no CDDA path was loaded");
                        continue;
                    },
                };

                let textures = ui_state.loaded_tileset.get_textures(path);

                let mut lock = ui_state.render_state.renderer.write();
                let resources = lock
                    .callback_resources
                    .get_mut::<ShaderResources>()
                    .expect("To Exist");

                // Set the textures to an empty map so we avoid having two separate collections of textures
                // of two distinct tilesets at the same time
                resources.map_pipeline.textures = HashMap::new();

                let textures = match world_render::map::upload_textures_to_gpu(
                    textures,
                    &ui_state.render_state,
                ) {
                    Ok(t) => t,
                    Err(e) => {
                        toasts.add(Toast::new().kind(ToastKind::Error).text(e.to_string()));
                        error!("{}", e);
                        continue;
                    },
                };

                resources
                    .map_pipeline
                    .set_textures(&ui_state.render_state.device, textures);
            },
        }
    }
}

pub fn ui_delegate(ui_state: &mut UiState, ui: &mut Ui, frame: &mut Frame) {
    let mut toasts = Toasts::new()
        .anchor(emath::align::Align2::RIGHT_TOP, [0.0, 75.0])
        .order(egui::layers::Order::Tooltip);

    handle_toasts(ui_state, &mut toasts);
    handle_tasks(ui_state, &mut toasts);

    top_bar::render_top_bar(ui, PROGRAM_NAME, ui_state, TopBarOptions::builder().build());
    menu_bar::render_menu_bar(ui, ui_state, &mut toasts);

    if ui_state.should_show_welcome_window {
        viewports::welcome::show_welcome_window(ui_state, ui, frame);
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

    ui.ctx().request_repaint();
}
