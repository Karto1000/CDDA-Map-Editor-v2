use crate::format::{Load, FormatError};
use crate::saved_data::ProgramDataLoader;
use anyhow::{Error, anyhow};
use cdda_lib::types::{CDDAIdentifier, ImportCDDAObject, MeabyVec};
use crossbeam_channel::unbounded;
use directories::ProjectDirs;
use glam::UVec2;
use log::{debug, error, info, warn};
use program_core::app_data::SavedData;
use program_core::cdda_data::CDDAJsonEntry;
use program_core::cdda_data::furniture::CDDAFurnitureIntermediate;
use program_core::cdda_data::monster_group::CDDAMonsterGroupIntermediate;
use program_core::cdda_data::region_settings::CDDARegionSettings;
use program_core::cdda_data::store::CDDAData;
use program_core::cdda_data::terrain::CDDATerrainIntermediate;
use program_core::cdda_data::vehicle_parts::CDDAVehiclePartIntermediate;
use program_core::cdda_data::vehicles::CDDAVehicleIntermediate;
use program_core::map::Overmap;
use program_core::map::map_data::{CDDAMapDataIntermediate, OmTerrain};
use program_core::map::overmap::{
    CDDAOvermapLocationIntermediate, CDDAOvermapSpecialIntermediate, CDDAOvermapTerrainIntermediate,
};
use program_core::palette::{CDDAPalette, CDDAPaletteIntermediate};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::thread::spawn;
use std::{fs, io};
use walkdir::WalkDir;

pub fn parse_json_entries(path: &Path) -> Result<Vec<CDDAJsonEntry>, Error> {
    info!("Reading and parsing json file at {}", path.display());
    let reader = BufReader::new(File::open(path)?);

    let des = match serde_json::from_reader::<BufReader<File>, Vec<CDDAJsonEntry>>(reader) {
        Ok(des) => des,
        Err(e) => {
            warn!("Failed to deserialize {}, error: {}", path.display(), e);
            return Err(anyhow!(e));
        },
    };

    Ok(des)
}

#[derive(Default)]
pub struct IntermediateCDDAJsonData {
    pub intermediate_map_data: Vec<CDDAMapDataIntermediate>,
    pub intermediate_region_settings: HashMap<CDDAIdentifier, CDDARegionSettings>,
    pub intermediate_palettes: HashMap<CDDAIdentifier, CDDAPaletteIntermediate>,
    pub intermediate_vehicles: HashMap<CDDAIdentifier, CDDAVehicleIntermediate>,
    pub intermediate_vehicle_parts: HashMap<CDDAIdentifier, CDDAVehiclePartIntermediate>,
    pub intermediate_terrains: HashMap<CDDAIdentifier, CDDATerrainIntermediate>,
    pub intermediate_furnitures: HashMap<CDDAIdentifier, CDDAFurnitureIntermediate>,
    pub intermediate_overmap_locations: HashMap<CDDAIdentifier, CDDAOvermapLocationIntermediate>,
    pub intermediate_overmap_terrains: HashMap<CDDAIdentifier, CDDAOvermapTerrainIntermediate>,
    pub intermediate_overmap_specials: HashMap<CDDAIdentifier, CDDAOvermapSpecialIntermediate>,
    pub intermediate_monster_groups: HashMap<CDDAIdentifier, CDDAMonsterGroupIntermediate>,
}

