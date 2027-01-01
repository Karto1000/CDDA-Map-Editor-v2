#![warn(clippy::all, rust_2018_idioms)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod main_logic_thread;
#[cfg(test)]
mod tests;

use crossbeam_channel::unbounded;
use log::{info, warn};
use program_core::app_data::SelectableTileset;
use program_core::commands::{Command, Event};
use program_core::tileset::tilesheet::Tileset;
use program_io::cdda_json::get_saved_editor_data;
use program_io::format::Load;
use program_io::tileset::directory_descriptor::FallbackTilesetDirectory;
use program_ui::{PROGRAM_NAME, UiState, get_native_options};
use serde::Serialize;
use std::sync::{Arc, LazyLock};
use std::thread::spawn;
use thiserror::Error;

pub static FALLBACK_TILESET: LazyLock<Arc<Tileset>> = LazyLock::new(|| {
    info!("Getting fallback tileset");
    let fallback_descriptor = FallbackTilesetDirectory;
    Arc::new(Tileset::new(SelectableTileset::Ascii, fallback_descriptor).expect("Not To Fail"))
});

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<eframe::Result, anyhow::Error> {
    env_logger::init();

    Ok(eframe::run_native(
        PROGRAM_NAME,
        get_native_options(),
        Box::new(move |cc| {
            let (command_tx, command_rx) = unbounded::<Command>();
            let (event_tx, event_rx) = unbounded::<Event>();

            info!("Loading Editor data config");
            let mut saved_data = get_saved_editor_data()?;

            let mut ui_state = UiState::new(
                cc,
                Arc::clone(&FALLBACK_TILESET),
                &mut saved_data,
                command_tx,
                event_rx,
            );
            if saved_data.config.cdda_path.is_some() {
                ui_state.set_should_show_welcome_window(false);
            }

            let ctx = cc.egui_ctx.clone();
            let _ = spawn(move || main_logic_thread::start(saved_data, command_rx, event_tx, ctx));

            program_ui::init(cc, &ui_state);

            Ok(Box::new(ui_state))
        }),
    ))
}
