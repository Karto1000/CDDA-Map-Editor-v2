use crate::app_data::SelectableTileset;
use crate::tileset::fallback::{FALLBACK_TILE_MAPPING, FallbackSpriteIndex};
use crate::tileset::sprites::{FgBgIds, SingleSprite, Sprite};
use crate::tileset::tile_config::{
    AdditionalTile, AdditionalTileId, SpriteIndex, TileConfig, TileEntry,
};
use cdda_lib::types::CDDAIdentifier;
use derive_more::Deref;
use glam::UVec2;
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Debug;
use std::io::Read;
use std::range::Range;

pub trait TilesetDirectoryDescriptor: Debug + Send + Sync {
    fn get_size_of_texture(&self, filename: &str) -> Result<UVec2, anyhow::Error>;
    fn get_tile_config(&self) -> Result<TileConfig, anyhow::Error>;
    fn get_textures(
        &self,
        tile_config: &TileConfig,
    ) -> Result<Vec<TilesheetTextureImage>, anyhow::Error>;
}

#[derive(Debug, Default)]
pub struct IdRanges {
    mapping: Vec<(Range<u32>, String)>,
}

impl IdRanges {
    pub fn add(&mut self, range: Range<u32>, texture_name: String) {
        self.mapping.push((range, texture_name));
        self.mapping.sort_by(|v1, v2| v1.0.start.cmp(&v2.0.start));
    }
}

#[derive(Deref, Clone, Debug, Deserialize, Default, Eq, PartialEq, Hash)]
#[deref(forward)]
pub struct TilesheetCDDAId(pub CDDAIdentifier);

#[derive(Debug)]
pub struct Tileset {
    name: SelectableTileset,
    tile_lookup: HashMap<TilesheetCDDAId, Sprite>,
    fallback_lookup: HashMap<String, FallbackSpriteIndex>,
    tile_config: TileConfig,
    id_map: IdRanges,
    directory_descriptor: Box<dyn TilesetDirectoryDescriptor>,
}

pub struct TilesheetTextureImage {
    pub file: Box<dyn Read + Send>,
    pub name: String,
}

impl Tileset {
    pub fn new(
        name: SelectableTileset,
        directory_descriptor: impl TilesetDirectoryDescriptor + 'static,
    ) -> Result<Self, anyhow::Error> {
        let mut tile_lookup: HashMap<TilesheetCDDAId, Sprite> = HashMap::new();
        let mut fallback_lookup = HashMap::new();

        let tile_config = directory_descriptor.get_tile_config()?;
        let mut id_map = IdRanges::default();

        let start_index: u32 = 0;
        for tilesheets in tile_config.tilesheets.iter() {
            let texture_size = directory_descriptor.get_size_of_texture(&tilesheets.file)?;

            let textures_in_row = texture_size.x
                / tilesheets
                    .sprite_width
                    .unwrap_or(tile_config.tile_info.width);
            let textures_in_column = texture_size.y
                / tilesheets
                    .sprite_height
                    .unwrap_or(tile_config.tile_info.height);
            let lasts_for: u32 = textures_in_row * textures_in_column;

            id_map.add(Range::from(start_index..lasts_for), tilesheets.file.clone());

            for ascii_group in tilesheets.ascii.iter() {
                for (character, offset) in FALLBACK_TILE_MAPPING {
                    fallback_lookup.insert(
                        format!("{}_{}", character, ascii_group.color),
                        FallbackSpriteIndex(ascii_group.offset as u32 + offset.0),
                    );
                }
            }

            for tile in tilesheets.tiles.iter() {
                let is_multitile = tile.multitile && !tile.additional_tiles.is_empty();

                if !is_multitile {
                    tile.id.for_each(|id| {
                        tile_lookup.insert(
                            id.clone(),
                            Sprite::Single(SingleSprite {
                                ids: FgBgIds::new(tile.fg.clone(), tile.bg.clone()),
                                animated: tile.animated,
                                rotates: tile.rotates.unwrap_or(false),
                            }),
                        );
                    });
                }

                if is_multitile {
                    tile.id.for_each(|id| {
                        tile_lookup.insert(
                            id.clone(),
                            Self::get_sprite_from_additional_tiles(tile, &tile.additional_tiles)
                                .unwrap(),
                        );
                    });
                }
            }
        }

        Ok(Self {
            tile_lookup,
            tile_config,
            fallback_lookup,
            name,
            id_map,
            directory_descriptor: Box::new(directory_descriptor),
        })
    }

    pub fn get_textures(&self) -> Result<Vec<TilesheetTextureImage>, anyhow::Error> {
        self.directory_descriptor.get_textures(&self.tile_config)
    }

    pub fn get_name(&self) -> &SelectableTileset {
        &self.name
    }

    fn get_sprite_from_additional_tiles(
        tile: &TileEntry,
        additional_tiles: &Vec<AdditionalTile>,
    ) -> Result<Sprite, anyhow::Error> {
        let mut additional_tile_ids: HashMap<AdditionalTileId, SingleSprite> = HashMap::new();

        for additional_tile in additional_tiles {
            additional_tile_ids.insert(
                additional_tile.id.clone(),
                SingleSprite {
                    ids: FgBgIds::new(additional_tile.fg.clone(), additional_tile.bg.clone()),
                    rotates: additional_tile.rotates.unwrap_or(false),
                    animated: additional_tile.animated,
                },
            );
        }

        Ok(Sprite::Multitile {
            fallback: SingleSprite {
                ids: FgBgIds::new(tile.fg.clone(), tile.bg.clone()),
                rotates: tile.rotates.unwrap_or(false),
                animated: tile.animated,
            },
            edge: additional_tile_ids.remove(&AdditionalTileId::Edge),
            corner: additional_tile_ids.remove(&AdditionalTileId::Corner),
            center: additional_tile_ids.remove(&AdditionalTileId::Center),
            t_connection: additional_tile_ids.remove(&AdditionalTileId::TConnection),
            end_piece: additional_tile_ids.remove(&AdditionalTileId::EndPiece),
            unconnected: additional_tile_ids.remove(&AdditionalTileId::Unconnected),
            broken: additional_tile_ids.remove(&AdditionalTileId::Broken),
            open: additional_tile_ids.remove(&AdditionalTileId::Open),
        })
    }

    pub fn get_sprite(&self, id: &TilesheetCDDAId) -> Option<&Sprite> {
        self.tile_lookup.get(id)
    }

    fn get_tilesheet_texture_from_id(index: SpriteIndex) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {}