pub fn set_intermediate_data_from_json_entries(
    intermediate_data: &mut IntermediateCDDAJsonData,
    path: &Path,
    deserialized_entries: Vec<CDDAJsonEntry>,
) -> Result<(), Error> {
    for des_entry in deserialized_entries {
        match des_entry {
            CDDAJsonEntry::Mapgen(mapgen) => {
                intermediate_data.intermediate_map_data.push(mapgen);
            },
            CDDAJsonEntry::RegionSettings(rs) => {
                debug!("Found Region setting {} in {}", rs.id, path.display());

                let id = rs.id.clone();
                let mut region_settings: CDDARegionSettings = rs.into();
                region_settings.source = Some(path.to_path_buf());

                intermediate_data
                    .intermediate_region_settings
                    .insert(id, region_settings);
            },
            CDDAJsonEntry::Palette(mut p) => {
                debug!("Found Palette {} in {}", p.id, path.display());

                p.source = Some(path.to_path_buf());

                intermediate_data
                    .intermediate_palettes
                    .insert(p.id.clone(), p);
            },
            CDDAJsonEntry::Terrain(terrain) => {
                for ident in terrain.id.clone().into_vec() {
                    debug!("Found Terrain entry {} in {}", &ident, path.display());

                    let mut clone = terrain.clone();
                    clone.id = MeabyVec::Single(ident.clone());
                    clone.source = Some(path.to_path_buf());

                    intermediate_data.intermediate_terrains.insert(ident, clone);
                }
            },
            CDDAJsonEntry::Furniture(furniture) => {
                for ident in furniture.id.clone().into_vec() {
                    debug!("Found Furniture entry {} in {}", &ident, path.display());

                    let mut clone = furniture.clone();
                    clone.id = MeabyVec::Single(ident.clone());
                    clone.source = Some(path.to_path_buf());

                    intermediate_data
                        .intermediate_furnitures
                        .insert(ident, clone);
                }
            },
            CDDAJsonEntry::MonsterGroup(group) => {
                for ident in group.id.clone().into_vec() {
                    debug!("Found MonsterGroup entry {} in {}", ident, path.display());

                    let mut clone = group.clone();
                    clone.id = MeabyVec::Single(ident.clone());
                    clone.source = Some(path.to_path_buf());

                    intermediate_data
                        .intermediate_monster_groups
                        .insert(ident, clone);
                }
            },
            CDDAJsonEntry::OvermapLocation(location) => {
                for ident in location.id.clone().into_vec() {
                    debug!(
                        "Found OvermapLocation entry {} in {}",
                        &ident,
                        path.display()
                    );

                    let mut clone = location.clone();
                    clone.id = MeabyVec::Single(ident.clone());
                    clone.source = Some(path.to_path_buf());

                    intermediate_data
                        .intermediate_overmap_locations
                        .insert(ident, clone);
                }
            },
            CDDAJsonEntry::OvermapTerrain(terrain) => {
                for ident in terrain.id.clone().into_vec() {
                    debug!(
                        "Found OvermapTerrain entry {} in {}",
                        &ident,
                        path.display()
                    );

                    let mut clone = terrain.clone();
                    clone.id = MeabyVec::Single(ident.clone());
                    clone.source = Some(path.to_path_buf());

                    intermediate_data
                        .intermediate_overmap_terrains
                        .insert(ident, clone);
                }
            },
            CDDAJsonEntry::OvermapSpecial(s) => {
                for ident in s.id.clone().into_vec() {
                    debug!(
                        "Found OvermapSpecial entry {} in {}",
                        &ident,
                        path.display()
                    );

                    let mut clone = s.clone();
                    clone.id = MeabyVec::Single(ident.clone());
                    clone.source = Some(path.to_path_buf());

                    intermediate_data
                        .intermediate_overmap_specials
                        .insert(ident, clone);
                }
            },
            CDDAJsonEntry::Vehicle(v) => {
                for ident in v.id.clone().into_vec() {
                    debug!("Found Vehicle entry {} in {}", &ident, path.display());

                    let mut clone = v.clone();
                    clone.id = MeabyVec::Single(ident.clone());
                    clone.source = Some(path.to_path_buf());

                    intermediate_data.intermediate_vehicles.insert(ident, clone);
                }
            },
            CDDAJsonEntry::VehiclePart(vp) => {
                for ident in vp.id.clone().into_vec() {
                    debug!("Found VehiclePart entry {} in {}", &ident, path.display());

                    let mut clone = vp.clone();
                    clone.id = MeabyVec::Single(ident.clone());
                    clone.source = Some(path.to_path_buf());

                    intermediate_data
                        .intermediate_vehicle_parts
                        .insert(ident, clone);
                }
            },
            _ => {
                debug!("Unused JSON entry in {}", path.display());
            },
        }
    }

    Ok(())
}

