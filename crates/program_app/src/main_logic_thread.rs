use crate::FALLBACK_TILESET;
use anyhow::Error;
use crossbeam_channel::{Receiver, Sender};
use log::{error, info, warn};
use program_core::app_data::{AppData, SavedData, SelectableTileset};
use program_core::cdda_data::store::CDDAData;
use program_core::commands::{Command, Event};
use program_core::tileset::tilesheet::Tileset;
use program_core::toast::ToastMessage;
use program_io::cdda_json::{get_selectable_tilesets, load_cdda_json_data};
use program_io::format::FormatError;
use program_io::project_file::load_projects;
use program_io::saved_data::try_save_config;
use program_io::tileset::directory_descriptor::TilesetDirectory;
use std::path::Path;
use std::sync::Arc;
use std::{fs, io};
use thiserror::Error;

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
        available_tilesets: None,
        loaded_projects,
        saved_data,
    };

    match &app_data.saved_data.config.get_cdda_path() {
        Ok(d) => {
            info!("Loading tilesets from the gfx folder");
            let tilesets = get_selectable_tilesets(d)?;
            app_data.available_tilesets = Some(tilesets.clone());
            send_event(&event_tx, Event::TilesetsLoaded(tilesets));

            match load_cdda_data(&mut app_data, d.as_path(), &event_tx) {
                Ok(c) => {
                    app_data.saved_data.config.cdda_path = Some(d.clone());
                    app_data.cdda_data = Some(c);
                    send_event(&event_tx, Event::CDDADataLoaded { path: d.clone() });
                },
                Err(e) => {
                    error!("{}", e);
                    send_event(
                        &event_tx,
                        Event::ShowToast(ToastMessage::error(e.to_string())),
                    );
                },
            };
        },
        Err(e) => info!("Didn't load CDDA data because {}", e),
    }

    let tileset = match &app_data.saved_data.config.cdda_path {
        Some(p) => get_tileset(&app_data.saved_data.config.selected_tileset, p)?,
        None => Arc::clone(&*FALLBACK_TILESET),
    };

    send_event(&event_tx, Event::TilesetChanged(tileset));

    main_logic_loop(command_rx, &event_tx, &mut app_data);

    Ok(())
}

fn get_tileset(
    selected_tileset: &SelectableTileset,
    cdda_path: &Path,
) -> Result<Arc<Tileset>, Error> {
    match &selected_tileset {
        SelectableTileset::Ascii => Ok(Arc::clone(&*FALLBACK_TILESET)),
        SelectableTileset::Other(t) => {
            let tileset_directory_path = cdda_path.join("gfx").join(t);
            if !fs::exists(&tileset_directory_path)? {
                return Err(anyhow::anyhow!(
                    "Could not find tileset directory under {}",
                    tileset_directory_path.display()
                ));
            }

            info!("Getting selected tileset");
            let tileset_directory_descriptor = TilesetDirectory::new(tileset_directory_path);
            Ok(Arc::new(Tileset::new(
                SelectableTileset::Other(t.to_string()),
                tileset_directory_descriptor,
            )?))
        },
    }
}

fn main_logic_loop(
    command_rx: Receiver<Command>,
    event_tx: &Sender<Event>,
    mut app_data: &mut AppData,
) {
    while let Ok(command) = command_rx.recv() {
        match command {
            Command::LoadCDDAData(path) => {
                info!("Loading tilesets from the gfx folder");
                match get_selectable_tilesets(&path) {
                    Ok(tilesets) => {
                        app_data.available_tilesets = Some(tilesets.clone());
                        send_event(&event_tx, Event::TilesetsLoaded(tilesets));
                    }
                    Err(e) => {
                        error!("Could not get tilesets from path {}; {}", path.display(), e);
                    }
                };

                match load_cdda_data(&mut app_data, path.as_path(), &event_tx) {
                    Ok(c) => {
                        app_data.saved_data.config.cdda_path = Some(path.clone());
                        app_data.cdda_data = Some(c);

                        send_event(event_tx, Event::CDDADataLoaded { path });
                    },
                    Err(e) => {
                        error!("{}", e);
                        send_event(
                            &event_tx,
                            Event::ShowToast(ToastMessage::error(e.to_string())),
                        );
                    },
                };

                try_save_config(&app_data);
            },
            Command::SelectTileset(t) => {
                app_data.saved_data.config.selected_tileset = t;

                let tileset = match &app_data.saved_data.config.cdda_path {
                    Some(p) => get_tileset(&app_data.saved_data.config.selected_tileset, p)
                        .unwrap_or_else(|e| {
                            error!("{}", e);
                            Arc::clone(&*FALLBACK_TILESET)
                        }),
                    None => Arc::clone(&*FALLBACK_TILESET),
                };

                send_event(
                    &event_tx,
                    Event::ShowToast(ToastMessage::info(format!(
                        "Selected {} Tileset",
                        tileset.get_name().to_string()
                    ))),
                );
                send_event(&event_tx, Event::TilesetChanged(tileset));

                try_save_config(&app_data);
            },
        }
    }
}

#[derive(Debug, Error)]
enum LoadCDDADataError {
    #[error(transparent)]
    IoError(#[from] io::Error),

    #[error(transparent)]
    FormatError(#[from] FormatError),
}

fn load_cdda_data(
    app_data: &mut AppData,
    cdda_path: &Path,
    event_tx: &Sender<Event>,
) -> Result<CDDAData, LoadCDDADataError> {
    info!("trying to load CDDA Json Data");
    send_event(
        event_tx,
        Event::ShowToast(ToastMessage::info("Reading CDDA Json Data")),
    );

    match load_cdda_json_data(&cdda_path, &app_data.saved_data.config.json_data_path) {
        Ok(cdda_json_data) => {
            info!("Successfully loaded CDDA json data");

            send_event(
                event_tx,
                Event::ShowToast(ToastMessage::success("CDDA Data successfully loaded")),
            );

            Ok(cdda_json_data)
        },
        Err(e) => {
            warn!("Failed to load json data {}", e);
            Err(e.into())
        },
    }
}
