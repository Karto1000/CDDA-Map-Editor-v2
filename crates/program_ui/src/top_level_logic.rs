use crate::EditorApp;
use egui::Context;
use program_core::commands::Event;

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

fn process_events(editor_app: &mut EditorApp) {
    match editor_app.event_rx.try_recv() {
        Ok(e) => match e {
            Event::CDDADataLoaded(d) => {
                editor_app.app_data.cdda_data = Some(d);
            },
            Event::ErrorOccurred(e) => {
                editor_app.error_queue.push_back(e);
            },
        },
        Err(_) => {},
    }
}

pub fn logic_delegate(editor_app: &mut EditorApp, ctx: &Context) {
    handle_window_resize(ctx);
    process_events(editor_app);
}
