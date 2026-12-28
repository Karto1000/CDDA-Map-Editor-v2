#![warn(clippy::all, rust_2018_idioms)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(test)]
mod tests;

use crossbeam_channel::{Receiver, Sender, unbounded};
use log::{info, warn};
use program_core::__tileset::legacy_tileset::fallback::get_fallback_tilesheet;
use program_core::app_data::AppData;
use program_core::commands::{Command, Event};
use program_core::project::ProjectType;
use program_io::cdda_json::{CDDADataLoader, get_saved_editor_data, load_cdda_json_data};
use program_io::format::Load;
use program_io::project_file::load_projects;
use program_ui::{EditorApp, PROGRAM_NAME, get_native_options};
use serde::Serialize;
use std::thread::spawn;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum InvalidProjectType {
    #[error("Project must be a Map viewer")]
    NotAMapViewer,

    #[error("Project must be a Map editor")]
    NotAMapEditor,
}

#[derive(Debug, Clone, Serialize)]
pub struct AboutInfo {
    pub version: &'static str,
    pub contributors: &'static str,
    pub description: &'static str,
}

async fn about() -> AboutInfo {
    let version = env!("CARGO_PKG_VERSION");
    let contributors = env!("CARGO_PKG_AUTHORS");
    let description = env!("CARGO_PKG_DESCRIPTION");

    AboutInfo {
        version,
        contributors,
        description,
    }
}

fn app_ready(app_data: &mut AppData) -> Result<(), ()> {
    match app_data.cdda_data {
        None => match &app_data.saved_data.config.cdda_path {
            None => {
                info!("No CDDA path set, skipping loading CDDA Json Data");
            },
            Some(cdda_path) => {
                info!("trying to load CDDA Json Data");
                match load_cdda_json_data(cdda_path, &app_data.saved_data.config.json_data_path) {
                    Ok(cdda_json_data) => {
                        // let mut cdda_watcher_handle_lock =
                        //     cdda_watcher_handle.lock().await;
                        //
                        // info!(
                        //     "Watching CDDA data recursively at root {}",
                        //     cdda_path.display()
                        // );
                        // let watcher = spawn_cdda_watcher(
                        //     app.clone(),
                        //     cdda_path
                        //         .join(&editor_data_lock.config.json_data_path),
                        // )
                        // .unwrap();
                        //
                        // cdda_watcher_handle_lock.replace(watcher);

                        app_data.cdda_data = Some(cdda_json_data);
                    },
                    Err(e) => {
                        warn!("Failed to load editor data {}", e);
                    },
                };
            },
        },
        _ => {},
    };

    match &app_data.cdda_data {
        None => {},
        Some(json_data) => {
            for (name, project) in app_data.loaded_projects.iter_mut() {
                info!("Loading Project {}", name);

                match &mut project.project_type {
                    ProjectType::MapEditor(map_editor) => {
                        info!("Opening Map Editor");

                        // app.emit(
                        //     events::CREATE_TAB,
                        //     Tab {
                        //         name: project.name.clone(),
                        //         tab_type: TabType::MapEditor,
                        //     },
                        // )
                        // .unwrap();
                    },
                    ProjectType::MapViewer(map_viewer) => {
                        info!("Opening Live viewer");

                        // let collection =
                        //     match get_map_data_collection_from_map_viewer(
                        //         &map_viewer,
                        //     )
                        //     .await
                        //     {
                        //         Ok(mut map_data_collection) => {
                        //             map_data_collection
                        //         },
                        //         Err(e) => {
                        //             warn!("Failed to load map data {}", e);
                        //             continue;
                        //         },
                        //     };
                        //
                        // map_viewer.maps = collection;
                        //
                        // app.emit(
                        //     events::CREATE_TAB,
                        //     Tab {
                        //         name: project.name.clone(),
                        //         tab_type: TabType::LiveViewer,
                        //     },
                        // )
                        // .unwrap()
                    },
                }
            }
        },
    }

    info!("Loading tilesheet");
    let tilesheet = program_io::__tileset::legacy::load_tilesheet(&app_data.saved_data)
        .ok()
        .flatten();

    app_data.loaded_tilesheet = tilesheet;

    Ok(())
}

fn event_handler(command_rx: Receiver<Command>, event_tx: Sender<Event>) {
    while let Ok(command) = command_rx.recv() {
        match command {
            Command::LoadCDDAData(path) => {
                let mut loader = CDDADataLoader::new(path);
                let data = match loader.load() {
                    Ok(d) => d,
                    Err(e) => {
                        event_tx
                            .send(Event::ErrorOccurred(e.into()))
                            .expect("Not Possible");
                        return;
                    },
                };

                event_tx
                    .send(Event::CDDADataLoaded(data))
                    .expect("Not Possible");
            },
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<eframe::Result, anyhow::Error> {
    env_logger::init();

    info!("Loading Editor data config");
    let saved_data = get_saved_editor_data()?;

    info!("Loading openable projects");
    let loaded_projects = load_projects(&saved_data);

    info!("Getting fallback tilesheet");
    let fallback_tilesheet = get_fallback_tilesheet();

    Ok(eframe::run_native(
        PROGRAM_NAME,
        get_native_options(),
        Box::new(move |cc| {
            let (command_tx, command_rx) = unbounded::<Command>();
            let (event_tx, event_rx) = unbounded::<Event>();

            let _ = spawn(|| event_handler(command_rx, event_tx));

            let app_data = AppData {
                loaded_tilesheet: None,
                cdda_data: None,
                fallback_tilesheet,
                loaded_projects,
                saved_data,
            };

            let editor_app = EditorApp::new(cc, app_data, command_tx, event_rx);

            program_ui::init(cc, &editor_app);

            Ok(Box::new(editor_app))
        }),
    ))
}
