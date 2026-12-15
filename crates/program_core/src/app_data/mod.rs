pub mod keybinds;

use crate::app_data::keybinds::{Keybind, KeybindAction};
use crate::cdda_data::store::CddaData;
use crate::project::{LoadedProjects, ProjectName};
use crate::tileset::legacy_tileset::Tilesheet;
use serde::{Deserialize, Serialize};
use serde_with::DeserializeFromStr;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use strum_macros::EnumString;
use thiserror::Error;

pub const DEFAULT_CDDA_DATA_JSON_PATH: &'static str = "data/json";
pub const DEFAULT_Z_LEVEL: i32 = 0;
pub type ZLevel = i32;


/// Contains data that is saved to the `config.json` file in the Application Data folder
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SavedData {
    pub config: ProgramConfig,

    pub recent_projects: HashMap<ProjectName, PathBuf>,
    pub openable_projects: HashMap<ProjectName, PathBuf>,
    pub opened_project: Option<ProjectName>,

    pub available_tilesets: Option<Vec<String>>,
}

impl SavedData {
    pub fn create_and_open_project(
        &mut self,
        project_name: String,
        path: PathBuf,
    ) {
        self.opened_project = Some(project_name.clone());
        self.openable_projects
            .insert(project_name.clone(), path.clone());
        self.recent_projects.insert(project_name, path.clone());
    }
}

/// Contains data that is calculated each start of the application including the saved data that is
/// read from the `config.json` file
#[derive(Default)]
pub struct AppData {
    pub fallback_tilesheet: Arc<Tilesheet>,
    pub loaded_tilesheet: Option<Tilesheet>,
    pub cdda_data: Option<CddaData>,
    pub loaded_projects: LoadedProjects,

    pub saved_data: SavedData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramConfig {
    pub cdda_path: Option<PathBuf>,
    pub json_data_path: PathBuf,
    pub config_path: PathBuf,
    pub selected_tileset: Option<String>,
    pub theme: Theme,
    pub keybinds: HashSet<Keybind>,
    pub is_grid_visible: bool
}

#[derive(Debug, Serialize, Error)]
pub enum CDDAPathError {
    #[error("There was no CDDA path that was set")]
    NoCDDAPathSet,
}

#[derive(Debug, Serialize, Error)]
pub enum SelectedTilesetError {
    #[error("No Tileset was selected")]
    NoTilesetSelected,
}

impl ProgramConfig {
    pub fn get_cdda_path(
        &self,
    ) -> Result<PathBuf, crate::app_data::CDDAPathError> {
        self.cdda_path
            .as_ref()
            .ok_or(crate::app_data::CDDAPathError::NoCDDAPathSet)
            .map(Clone::clone)
    }

    pub fn get_selected_tileset(
        &self,
    ) -> Result<String, crate::app_data::SelectedTilesetError> {
        self.selected_tileset
            .as_ref()
            .ok_or(crate::app_data::SelectedTilesetError::NoTilesetSelected)
            .map(Clone::clone)
    }
}

impl Default for ProgramConfig {
    fn default() -> Self {
        Self {
            cdda_path: None,
            config_path: Default::default(),
            selected_tileset: None,
            json_data_path: DEFAULT_CDDA_DATA_JSON_PATH.into(),
            theme: Theme::Dark,
            keybinds: HashSet::from_iter(vec![
                Keybind::with_ctrl("n").action(KeybindAction::NewProject),
                Keybind::with_ctrl("o").action(KeybindAction::OpenProject),
                Keybind::with_ctrl("s").action(KeybindAction::SaveProject),
                Keybind::with_ctrl("w").action(KeybindAction::CloseTab),
                Keybind::with_ctrl_alt("w").action(KeybindAction::CloseAllTabs),
                Keybind::with_ctrl("i").action(KeybindAction::ImportMap),
                Keybind::with_ctrl("e").action(KeybindAction::ExportMap),
                Keybind::with_ctrl_alt("s").action(KeybindAction::OpenSettings),
                Keybind::single("F5")
                    .action(KeybindAction::ReloadMap)
                    .global(),
                Keybind::single("f").action(KeybindAction::Fill),
                Keybind::single("d").action(KeybindAction::Draw),
                Keybind::single("c").action(KeybindAction::ChunkSelect),
            ]),
            is_grid_visible: true,
        }
    }
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    DeserializeFromStr,
    EnumString,
    Default,
)]
#[strum(ascii_case_insensitive)]
pub enum Theme {
    #[default]
    Dark,
    Light,
    Unknown,
    System,
}
