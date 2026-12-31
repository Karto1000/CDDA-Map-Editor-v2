use crate::UiState;
use crate::world_render::ShaderResources;
use egui::Context;
use log::error;
use program_core::commands::Event;
use program_core::toast::ToastMessage;
use std::sync::Arc;
use crate::world_render::map::upload_textures;

pub(crate) fn handle_window_resize(ctx: &Context) {
    // Don't allow resizing if the window is maximized
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }

    let Some(pointer_pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };

    let screen_rect = ctx.content_rect();
    let border = 6.0; // Width of the invisible resize grab zone in pixels

    let left = pointer_pos.x < screen_rect.left() + border;
    let right = pointer_pos.x > screen_rect.right() - border;
    let top = pointer_pos.y < screen_rect.top() + border;
    let bottom = pointer_pos.y > screen_rect.bottom() - border;

    let resize_dir = match (left, right, top, bottom) {
        (true, _, true, _) => Some(egui::ResizeDirection::NorthWest),
        (_, true, true, _) => Some(egui::ResizeDirection::NorthEast),
        (true, _, _, true) => Some(egui::ResizeDirection::SouthWest),
        (_, true, _, true) => Some(egui::ResizeDirection::SouthEast),
        (true, _, _, _) => Some(egui::ResizeDirection::West),
        (_, true, _, _) => Some(egui::ResizeDirection::East),
        (_, _, true, _) => Some(egui::ResizeDirection::North),
        (_, _, _, true) => Some(egui::ResizeDirection::South),
        _ => None,
    };

    if let Some(dir) = resize_dir {
        // 1. Show the appropriate double-sided resize arrow cursor
        let cursor = match dir {
            egui::ResizeDirection::North | egui::ResizeDirection::South => {
                egui::CursorIcon::ResizeVertical
            },
            egui::ResizeDirection::East | egui::ResizeDirection::West => {
                egui::CursorIcon::ResizeHorizontal
            },
            egui::ResizeDirection::NorthWest | egui::ResizeDirection::SouthEast => {
                egui::CursorIcon::ResizeNwSe
            },
            egui::ResizeDirection::NorthEast | egui::ResizeDirection::SouthWest => {
                egui::CursorIcon::ResizeNeSw
            },
        };
        ctx.set_cursor_icon(cursor);

        // 2. Hand off resizing to the OS when the user clicks down
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
        }
    }
}

fn process_events(ui_state: &mut UiState, ctx: &Context) {
    while let Ok(e) = ui_state.event_rx.try_recv() {
        match e {
            Event::CDDADataLoaded { path } => {
                ui_state.cdda_data_loaded = true;
                ui_state.cdda_path = Some(path);
            },
            Event::ShowToast(toast_message) => {
                ui_state.toast_queue.push_back(toast_message);
            },
            Event::HideWelcomeWindow => {
                ui_state.should_show_welcome_window = false;
            },
            Event::TilesetsLoaded(selectable_tilesets) => {
                ui_state.selectable_tilesets = selectable_tilesets;
            },
            Event::TilesetChanged(t) => {
                ui_state.loaded_tileset = Arc::clone(&t);

                // TODO: Move into function in ui and not do this in logic
                // if let Some(p) = &ui_state.cdda_path {
                //     ui_state
                //         .toast_queue
                //         .push_back(ToastMessage::info("Uploading tileset textures to the GPU"));
                //     match upload_textures(&ui_state.render_state, p, t) {
                //         Ok(t) => {
                //             let mut write = ui_state.render_state.renderer.write();
                //             let res = write
                //                 .callback_resources
                //                 .get_mut::<ShaderResources>()
                //                 .expect("To Exist");
                //             res.textures = t;
                //         },
                //         Err(e) => {
                //             ui_state.toast_queue.push_back(ToastMessage::error(e.to_string()));
                //             error!("{}", e);
                //         },
                //     }
                // }
            },
        };
    }
}

pub fn logic_delegate(ui_state: &mut UiState, ctx: &Context) {
    handle_window_resize(ctx);
    process_events(ui_state, ctx);
}
