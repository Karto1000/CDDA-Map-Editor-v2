//! The loaded CDDA json data as a domain store.
//!
//! Was `Mutex<Option<DeserializedCDDAJsonData>>` behind a Tauri state handle;
//! the loader that produces it lives in `program_io::cdda_json`.
use super::*;
use crate::cdda_data::furniture::CDDAFurniture;
use crate::cdda_data::item::CDDAItemGroup;
use crate::cdda_data::monster::CDDAMonster;
use crate::cdda_data::monster_group::CDDAMonsterGroup;
use crate::cdda_data::region_settings::CDDARegionSettings;
use crate::cdda_data::terrain::CDDATerrain;
use crate::cdda_data::vehicle_parts::CDDAVehiclePart;
use crate::cdda_data::vehicles::CDDAVehicle;
use crate::map::MapGen;
use crate::map::overmap::{
    CDDAOvermapLocation, CDDAOvermapSpecial, CDDAOvermapTerrain,
};
use crate::palette::CDDAPalette;
use cdda_lib::types::{CDDAIdentifier, DistributionInner};
use cdda_lib::{DEFAULT_REGION_SETTING_ENTRY, NULL_FURNITURE, NULL_TERRAIN};
use rand::Rng;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use thiserror::Error;

#[derive(Default, Serialize, Clone)]
pub struct CddaData {
    pub palettes: HashMap<CDDAIdentifier, CDDAPalette>,
    pub map_data: HashMap<CDDAIdentifier, MapGen>,
    pub region_settings: HashMap<CDDAIdentifier, CDDARegionSettings>,
    pub terrain: HashMap<CDDAIdentifier, CDDATerrain>,
    pub furniture: HashMap<CDDAIdentifier, CDDAFurniture>,
    pub item_groups: HashMap<CDDAIdentifier, CDDAItemGroup>,
    pub overmap_locations: HashMap<CDDAIdentifier, CDDAOvermapLocation>,
    pub overmap_terrains: HashMap<CDDAIdentifier, CDDAOvermapTerrain>,
    pub overmap_specials: HashMap<CDDAIdentifier, CDDAOvermapSpecial>,
    pub vehicles: HashMap<CDDAIdentifier, CDDAVehicle>,
    pub vehicle_parts: HashMap<CDDAIdentifier, CDDAVehiclePart>,
    pub monster_groups: HashMap<CDDAIdentifier, CDDAMonsterGroup>,
    pub monsters: HashMap<CDDAIdentifier, CDDAMonster>,
}

/// Cheap, log-friendly Debug: the stores are huge, so only counts are printed.
impl std::fmt::Debug for CddaData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CddaData")
            .field("palettes", &self.palettes.len())
            .field("map_data", &self.map_data.len())
            .field("region_settings", &self.region_settings.len())
            .field("terrain", &self.terrain.len())
            .field("furniture", &self.furniture.len())
            .field("item_groups", &self.item_groups.len())
            .field("overmap_locations", &self.overmap_locations.len())
            .field("overmap_terrains", &self.overmap_terrains.len())
            .field("overmap_specials", &self.overmap_specials.len())
            .field("vehicles", &self.vehicles.len())
            .field("vehicle_parts", &self.vehicle_parts.len())
            .field("monster_groups", &self.monster_groups.len())
            .field("monsters", &self.monsters.len())
            .finish()
    }
}

#[derive(Debug, Error)]
pub enum GetConnectGroupsError {
    #[error("Terrain for {0} does not exist")]
    NoTerrain(CDDAIdentifier),

    #[error("Furniture for {0} does not exist")]
    NoFurniture(CDDAIdentifier),

    #[error("CDDA entry with id {0} does not have any connect groups")]
    NoConnectGroups(CDDAIdentifier),
}

#[derive(Debug, Error)]
pub enum GetFlagsError {
    #[error("Terrain for {0} does not exist")]
    NoTerrain(CDDAIdentifier),

    #[error("Furniture for {0} does not exist")]
    NoFurniture(CDDAIdentifier),

    #[error("CDDA entry with id {0} does not have any flags")]
    NoFlags(CDDAIdentifier),
}

#[derive(Debug, Error)]
pub enum GetConnectsToError {
    #[error("Terrain for {0} does not exist")]
    NoTerrain(CDDAIdentifier),

    #[error("Furniture for {0} does not exist")]
    NoFurniture(CDDAIdentifier),

    #[error("CDDA entry with id {0} does not have any connect to mappings")]
    NoConnectsTo(CDDAIdentifier),
}

impl CddaData {
    pub fn replace_possible_region_settings(
        &self,
        rng: &mut dyn Rng,
        id: CDDAIdentifier,
    ) -> CDDAIdentifier {
        match self
            .region_settings
            .get(&CDDAIdentifier(DEFAULT_REGION_SETTING_ENTRY.into()))
        {
            None => id,
            Some(settings) => replace_region_setting(rng, &id, settings),
        }
    }

    pub fn get_connect_groups(
        &self,
        id: CDDAIdentifier,
        layer: &TileLayer,
    ) -> Result<HashSet<CDDAIdentifier>, GetConnectGroupsError> {
        match layer {
            TileLayer::Terrain => {
                // TODO: Figure out what to do when terrain does not exist
                if id == CDDAIdentifier(NULL_TERRAIN.to_string()) {
                    return Ok(HashSet::new());
                };

                let id = self
                    .terrain
                    .get(&id)
                    .ok_or(GetConnectGroupsError::NoTerrain(id.clone()))?;

                Ok(id
                    .connect_groups
                    .clone()
                    .map(|cg| HashSet::from_iter(cg.into_vec()))
                    .unwrap_or_default())
            },
            TileLayer::Furniture => {
                if id == CDDAIdentifier(NULL_FURNITURE.to_string()) {
                    return Ok(HashSet::new());
                };

                let id = self
                    .furniture
                    .get(&id)
                    .ok_or(GetConnectGroupsError::NoFurniture(id.clone()))?;

                Ok(id
                    .connect_groups
                    .clone()
                    .map(|cg| HashSet::from_iter(cg.into_vec()))
                    .unwrap_or_default())
            },
            _ => Err(GetConnectGroupsError::NoConnectGroups(id.clone())),
        }
    }