pub fn replace_data_in_cdda_data(
    cdda_data: &mut CDDAData,
    intermediate_data: IntermediateCDDAJsonData,
) -> Result<(), Error> {
    for mapgen in intermediate_data.intermediate_map_data {
        if let Some(om_terrain) = mapgen.om_terrain.clone() {
            match om_terrain {
                OmTerrain::Single(id) => {
                    let mut map_data_collection: Overmap = mapgen.try_into()?;

                    cdda_data.map_data.insert(
                        CDDAIdentifier(id.clone()),
                        map_data_collection
                            .maps
                            .remove(&UVec2::ZERO.into())
                            .unwrap(),
                    );
                },
                OmTerrain::Duplicate(duplicate) => {
                    let map_data_collection: Overmap = mapgen.try_into()?;

                    for id in duplicate.iter() {
                        cdda_data.map_data.insert(
                            CDDAIdentifier(id.clone()),
                            map_data_collection
                                .maps
                                .get(&UVec2::ZERO.into())
                                .unwrap()
                                .clone(),
                        );
                    }
                },
                OmTerrain::Nested(nested) => {
                    let map_data_collection: Overmap = mapgen.try_into()?;

                    for (coords, map_data) in map_data_collection.maps {
                        let om_terrain = nested
                            .get(coords.y as usize)
                            .unwrap()
                            .get(coords.x as usize)
                            .unwrap()
                            .clone();

                        cdda_data
                            .map_data
                            .insert(CDDAIdentifier(om_terrain), map_data);
                    }
                },
            }
        } else if let Some(nested_mapgen) = mapgen.nested_mapgen_id.clone() {
            let mut map_data_collection: Overmap = mapgen.try_into()?;

            cdda_data.map_data.insert(
                nested_mapgen.clone(),
                map_data_collection
                    .maps
                    .remove(&UVec2::ZERO.into())
                    .unwrap(),
            );
        } else if let Some(update_mapgen) = mapgen.update_mapgen_id.clone() {
            let mut map_data_collection: Overmap = mapgen.try_into()?;

            cdda_data.map_data.insert(
                update_mapgen.clone(),
                map_data_collection
                    .maps
                    .remove(&UVec2::ZERO.into())
                    .unwrap(),
            );
        }
    }

    for (id, region_setting) in intermediate_data.intermediate_region_settings {
        cdda_data.region_settings.insert(id, region_setting);
    }

    for (id, palette) in intermediate_data.intermediate_palettes {
        let palette: CDDAPalette = palette.into();
        cdda_data.palettes.insert(id, palette);
    }

    for (id, terrain) in &intermediate_data.intermediate_terrains {
        cdda_data.terrain.insert(
            id.clone(),
            terrain
                .calculate_copy(&intermediate_data.intermediate_terrains)
                .into(),
        );
    }

    for (id, furniture) in &intermediate_data.intermediate_furnitures {
        cdda_data.furniture.insert(
            id.clone(),
            furniture
                .calculate_copy(&intermediate_data.intermediate_furnitures)
                .into(),
        );
    }

    for (id, monster_group) in &intermediate_data.intermediate_monster_groups {
        cdda_data.monster_groups.insert(
            id.clone(),
            monster_group
                .calculate_copy(&intermediate_data.intermediate_monster_groups)
                .into(),
        );
    }

    for (id, overmap_location) in &intermediate_data.intermediate_overmap_locations {
        cdda_data.overmap_locations.insert(
            id.clone(),
            overmap_location
                .calculate_copy(&intermediate_data.intermediate_overmap_locations)
                .into(),
        );
    }

    for (id, overmap_terrain) in &intermediate_data.intermediate_overmap_terrains {
        cdda_data.overmap_terrains.insert(
            id.clone(),
            overmap_terrain
                .calculate_copy(&intermediate_data.intermediate_overmap_terrains)
                .into(),
        );
    }

    for (id, overmap_special) in &intermediate_data.intermediate_overmap_specials {
        cdda_data.overmap_specials.insert(
            id.clone(),
            overmap_special
                .calculate_copy(&intermediate_data.intermediate_overmap_specials)
                .into(),
        );
    }

    for (id, vehicle) in &intermediate_data.intermediate_vehicles {
        cdda_data.vehicles.insert(
            id.clone(),
            vehicle
                .calculate_copy(&intermediate_data.intermediate_vehicles)
                .into(),
        );
    }

    for (id, vehicle_part) in &intermediate_data.intermediate_vehicle_parts {
        cdda_data.vehicle_parts.insert(
            id.clone(),
            vehicle_part
                .calculate_copy(&intermediate_data.intermediate_vehicle_parts)
                .into(),
        );
    }

    Ok(())
}

