use crate::map::{MAX_MAP_DATA_SIZE, MappedCDDAId};
use crate::app_data::ZLevel;
use crate::{editor::MapEditor, viewer::MapViewer};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

pub type ProjectName = String;
pub type LoadedProjects = HashMap<ProjectName, Project>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectType {
    MapEditor(MapEditor),
    MapViewer(MapViewer),
}

impl ProjectType {
    pub fn maps(&self) -> &HashMap<ZLevel, crate::map::Overmap> {
        match self {
            ProjectType::MapEditor(me) => &me.overmaps,
            ProjectType::MapViewer(lv) => &lv.maps,
        }
    }

    pub fn maps_mut(&mut self) -> &mut HashMap<ZLevel, crate::map::Overmap> {
        match self {
            ProjectType::MapEditor(me) => &mut me.overmaps,
            ProjectType::MapViewer(lv) => &mut lv.maps,
        }
    }

    pub fn size(&self) -> glam::UVec2 {
        match self {
            ProjectType::MapEditor(me) => me.size,
            ProjectType::MapViewer(lv) => lv.size,
        }
    }

    pub fn is_editor(&self) -> bool {
        matches!(self, ProjectType::MapEditor(_))
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Project {
    pub name: String,
    pub project_type: ProjectType,
}

impl Project {
    pub fn new(name: String, project_type: ProjectType) -> Self {
        Self { name, project_type }
    }

    /// Where the map data of a fresh project of this size would live.
    pub fn default_save_path(dir: &std::path::Path, name: &str) -> PathBuf {
        dir.join(format!("{name}.json"))
    }

    pub fn map_at(
        &self,
        z: ZLevel,
        chunk: glam::UVec2,
    ) -> Option<&crate::map::MapGen> {
        self.project_type
            .maps()
            .get(&z)
            .and_then(|overmap| overmap.maps.get(&chunk))
    }

    pub fn map_at_mut(
        &mut self,
        z: ZLevel,
        chunk: glam::UVec2,
    ) -> Option<&mut crate::map::MapGen> {
        self.project_type
            .maps_mut()
            .get_mut(&z)
            .and_then(|overmap| overmap.maps.get_mut(&chunk))
    }

    /// Number of chunks in the project, used for progress reporting.
    pub fn chunk_count(&self) -> usize {
        self.project_type
            .maps()
            .values()
            .map(|overmap| overmap.maps.len())
            .sum()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedProject {
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TabType {
    MapEditor,
    LiveViewer,
}

#[derive(Debug, Clone)]
pub struct Tab {
    pub name: String,
    // TODO: Replace with project id struct
    pub project: String,
    pub tab_type: TabType,
}

#[derive(Debug, Clone)]
pub struct AdjacentTiles {
    pub top: Option<MappedCDDAId>,
    pub right: Option<MappedCDDAId>,
    pub bottom: Option<MappedCDDAId>,
    pub left: Option<MappedCDDAId>,
}

impl AdjacentTiles {
    pub fn none() -> Self {
        Self {
            top: None,
            right: None,
            bottom: None,
            left: None,
        }
    }
}

pub const MAX_PROJECT_SIZE: glam::UVec2 = MAX_MAP_DATA_SIZE;
