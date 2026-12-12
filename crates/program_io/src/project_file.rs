//! Project save / load, with a versioned envelope.
//!
//! `ProjectLoader` used to deserialize a bare `Project`; project files now
//! carry a version so the format can evolve (see [`migrate`]). Legacy files
//! without an envelope are still accepted.
use crate::format::LoadError::Other;
use crate::format::{Load, LoadError, Save, SaveError};
use crate::importer::{OvermapSpecialImporter, SingleMapDataImporter};
use anyhow::{Error, anyhow};
use cdda_lib::types::CDDAIdentifier;
use program_core::app_data::{AppData, SavedData, ZLevel};
use program_core::map::Overmap;
use program_core::project::{Project, ProjectName, ProjectType};
use program_core::viewer::{LiveViewerData, MapViewer};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Bump when the project file layout changes.
pub const PROJECT_FORMAT_VERSION: u32 = 2;

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectFile {
    pub version: u32,
    pub project: Project,
}

pub mod migrate {
    //! Version migrations for project files.

    use super::*;

    /// Bring any accepted representation up to [`PROJECT_FORMAT_VERSION`].
    pub fn migrate(value: Value) -> Result<Project, Error> {
        let version = value
            .get("version")
            .and_then(Value::as_u64)
            .map(|v| v as u32)
            .unwrap_or(1);

        match version {
            // v1: a bare `Project`, camelCase keys, no envelope.
            1 => Ok(serde_json::from_value::<Project>(value)?),
            // v2: envelope with an explicit version.
            2 => {
                let file: ProjectFile = serde_json::from_value(value)?;
                Ok(file.project)
            },
            other => Err(anyhow!(
                "Project file version {other} is newer than this editor \
                 supports ({})",
                PROJECT_FORMAT_VERSION
            )),
        }
    }
}

pub struct ProjectSaver {
    pub path: PathBuf,
}

impl Save<Project> for ProjectSaver {
    async fn save(&self, data: &Project) -> Result<(), SaveError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }

        let envelope = ProjectFile {
            version: PROJECT_FORMAT_VERSION,
            project: data.clone(),
        };

        let serialized = serde_json::to_string_pretty(&envelope)?;
        fs::write(&self.path, serialized)?;

        log::info!("Saved project {} to {}", data.name, self.path.display());
        Ok(())
    }
}

pub struct ProjectLoader {
    pub path: PathBuf,
}

impl Load<Project> for ProjectLoader {
    fn load(&mut self) -> Result<Project, LoadError> {
        let data = match fs::read_to_string(&self.path) {
            Ok(data) => data,
            Err(_) => {
                return Err(anyhow!(
                    "Cannot find project at path {}",
                    self.path.display()
                )
                .into());
            },
        };

        let value: Value = serde_json::from_str(&data)?;
        migrate::migrate(value).map_err(Into::into)
    }
}

pub fn load_projects(saved_data: &SavedData) -> HashMap<ProjectName, Project> {
    let mut loaded = HashMap::new();

    for (name, path) in saved_data.openable_projects.iter() {
        let mut loader = ProjectLoader { path: path.clone() };

        match loader.load() {
            Ok(project) => loaded.insert(name.clone(), project),
            Err(e) => {
                log::error!("{}", e);
                continue;
            },
        };
    }

    loaded
}

pub fn load_map_data_collection(
    viewer: &MapViewer,
) -> Result<HashMap<ZLevel, Overmap>, Error> {
    log::info!("Collecting map data for live viewer");

    let collection = match &viewer.data {
        LiveViewerData::Terrain {
            om_id,
            mapgen_file_paths,
            ..
        } => {
            let mut importer = SingleMapDataImporter {
                om_terrain: om_id.clone(),
                paths: mapgen_file_paths.clone(),
            };

            let mut collection = HashMap::new();
            collection.insert(0, importer.load()?);
            collection
        },
        LiveViewerData::Special {
            om_id,
            om_file_paths,
            mapgen_file_paths,
            ..
        } => {
            let mut importer = OvermapSpecialImporter {
                om_special_id: om_id.clone(),
                overmap_special_paths: om_file_paths.clone(),
                mapgen_entry_paths: mapgen_file_paths.clone(),
            };

            importer.load()?
        },
    };

    Ok(collection)
}

// ------------------------------------------------------------- test fixtures
//
// The "new live viewer" dialogs generate throwaway CDDA json files. Writing
// files is an io concern, so these live here rather than in the viewer module.

pub fn write_single_mapgen_file(
    path: &PathBuf,
    om_terrain: &str,
) -> Result<(), Error> {
    let data = json!([
        {
            "type": "mapgen",
            "method": "json",
            "om_terrain": om_terrain,
            "object": {
                "fill_ter": "t_region_groundcover",
                "rows": cdda_lib::DEFAULT_MAP_ROWS
            }
        }
    ]);

    write_json(path, data)
}

pub fn write_special_mapgen_files(
    path: &PathBuf,
    om_terrain: &str,
    width: u32,
    height: u32,
    z_from: i32,
    z_to: i32,
) -> Result<(), Error> {
    let mut overmaps = Vec::new();

    for z in z_from..=z_to {
        for y in 0..height {
            for x in 0..width {
                overmaps.push(json!({
                    "point": [x, y, z],
                    "overmap": format!("{om_terrain}_{x}_{y}_{z}"),
                }));
            }
        }
    }

    let mut data = vec![json!({
        "type": "overmap_special",
        "id": om_terrain,
        "overmaps": overmaps,
    })];

    for z in z_from..=z_to {
        let z_terrains: Vec<Vec<String>> = (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| format!("{om_terrain}_{x}_{y}_{z}"))
                    .collect()
            })
            .collect();

        let rows = vec![
            cdda_lib::DEFAULT_EMPTY_CHAR_ROW.repeat(width as usize);
            (height * cdda_lib::MAX_MAPGEN_HEIGHT) as usize
        ];

        data.push(json!({
            "type": "mapgen",
            "method": "json",
            "om_terrain": z_terrains,
            "object": {
                "fill_ter": "t_region_groundcover",
                "rows": rows,
            }
        }));
    }

    write_json(path, data)
}

pub fn write_nested_mapgen_file(
    path: &PathBuf,
    om_terrain: &str,
    width: usize,
    height: usize,
) -> Result<(), Error> {
    let rows: Vec<String> = (0..height)
        .map(|_| cdda_lib::DEFAULT_CELL_CHARACTER.to_string().repeat(width))
        .collect();

    let data = json!([
        {
            "type": "mapgen",
            "method": "json",
            "nested_mapgen_id": om_terrain,
            "object": {
                "mapgensize": [width, height],
                "fill_ter": "t_region_groundcover",
                "rows": rows,
            }
        }
    ]);

    write_json(path, data)
}

fn write_json(path: &PathBuf, value: impl Into<Value>) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, serde_json::to_string_pretty(&value.into())?)?;
    Ok(())
}

pub fn viewer_save_path(dir: &PathBuf, name: &str) -> PathBuf {
    dir.join(format!("{name}.json"))
}

pub fn project_is_viewer(project: &Project) -> bool {
    matches!(project.project_type, ProjectType::MapViewer(_))
}

pub fn default_om_id(name: &str) -> CDDAIdentifier {
    CDDAIdentifier(name.to_string())
}
