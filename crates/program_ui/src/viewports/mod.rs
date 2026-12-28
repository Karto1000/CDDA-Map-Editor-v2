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
