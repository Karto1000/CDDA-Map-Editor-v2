use std::convert::Into;
use crate::components::top_bar;
use egui::{Id, Ui, ViewportClass, ViewportId};
use crate::top_level_logic::handle_window_resize;

pub(crate) mod welcome;

pub enum AppViewport {
    Root,
    Welcome
}

impl AppViewport {
    pub fn get_id(&self) -> ViewportId  {
        match self {
            AppViewport::Welcome => ViewportId::from_hash_of("welcome_viewport"),
            AppViewport::Root => ViewportId::ROOT,
        }
    }
}

pub fn render_viewport<T>(
    ui: &mut Ui,
    title: impl Into<String>,
    id: AppViewport,
    mut viewport_ui_cb: impl FnMut(&mut Ui, ViewportClass) -> T,
) {
    let builder = egui::ViewportBuilder::default()
        .with_inner_size([740.0, 580.0])
        .with_decorations(false);

    let title = title.into();

    ui.ctx().show_viewport_immediate(
        id.get_id(),
        builder,
        |ui, class| {
            handle_window_resize(ui.ctx());

            top_bar::render_top_bar(
                ui,
                title.clone(),
                top_bar::TopBarOptions::builder()
                    .should_render_minimize_button(false)
                    .should_render_maximize_button(false)
                    .should_render_close_button(true)
                    .should_render_icon(false)
                    .build(),
            );

            viewport_ui_cb(ui, class);
        },
    );
}
