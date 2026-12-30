use crate::app_data::SelectableTileset;
use crate::tileset::fallback::{FALLBACK_TILE_MAPPING, FallbackSpriteIndex};
use crate::tileset::sprites::{FgBgIds, SingleSprite, Sprite};
use crate::tileset::tile_config::{AdditionalTile, AdditionalTileId, TileConfig, TileEntry};
use cdda_lib::types::CDDAIdentifier;
use derive_more::Deref;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Deref, Clone, Debug, Deserialize, Default, Eq, PartialEq, Hash)]
#[deref(forward)]
pub struct TilesheetCDDAId(pub CDDAIdentifier);

#[derive(Debug, Default)]
pub struct Tileset {
    name: SelectableTileset,
    tile_lookup: HashMap<TilesheetCDDAId, Sprite>,
    fallback_lookup: HashMap<String, FallbackSpriteIndex>,
    tile_config: TileConfig,
}

impl Tileset {
    pub fn new(name: SelectableTileset, tile_config: TileConfig) -> Self {
        let mut tile_lookup: HashMap<TilesheetCDDAId, Sprite> = HashMap::new();
        let mut fallback_lookup = HashMap::new();

        for tilesheets in tile_config.tilesheets.iter() {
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

        Self {
            tile_lookup,
            tile_config,
            fallback_lookup,
            name,
        }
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

    pub fn get_texture_paths(&self, cdda_path: &Path) -> Option<Vec<PathBuf>> {
        Some(
            self.tile_config
                .tilesheets
                .iter()
                .map(|ts| {
                    cdda_path
                        .join("gfx")
                        .join(self.name.to_string().clone())
                        .join(ts.file.clone())
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {}