pub struct CDDADataLoader {
    pub json_path: PathBuf,
}

impl CDDADataLoader {
    pub fn new(path: PathBuf) -> Self {
        Self { json_path: path }
    }
}

impl Load<CDDAData> for CDDADataLoader {
    fn load(&mut self) -> Result<CDDAData, FormatError> {
        let mut cdda_data = CDDAData::default();
        cdda_data.add_hardcoded_map_data();

        let (tx, rx) = unbounded();

        let data_path = self.json_path.clone();
        let reader = spawn(move || {
            let walkdir = WalkDir::new(data_path);

            for entry in walkdir {
                let entry = match entry {
                    Ok(e) => e,
                    Err(e) => {
                        error!("Error while reading CDDA data {}", e);
                        continue;
                    },
                };

                let path = entry.path().to_path_buf();
                let extension = match path.extension() {
                    None => {
                        debug!(
                            "Skipping entry {:?} because it does not have an extension",
                            entry.path()
                        );
                        continue;
                    },
                    Some(e) => e,
                };

                if extension != "json" {
                    debug!("Skipping {:?} because it is not a json file", entry.path());
                    continue;
                }

                let buf = match fs::read(path.clone()) {
                    Ok(b) => b,
                    Err(e) => {
                        error!("Error while reading file at {:?} into buffer; {}", path, e);
                        continue;
                    },
                };
                tx.send((buf, path)).expect("Not Possible");
            }
        });

        let consumer = spawn(move || {
            let mut intermediate_data = IntermediateCDDAJsonData::default();

            while let Ok((mut contents, path)) = rx.recv() {
                let entries =
                    match simd_json::from_slice::<Vec<CDDAJsonEntry>>(contents.as_mut_slice()) {
                        Ok(v) => v,
                        Err(e) => {
                            error!("Error while parsing CDDA data {}", e);
                            continue;
                        },
                    };

                match set_intermediate_data_from_json_entries(
                    &mut intermediate_data,
                    path.as_path(),
                    entries,
                ) {
                    Ok(_) => {},
                    Err(e) => {
                        error!("Error while setting intermediate_data {}", e);
                        continue;
                    },
                }
            }

            intermediate_data
        });

        reader
            .join()
            .map_err(|_| FormatError::Other(anyhow!("File reader thread panicked")))?;

        let intermediate_data = consumer
            .join()
            .map_err(|_| FormatError::Other(anyhow!("Data parser thread panicked")))?;

        debug!("Performing transformations on intermediate data");
        replace_data_in_cdda_data(&mut cdda_data, intermediate_data)?;

        Ok(cdda_data)
    }

    // fn load(&mut self) -> Result<CDDAData, LoadError> {
    //     let walkdir = WalkDir::new(&self.json_path);
    //
    //     let mut cdda_data = CDDAData::default();
    //     cdda_data.add_hardcoded_map_data();
    //
    //     let mut intermediate_data = IntermediateCDDAJsonData::default();
    //
    //     for entry in walkdir {
    //         let entry = entry.map_err(|e| e.into_io_error().unwrap())?;
    //
    //         let path = entry.path();
    //         let extension = match path.extension() {
    //             None => {
    //                 info!(
    //                     "Skipping entry {:?} because it does not have an extension",
    //                     entry.path()
    //                 );
    //                 continue;
    //             },
    //             Some(e) => e,
    //         };
    //
    //         if extension != "json" {
    //             info!("Skipping {:?} because it is not a json file", entry.path());
    //             continue;
    //         }
    //
    //         let deserialized_entries = match parse_json_entries(&path) {
    //             Ok(d) => d,
    //             Err(_) => continue,
    //         };
    //
    //         set_intermediate_data_from_json_entries(
    //             &mut intermediate_data,
    //             &path,
    //             deserialized_entries,
    //         )?;
    //     }
    //
    //     replace_data_in_cdda_data(&mut cdda_data, intermediate_data)?;
    //
    //     Ok(cdda_data)
    // }
}

