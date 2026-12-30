use crate::format::{Save, SaveError};
use anyhow::Error;
use log::{error, info};
use program_core::app_data::{AppData, SavedData};
use std::fs;
use std::path::PathBuf;

// Tries to save the saved data in the config file. If it fails it prints an error
pub fn try_save_config(app_data: &AppData) {
    let saver = ConfigDataSaver::new(app_data.saved_data.config.config_path.clone());
    match saver.save(&app_data.saved_data) {
        Ok(_) => {
            info!(
                "Config saved to {:?}",
                app_data.saved_data.config.config_path
            );
        },
        Err(e) => {
            error!("Error saving config: {}", e);
        },
    }
}

pub struct ConfigDataSaver {
    pub path: PathBuf,
}

impl ConfigDataSaver {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Save<SavedData> for ConfigDataSaver {
    fn save(&self, data: &SavedData) -> Result<(), SaveError> {
        fs::create_dir_all(&self.path)?;

        let serialized = serde_json::to_string_pretty(data)?;
        fs::write(self.path.join("config.json"), serialized)?;

        log::info!("Saved program data to {}", self.path.display());
        Ok(())
    }
}

pub struct ProgramDataLoader {
    pub path: PathBuf,
}

impl ProgramDataLoader {
    /// Loads `config.json`, falling back to the default configuration and
    /// making sure the directory exists so the next save succeeds.
    pub fn load(self) -> Result<SavedData, Error> {
        let file = self.path.join("config.json");

        let data = match fs::read_to_string(&file) {
            Ok(data) => data,
            Err(e) => {
                log::warn!("No program data at {}: {}", file.display(), e);
                let default = SavedData::default();

                fs::create_dir_all(&self.path)?;
                return Ok(default);
            },
        };

        let program = serde_json::from_str(&data)?;
        log::info!("Loaded program data from {}", file.display());

        Ok(program)
    }
}

/// Where the app keeps `config.json` and per project saves.
pub fn default_config_dir() -> PathBuf {
    match directories::ProjectDirs::from("de", "cdda-map-editor", "cdda-map-editor") {
        Some(dirs) => dirs.config_dir().to_path_buf(),
        None => PathBuf::from("program_data"),
    }
}
