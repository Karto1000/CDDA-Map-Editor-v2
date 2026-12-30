use crossbeam_channel::{Receiver, Sender};
use log::{error, info, warn};
use program_core::app_data::{AppData, DEFAULT_TILESET, SavedData};
use program_core::commands::{Command, Event};
use program_core::project::ProjectType;
use program_core::tileset::fallback::get_fallback_tileset;
use program_core::toast::ToastMessage;
use program_io::cdda_json::{get_selectable_tilesets, load_cdda_json_data};
use program_io::project_file::load_projects;
use program_io::saved_data::try_save_config;

fn send_event(tx: &Sender<Event>, event: Event) {
    tx.send(event).expect("Not Possible");
}

pub fn start(
    saved_data: SavedData,
    command_rx: Receiver<Command>,
    event_tx: Sender<Event>,
    ctx: egui::Context,
) -> Result<(), anyhow::Error> {
    info!("Loading openable projects");
    let loaded_projects = load_projects(&saved_data);

    let mut app_data = AppData {
        cdda_data: None,
        loaded_projects,
        saved_data,
    };

    try_load_cdda_data(&mut app_data, &event_tx);
    try_load_projects(&mut app_data);

    while let Ok(command) = command_rx.recv() {
        match command {
            Command::LoadCDDAData(path) => {
                app_data.saved_data.config.cdda_path = Some(path);
                try_load_cdda_data(&mut app_data, &event_tx);
                try_save_config(&app_data);
            },
            Command::SelectTileset(t) => {
                app_data.saved_data.config.selected_tileset = Some(t.clone());
                try_save_config(&app_data);
                send_event(&event_tx, Event::SelectedTilesetChanged(t));
            },
        }
    }

    Ok(())
}

fn try_load_projects(app_data: &mut AppData) {
    match &app_data.cdda_data {
        None => {
            info!("CDDA data was not loaded, skipping loading projects and spawning file watcher");
        },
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
}

fn try_load_cdda_data(app_data: &mut AppData, event_tx: &Sender<Event>) {
    match &app_data.saved_data.config.cdda_path {
        None => {
            info!("No CDDA path set, skipping loading CDDA Json Data");
        },
        Some(cdda_path) => {
            info!("trying to load CDDA Json Data");
            send_event(
                event_tx,
                Event::ShowToast(ToastMessage::info("Reading CDDA Json Data")),
            );

            info!("Loading tilesets from the gfx folder");
            let tilesets = get_selectable_tilesets(cdda_path).unwrap_or_else(|e| {
                error!("{}", e);
                Vec::new()
            });
            send_event(event_tx, Event::TilesetsLoaded(tilesets.clone()));
            send_event(
                event_tx,
                Event::SelectedTilesetChanged(
                    app_data
                        .saved_data
                        .config
                        .selected_tileset
                        .clone()
                        .unwrap_or(DEFAULT_TILESET.to_string()),
                ),
            );

            app_data.saved_data.available_tilesets = Some(tilesets.clone());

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

                    info!("Successfully loaded CDDA json data");
                    send_event(
                        event_tx,
                        Event::CDDADataLoaded {
                            path: cdda_path.clone(),
                        },
                    );
                    send_event(
                        event_tx,
                        Event::ShowToast(ToastMessage::success("CDDA Data successfully loaded")),
                    );

                    app_data.cdda_data = Some(cdda_json_data);
                    app_data.saved_data.config.cdda_path = Some(cdda_path.clone());
                },
                Err(e) => {
                    warn!("Failed to load json data {}", e);
                    send_event(
                        event_tx,
                        Event::ShowToast(ToastMessage::error("Failed to read CDDA Json Data")),
                    );
                },
            };
        },
    };
}