    pub fn get_flags(
        &self,
        id: CDDAIdentifier,
        layer: &TileLayer,
    ) -> Result<Vec<String>, GetFlagsError> {
        match layer {
            TileLayer::Terrain => {
                if id == CDDAIdentifier(NULL_TERRAIN.to_string()) {
                    return Ok(vec![]);
                };

                let terrain = self
                    .terrain
                    .get(&id)
                    .ok_or(GetFlagsError::NoTerrain(id.clone()))?;

                Ok(terrain.flags.clone())
            },
            TileLayer::Furniture => {
                if id == CDDAIdentifier(NULL_FURNITURE.to_string()) {
                    return Ok(vec![]);
                };

                let furniture = self
                    .furniture
                    .get(&id)
                    .ok_or(GetFlagsError::NoFurniture(id.clone()))?;

                Ok(furniture.flags.clone())
            },
            _ => Err(GetFlagsError::NoFlags(id.clone())),
        }
    }

    pub fn get_connects_to(
        &self,
        id: CDDAIdentifier,
        layer: &TileLayer,
    ) -> Result<HashSet<CDDAIdentifier>, GetConnectsToError> {
        match layer {
            TileLayer::Terrain => {
                // TODO: Figure out what to do when terrain does not exist
                // TODO: Handle Season specific ids
                let id = self
                    .terrain
                    .get(&id)
                    .ok_or(GetConnectsToError::NoTerrain(id.clone()))?;

                Ok(id
                    .connects_to
                    .clone()
                    .map(|cg| HashSet::from_iter(cg.into_vec()))
                    .unwrap_or_default())
            },
            TileLayer::Furniture => {
                let id = self
                    .furniture
                    .get(&id)
                    .ok_or(GetConnectsToError::NoFurniture(id.clone()))?;
                Ok(id
                    .connects_to
                    .clone()
                    .map(|cg| HashSet::from_iter(cg.into_vec()))
                    .unwrap_or_default())
            },
            _ => Err(GetConnectsToError::NoConnectsTo(id.clone())),
        }
    }

    pub fn add_hardcoded_map_data(&mut self) {
        // TODO: Implement this
        // { "forest",           &mapgen_forest },
        // { "river_curved_not", &mapgen_river_curved_not },
        // { "river_straight",   &mapgen_river_straight },
        // { "river_curved",     &mapgen_river_curved },
        // { "subway_straight",    &mapgen_subway },
        // { "subway_curved",      &mapgen_subway },
        // { "subway_end",         &mapgen_subway },
        // { "subway_tee",         &mapgen_subway },
        // { "subway_four_way",    &mapgen_subway },
        // { "lake_shore", &mapgen_lake_shore },
        // { "ocean_shore", &mapgen_ocean_shore },
        // { "ravine_edge", &mapgen_ravine_edge },

        let mut forest = MapGen::default();
        forest.fill =
            Some(DistributionInner::Normal("t_region_groundcover".into()));
        self.map_data.insert("forest".into(), forest);

        let mut river_curved_not = MapGen::default();
        river_curved_not.fill =
            Some(DistributionInner::Normal("t_water".into()));
        self.map_data
            .insert("river_curved_not".into(), river_curved_not);

        let mut river_straight = MapGen::default();
        river_straight.fill = Some(DistributionInner::Normal("t_water".into()));
        self.map_data
            .insert("river_straight".into(), river_straight);

        let mut river_curved = MapGen::default();
        river_curved.fill = Some(DistributionInner::Normal("t_water".into()));
        self.map_data.insert("river_curved".into(), river_curved);

        let mut subway_straight = MapGen::default();
        subway_straight.fill = Some(DistributionInner::Normal("t_road".into()));
        self.map_data
            .insert("subway_straight".into(), subway_straight);

        let mut subway_curved = MapGen::default();
        subway_curved.fill = Some(DistributionInner::Normal("t_road".into()));
        self.map_data.insert("subway_curved".into(), subway_curved);

        let mut subway_end = MapGen::default();
        subway_end.fill = Some(DistributionInner::Normal("t_road".into()));
        self.map_data.insert("subway_end".into(), subway_end);

        let mut subway_tee = MapGen::default();
        subway_tee.fill = Some(DistributionInner::Normal("t_road".into()));
        self.map_data.insert("subway_tee".into(), subway_tee);

        let mut subway_four_way = MapGen::default();
        subway_four_way.fill = Some(DistributionInner::Normal("t_road".into()));
        self.map_data
            .insert("subway_four_way".into(), subway_four_way);

        let mut lake_shore = MapGen::default();
        lake_shore.fill = Some(DistributionInner::Normal("t_water".into()));
        self.map_data.insert("lake_shore".into(), lake_shore);

        let mut ocean_shore = MapGen::default();
        ocean_shore.fill = Some(DistributionInner::Normal("t_water".into()));
        self.map_data.insert("ocean_shore".into(), ocean_shore);

        let mut ravine_edge = MapGen::default();
        ravine_edge.fill = Some(DistributionInner::Normal("t_water".into()));
        self.map_data.insert("ravine_edge".into(), ravine_edge);
    }
}
