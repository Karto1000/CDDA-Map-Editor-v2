use crate::app_data::AppData;
use crate::tileset::sprites::{FgBgIds, SingleSprite, Sprite};
use crate::tileset::tile_config::{AdditionalTile, AdditionalTileId, TileConfig, TileEntry};
use cdda_lib::types::CDDAIdentifier;
use derive_more::Deref;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Deref, Clone, Debug, Deserialize, Default, Eq, PartialEq, Hash)]
#[deref(forward)]
pub struct TilesheetCDDAId(pub CDDAIdentifier);

#[derive(Debug)]
pub struct Tileset {
    name: String,
    tile_lookup: HashMap<TilesheetCDDAId, Sprite>,
    tile_config: TileConfig,
}

impl Tileset {
    pub fn new(name: impl Into<String>, tile_config: TileConfig) -> Self {
        let mut tile_lookup: HashMap<TilesheetCDDAId, Sprite> = HashMap::new();

        for tilesheets in tile_config.tilesheets.iter() {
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
            name: name.into()
        }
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

    pub fn get_texture_paths(&self, app_data: &AppData) -> Option<Vec<PathBuf>> {
        let cdda_path = match &app_data.saved_data.config.cdda_path {
            Some(p) => p,
            None => return None
        };

        Some(
            self.tile_config
                .tilesheets
                .iter()
                .map(|ts| {
                    cdda_path
                        .join("gfx")
                        .join(self.name.clone())
                        .join(ts.file.clone())
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {}
