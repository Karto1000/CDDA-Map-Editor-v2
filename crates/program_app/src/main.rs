#![warn(clippy::all, rust_2018_idioms)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use async_once::AsyncOnce;
use eframe::Frame;
use egui::{Context, Ui};
use lazy_static::lazy_static;
use log::{info, warn};
use program_core::app_data::AppData;
use program_core::cdda_data::store::CddaData;
use program_core::project::ProjectType;
use program_core::tileset::legacy_tileset::fallback::get_fallback_tilesheet;
use program_io::cdda_json::{get_saved_editor_data, load_cdda_json_data};
use program_io::project_file::load_projects;
use program_ui::top_level_logic::logic_delegate;
use program_ui::top_level_ui::ui_delegate;
use program_ui::{PROGRAM_NAME, get_native_options};
use serde::Serialize;
use std::sync::Arc;
use thiserror::Error;

lazy_static! {
    static ref TEST_CDDA_DATA: AsyncOnce<CddaData> = AsyncOnce::new(async {
        dotenv::dotenv().unwrap();
        env_logger::init();

        info!("Loading CDDA data");

        let cdda_path = std::env::var("CDDA_INSTALL_PATH").expect("CDDA_INSTALL_PATH not set");
        let cdda_json_path = std::env::var("CDDA_JSON_PATH").unwrap_or("data\\json\\".to_string());

        let json_data = load_cdda_json_data(cdda_path, cdda_json_path).unwrap();

        info!("Successfully Loaded CDDA data");

        json_data
    });
}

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
    let tilesheet = program_io::tileset::legacy::load_tilesheet(&app_data.saved_data)
        .ok()
        .flatten();

    app_data.loaded_tilesheet = tilesheet;

    Ok(())
}

pub struct EditorApp {
    pub app_data: AppData,
}

impl eframe::App for EditorApp {
    fn logic(&mut self, ctx: &Context, frame: &mut Frame) {
        // Delegate function in program_ui
        logic_delegate(&mut self.app_data, ctx, frame);
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        // Delegate function in program_ui
        ui_delegate(&mut self.app_data, ui, frame);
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
            program_ui::install(&cc.egui_ctx);
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::new(EditorApp {
                app_data: AppData {
                    fallback_tilesheet: Arc::new(fallback_tilesheet),
                    loaded_tilesheet: None,
                    cdda_data: None,
                    loaded_projects,
                    saved_data,
                },
            }))
        }),
    ))
}
