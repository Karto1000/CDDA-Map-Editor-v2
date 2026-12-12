use crate::format::LoadError::JsonError;
use crate::format::{Load, LoadError};
use anyhow::{Error, anyhow};
use program_core::app_data::SavedData;
use program_core::tileset::data::FALLBACK_TILE_MAPPING;
use program_core::tileset::legacy_tileset::data::{
    LegacyTileConfig, Spritesheet, get_multitile_sprite_from_additional_tiles,
    to_weighted_vec,
};
use program_core::tileset::legacy_tileset::{FallbackSpriteIndex, Tilesheet};
use program_core::tileset::{FgBgIds, SingleSprite, Sprite};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::PathBuf;

pub struct LegacyTilesheetLoader {
    config: LegacyTileConfig,
}

impl LegacyTilesheetLoader {
    pub fn new(config: LegacyTileConfig) -> Self {
        Self { config }
    }
}

pub struct TileConfigLoader {
    pub path: PathBuf,
}

impl TileConfigLoader {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Load<LegacyTileConfig> for TileConfigLoader {
    fn load(&mut self) -> Result<LegacyTileConfig, LoadError> {
        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        serde_json::from_reader(reader).map_err(|e| JsonError(e))
    }
}

impl Load<Tilesheet> for LegacyTilesheetLoader {
    fn load(&mut self) -> Result<Tilesheet, LoadError> {
        let mut id_map = HashMap::new();
        let mut fallback_map = HashMap::new();

        let mut normal_spritesheets = vec![];
        let mut fallback_spritesheet = None;

        for spritesheet in self.config.spritesheets.iter() {
            match spritesheet {
                Spritesheet::Normal(n) => normal_spritesheets.push(n),
                Spritesheet::Fallback(f) => fallback_spritesheet = Some(f),
            }
        }

        for spritesheet in normal_spritesheets {
            for tile in spritesheet.tiles.iter() {
                let is_multitile = tile.multitile.unwrap_or_else(|| false)
                    && tile.additional_tiles.is_some();

                if !is_multitile {
                    let fg = to_weighted_vec(tile.fg.clone());
                    let bg = to_weighted_vec(tile.bg.clone());

                    tile.id.for_each(|id| {
                        id_map.insert(
                            id.clone(),
                            Sprite::Single(SingleSprite {
                                ids: FgBgIds::new(fg.clone(), bg.clone()),
                                animated: tile.animated.unwrap_or(false),
                                rotates: tile.rotates.unwrap_or(false),
                            }),
                        );
                    });
                }

                if is_multitile {
                    let additional_tiles = match &tile.additional_tiles {
                        None => unreachable!(),
                        Some(t) => t,
                    };

                    tile.id.for_each(|id| {
                        id_map.insert(
                            id.clone(),
                            get_multitile_sprite_from_additional_tiles(
                                tile,
                                additional_tiles,
                            )
                            .unwrap(),
                        );
                    });
                }
            }
        }

        let fallback_spritesheet =
            fallback_spritesheet.expect("Fallback spritesheet to exist");

        for ascii_group in fallback_spritesheet.ascii.iter() {
            for (character, offset) in FALLBACK_TILE_MAPPING {
                fallback_map.insert(
                    format!("{}_{}", character, ascii_group.color),
                    FallbackSpriteIndex(ascii_group.offset as u32 + offset.0),
                );
            }
        }

        Ok(Tilesheet {
            id_map,
            fallback_map,
        })
    }
}

impl Load<LegacyTileConfig> for LegacyTilesheetConfigLoader {
    fn load(&mut self) -> Result<LegacyTileConfig, LoadError> {
        let config_path = self.tileset_path.join("tile_config.json");

        let mut buffer = vec![];
        File::open(config_path)?.read_to_end(&mut buffer)?;

        Ok(serde_json::from_slice::<LegacyTileConfig>(&buffer)
            .map_err(|e| anyhow!("{:?}", e))?)
    }
}

pub struct LegacyTilesheetConfigLoader {
    pub(crate) tileset_path: PathBuf,
}

impl LegacyTilesheetConfigLoader {
    pub fn new(tileset_path: PathBuf) -> Self {
        Self { tileset_path }
    }

    pub fn load_value(&mut self) -> Result<Value, Error> {
        let legacy_tilesheet =
            <LegacyTilesheetConfigLoader as Load<LegacyTileConfig>>::load(self);

        match legacy_tilesheet {
            Ok(v) => Ok(serde_json::to_value(v)?),
            Err(e) => {
                anyhow::bail!(e);
            },
        }
    }
}

pub fn load_tilesheet(
    saved_data: &SavedData,
) -> Result<Option<Tilesheet>, Error> {
    let tileset = match &saved_data.config.selected_tileset {
        None => return Ok(None),
        Some(t) => t.clone(),
    };

    let cdda_path = match &saved_data.config.cdda_path {
        None => return Ok(None),
        Some(p) => p.clone(),
    };

    let config_path = cdda_path
        .join("gfx")
        .join(&tileset)
        .join("tile_config.json");

    let mut tile_config_loader = TileConfigLoader::new(config_path);
    let config = tile_config_loader.load()?;

    let mut tilesheet_loader = LegacyTilesheetLoader::new(config);
    let tilesheet = tilesheet_loader.load()?;

    Ok(Some(tilesheet))
}