pub fn load_cdda_json_data(
    cdda_path: &Path,
    json_data_path: impl Into<PathBuf>,
) -> Result<CDDAData, FormatError> {
    let mut data_loader = CDDADataLoader {
        json_path: cdda_path.to_path_buf().join(json_data_path.into()),
    };

    data_loader.load()
}

pub fn get_selectable_tilesets(cdda_dir: &Path) -> io::Result<Vec<String>> {
    let mut tilesets = Vec::new();

    for entry in fs::read_dir(cdda_dir.join("gfx"))? {
        let entry = entry?;

        if entry.file_type()?.is_dir() {
            let filename = match entry.file_name().into_string() {
                Ok(n) => n,
                Err(s) => {
                    warn!("Could not convert OsStr {:?} to String", s);
                    continue;
                },
            };
            tilesets.push(filename);
        }
    }

    Ok(tilesets)
}

pub fn get_saved_editor_data() -> Result<SavedData, Error> {
    let project_dir = ProjectDirs::from("", "", "CDDA Map Editor");

    let directory_path = match project_dir {
        None => {
            warn!(
                "No valid project directory found, creating data folder application directory instead"
            );
            std::env::current_dir()?
        },
        Some(dir) => {
            let local_dir = dir.data_local_dir();
            info!(
                "Got Path for CDDA-Map-Editor config directory at {:?}",
                local_dir
            );
            local_dir.to_path_buf()
        },
    };

    if !fs::exists(&directory_path).expect("IO Error to not occur") {
        info!(
            "Created CDDA-Map-Editor config directory at {:?}",
            directory_path
        );
        fs::create_dir_all(&directory_path)?;
    }

    let config_file_path = directory_path.join("config.json");
    let config_exists = fs::exists(&config_file_path).expect("IO Error to not occur");

    let config = match config_exists {
        true => {
            info!("Reading config.json file");
            let editor_data_loader = ProgramDataLoader {
                path: directory_path.clone(),
            };

            let data = match editor_data_loader.load() {
                Ok(d) => {
                    info!("config.json file successfully read and parsed");
                    d
                },
                Err(e) => {
                    error!("{}", e.to_string());
                    info!("Error while reading config.json file, recreating file");

                    let mut default_editor_data = SavedData::default();
                    default_editor_data.config.config_path = directory_path.clone();

                    let serialized = serde_json::to_string_pretty(&default_editor_data)
                        .expect("Serialization to not fail");
                    fs::write(&config_file_path, serialized)
                        .expect("Directory path to config to have been created");
                    default_editor_data
                },
            };

            data
        },
        false => {
            info!("config.json file does not exist");
            info!("Creating config.json file with default data");

            let mut default_editor_data = SavedData::default();
            default_editor_data.config.config_path = directory_path.clone();

            let serialized = serde_json::to_string_pretty(&default_editor_data)
                .expect("Serialization to not fail");
            fs::write(&config_file_path, serialized)
                .expect("Directory path to config to have been created");
            default_editor_data
        },
    };

    Ok(config)
}

#[cfg(test)]
mod tests {
    use crate::cdda_json::CDDADataLoader;
    use crate::format::Load;
    use std::path::PathBuf;
    use std::time::Instant;

    const CDDA_TEST_JSON_PATH: &'static str = r"C:\Users\Kartoffelbauer\Documents\dda\game0";

    #[test]
    fn test_load_cdda_data() {
        let mut data_loader = CDDADataLoader {
            json_path: PathBuf::from(CDDA_TEST_JSON_PATH),
        };

        let start = Instant::now();
        data_loader.load().expect("Loading to not fail");
        let elapsed = start.elapsed();
        println!("Load time: {:?}", elapsed);
    }
}
