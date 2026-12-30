use crate::format::{Load, FormatError};
use program_core::tileset::tile_config::TileConfig;
use std::io::Read;

pub struct TileConfigReader<'a> {
    reader: &'a mut dyn Read,
}

impl<'a> TileConfigReader<'a> {
    pub fn new(reader: &'a mut impl Read) -> Self {
        Self { reader }
    }
}

impl<'a> Load<TileConfig> for TileConfigReader<'a> {
    fn load(&mut self) -> Result<TileConfig, FormatError> {
        let tile_config: TileConfig = simd_json::from_reader(&mut self.reader)?;
        Ok(tile_config)
    }
}

#[cfg(test)]
mod tests_with_real_tilesheets {
    use std::fs::File;
    use program_core::test_data_path;
    use super::*;

    #[test]
    fn test_undeadpeople_tileset_loading() {
        let tile_config_path = test_data_path!("tilesets/MSX++UnDeadPeopleEdition_v2/tile_config.json");
        let mut file = File::open(tile_config_path).unwrap();
        let mut reader = TileConfigReader::new(&mut file);
        let result = reader.load().unwrap();
        dbg!(&result.tilesheets.get(0).unwrap().file);
        dbg!(&result.tilesheets.get(0).unwrap().tiles.first());
        dbg!(&result.tilesheets.get(1).unwrap().file);
        dbg!(&result.tilesheets.get(2).unwrap().file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdda_lib::types::MeabyVec;
    use program_core::tileset::tile_config::{AdditionalTileId, TileConfigSpriteRef};
    use serde_json::{Map, Value, json};
    use std::assert_matches;
    use std::io::Cursor;

    fn get_cursor_from_data(data: Value) -> Cursor<Vec<u8>> {
        Cursor::new(serde_json::to_vec(&data).unwrap())
    }

    fn tile_info_json() -> Map<String, Value> {
        json! {
           {
               "tile_info": [
                    {
                        "pixelscale": 1,
                        "width": 32,
                        "height": 32,
                        "iso": false
                    }
                ]
           }
        }
        .as_object()
        .unwrap()
        .clone()
    }

    /// Convenience wrapper: deserializes the given json with the reader and unwraps the result
    fn load_from_json(data: Value) -> TileConfig {
        let mut cursor = get_cursor_from_data(data);
        let mut reader = TileConfigReader::new(&mut cursor);
        reader.load().unwrap()
    }

    /// Builds a minimal config containing the given `tiles-new` value
    fn tiles_new_json(tiles_new: Value) -> Value {
        let mut data = tile_info_json();
        data.insert("tiles-new".into(), tiles_new);
        Value::Object(data)
    }

    #[test]
    fn test_load_tile_info() {
        {
            let pixelscale = 1.;
            let width = 32;
            let height = 32;
            let iso = false;

            let data = json! {
                {
                    "tile_info": [
                        {
                            "pixelscale": pixelscale,
                            "width": width,
                            "height": height,
                            "iso": iso
                        }
                    ],
                }
            };

            let mut cursor = get_cursor_from_data(data);
            let mut reader = TileConfigReader::new(&mut cursor);
            let tile_config = reader.load().unwrap();

            assert_eq!(tile_config.tile_info.len(), 1);
            assert_eq!(tile_config.tile_info[0].iso, iso);
            assert_eq!(tile_config.tile_info[0].width, width);
            assert_eq!(tile_config.tile_info[0].height, height);
            assert_eq!(tile_config.tile_info[0].pixelscale, pixelscale);
        }

        {
            let pixelscale_1 = 1.;
            let width_1 = 32;
            let height_1 = 32;
            let iso_1 = false;

            let pixelscale_2 = 2.;
            let width_2 = 64;
            let height_2 = 64;
            let iso_2 = true;

            let data = json! {
                {
                    "tile_info": [
                        {
                            "pixelscale": pixelscale_1,
                            "width": width_1,
                            "height": height_1,
                            "iso": iso_1
                        },
                        {
                            "pixelscale": pixelscale_2,
                            "width": width_2,
                            "height": height_2,
                            "iso": iso_2
                        }
                    ],
                }
            };

            let mut cursor = get_cursor_from_data(data);
            let mut reader = TileConfigReader::new(&mut cursor);
            let tile_config = reader.load().unwrap();

            assert_eq!(tile_config.tile_info.len(), 2);
            assert_eq!(tile_config.tile_info[0].iso, iso_1);
            assert_eq!(tile_config.tile_info[0].width, width_1);
            assert_eq!(tile_config.tile_info[0].height, height_1);
            assert_eq!(tile_config.tile_info[0].pixelscale, pixelscale_1);

            assert_eq!(tile_config.tile_info[1].iso, iso_2);
            assert_eq!(tile_config.tile_info[1].width, width_2);
            assert_eq!(tile_config.tile_info[1].height, height_2);
            assert_eq!(tile_config.tile_info[1].pixelscale, pixelscale_2);
        }
    }

    #[test]
    fn test_load_tile_info_minimal_defaults() {
        // Real case: ASCIITileset only provides width and height.
        // The game defaults: pixelscale 1.0, iso false, zlevel_height 0,
        // retract_dist_min -1.0 (disabled), retract_dist_max 0.0
        let data = json! {
            {
                "tile_info": [ { "width": 10, "height": 10 } ]
            }
        };

        let tile_config = load_from_json(data);

        assert_eq!(tile_config.tile_info.len(), 1);
        assert_eq!(tile_config.tile_info[0].width, 10);
        assert_eq!(tile_config.tile_info[0].height, 10);
        assert_eq!(tile_config.tile_info[0].pixelscale, 1.);
        assert_eq!(tile_config.tile_info[0].iso, false);
        assert_eq!(tile_config.tile_info[0].zlevel_height, 0);
        assert_eq!(tile_config.tile_info[0].retract_dist_min, -1.);
        assert_eq!(tile_config.tile_info[0].retract_dist_max, 0.);
        // "tiles-new" is optional
        assert!(tile_config.tilesheets.is_empty());
    }

    #[test]
    fn test_load_tile_info_iso() {
        // Real case: Ultica_iso
        let data = json! {
            {
                "tile_info": [
                    {
                        "pixelscale": 1,
                        "width": 48,
                        "height": 24,
                        "zlevel_height": 108,
                        "iso": true,
                        "retract_dist_min": 2.5,
                        "retract_dist_max": 6.0
                    }
                ]
            }
        };

        let tile_config = load_from_json(data);

        assert_eq!(tile_config.tile_info.len(), 1);
        assert_eq!(tile_config.tile_info[0].width, 48);
        assert_eq!(tile_config.tile_info[0].height, 24);
        assert_eq!(tile_config.tile_info[0].zlevel_height, 108);
        assert_eq!(tile_config.tile_info[0].iso, true);
        assert_eq!(tile_config.tile_info[0].retract_dist_min, 2.5);
        assert_eq!(tile_config.tile_info[0].retract_dist_max, 6.0);
    }

    #[test]
    fn test_load_simple_tile_entry() {
        let id = "test_item";
        let fg = 1;
        let bg = 9619;
        let width = 32;
        let height = 32;

        let mut data = tile_info_json();
        data.insert(
            "tiles-new".into(),
            json! {
                [
                     {
                        "file": "test.png",
                        "//": "range 1 to 7455",
                        "tiles": [
                            {
                              "id": id,
                              "fg": fg,
                              "bg": bg
                            }
                        ]
                    }
                ]
            },
        );

        let mut cursor = get_cursor_from_data(Value::Object(data));
        let mut loader = TileConfigReader::new(&mut cursor);

        let result = loader.load().unwrap();

        assert_eq!(result.tilesheets.len(), 1);
        assert_eq!(result.tilesheets[0].tiles.len(), 1);

        let tile_entry = result.tilesheets[0].tiles.first().unwrap();
        assert_matches!(tile_entry.id.clone(), MeabyVec::Single(des_id) if des_id.0 == id.into());
        assert_matches!(tile_entry.fg.clone().unwrap(), TileConfigSpriteRef::Single(des_fg) if des_fg == fg);
        assert_matches!(tile_entry.bg.clone().unwrap(), TileConfigSpriteRef::Single(dest_bg) if dest_bg == bg);
    }

    #[test]
    fn test_load_multi_id_tile_entry() {
        let id = ["test_item_1", "test_item_2"];
        let fg = 1;
        let bg = 9619;

        let mut data = tile_info_json();
        data.insert(
            "tiles-new".into(),
            json! {
                [
                     {
                        "file": "test.png",
                        "//": "range 1 to 7455",
                        "tiles": [
                            {
                              "id": id,
                              "fg": fg,
                              "bg": bg
                            }
                        ]
                    }
                ]
            },
        );

        let mut cursor = get_cursor_from_data(Value::Object(data));
        let mut loader = TileConfigReader::new(&mut cursor);

        let result = loader.load().unwrap();

        assert_eq!(result.tilesheets.len(), 1);
        assert_eq!(result.tilesheets[0].tiles.len(), 1);

        let tile_entry = result.tilesheets[0].tiles.first().unwrap();
        assert_matches!(tile_entry.id.clone(), MeabyVec::Vec(v) if v.len() == 2 && v[0].0 == "test_item_1".into() && v[1].0 == "test_item_2".into());
    }

    #[test]
    fn test_load_rotated_fg_bg_tile_entry() {
        let id = "test_item";
        let fg = [1, 2];
        let bg = [9619, 9620];

        let mut data = tile_info_json();
        data.insert(
            "tiles-new".into(),
            json! {
                [
                     {
                        "file": "test.png",
                        "//": "range 1 to 7455",
                        "tiles": [
                            {
                              "id": id,
                              "fg": fg,
                              "bg": bg
                            }
                        ]
                    }
                ]
            },
        );

        let mut cursor = get_cursor_from_data(Value::Object(data));
        let mut loader = TileConfigReader::new(&mut cursor);

        let result = loader.load().unwrap();
        assert_eq!(result.tilesheets.len(), 1);
        assert_eq!(result.tilesheets[0].tiles.len(), 1);

        let tile_entry = result.tilesheets[0].tiles.first().unwrap();
        assert_matches!(tile_entry.fg.clone().unwrap(), TileConfigSpriteRef::PreRotated(v) if v == fg);
        assert_matches!(tile_entry.bg.clone().unwrap(), TileConfigSpriteRef::PreRotated(v) if v == bg);
    }

    #[test]
    fn test_load_four_rotations_with_rotates_flag() {
        // Real case: UltimateCataclysm "vp_wheel_small_scooter": 4 pre-rotated sprites (N, E, S, W)
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": "vp_wheel_small_scooter",
                            "fg": [ 8903, 8902, 8904, 8905 ],
                            "rotates": true
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        assert_matches!(tile_entry.fg.clone().unwrap(), TileConfigSpriteRef::PreRotated(v) if v == vec![8903, 8902, 8904, 8905]);
        assert_eq!(tile_entry.rotates, Some(true));
        assert_eq!(tile_entry.multitile, false);
    }

    #[test]
    fn test_load_weighted_variations() {
        // Real case: "tr_goo" in UltimateCataclysm uses a 2007:1 weight ratio
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": "t_dirt",
                            "fg": [
                                { "weight": 50, "sprite": 640 },
                                { "weight": 1, "sprite": 3620 },
                                { "weight": 1, "sprite": 3621 }
                            ]
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        let fg = tile_entry.fg.clone().unwrap();
        assert_matches!(&fg, TileConfigSpriteRef::Weighted(v) if v.len() == 3);
        if let TileConfigSpriteRef::Weighted(v) = fg {
            assert_eq!(v[0].weight, 50);
            assert_matches!(v[0].sprite, MeabyVec::Single(s) if s == 640);
            assert_eq!(v[1].weight, 1);
            assert_matches!(v[1].sprite, MeabyVec::Single(s) if s == 3620);
        }
    }

    #[test]
    fn test_load_weighted_variations_with_rotations() {
        // Real case: animated UltimateCataclysm wall "edge" subtiles:
        // a random variant combined with 2 pre-rotations each
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": "t_wall",
                            "fg": [
                                { "weight": 8, "sprite": [ 1164, 1163 ] },
                                { "weight": 8, "sprite": [ 1180, 1179 ] }
                            ]
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        let fg = tile_entry.fg.clone().unwrap();
        assert_matches!(&fg, TileConfigSpriteRef::Weighted(v) if v.len() == 2);
        if let TileConfigSpriteRef::Weighted(v) = fg {
            assert_matches!(v[0].sprite.clone(), MeabyVec::Vec(rot) if rot == vec![1164, 1163]);
            assert_matches!(v[1].sprite.clone(), MeabyVec::Vec(rot) if rot == vec![1180, 1179]);
        }
    }

    #[test]
    fn test_load_negative_sprite_indices() {
        // Real case: gfx/tile_config_template.json uses "fg": -1 / "bg": -1 as
        // "no sprite" placeholders. The game ignores negative indices; the
        // reader must at least not fail on them.
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": "unknown",
                            "fg": -1,
                            "bg": -1,
                            "rotates": false,
                            "multitile": false
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        assert_matches!(tile_entry.fg.clone().unwrap(), TileConfigSpriteRef::Single(s) if s == -1);
        assert_matches!(tile_entry.bg.clone().unwrap(), TileConfigSpriteRef::Single(s) if s == -1);
    }

    #[test]
    fn test_load_empty_sprite_array() {
        // Some tilesets (e.g. "fg": []) contain empty arrays which the game skips.
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": "test_item",
                            "fg": []
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        assert_matches!(tile_entry.fg.clone().unwrap(), TileConfigSpriteRef::PreRotated(v) if v.is_empty());
        assert!(tile_entry.bg.is_none());
    }

    #[test]
    fn test_load_negative_weight_is_error() {
        // The game rejects variations with a negative weight
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": "test_item",
                            "fg": [ { "weight": -1, "sprite": 640 } ]
                        }
                    ]
                }
            ]
        });

        let mut cursor = get_cursor_from_data(data);
        let mut loader = TileConfigReader::new(&mut cursor);
        assert!(loader.load().is_err());
    }

    #[test]
    fn test_load_animated_tile_entry() {
        // Real case: "molotov_lit" in UltimateCataclysm:
        // weighted variations that are re-rolled every frame
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": [ "molotov_lit", "sling-ready_molotov_lit" ],
                            "animated": true,
                            "fg": [
                                { "weight": 8, "sprite": 898 },
                                { "weight": 8, "sprite": 899 },
                                { "weight": 8, "sprite": 900 }
                            ]
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        assert_eq!(tile_entry.animated, true);
        assert_matches!(tile_entry.id.clone(), MeabyVec::Vec(v) if v.len() == 2);
    }

    #[test]
    fn test_load_height_3d() {
        // Real case: Ultica_iso "f_brazier" has height_3d 8; negative values exist too (saw -12)
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        { "id": "f_brazier", "fg": 144, "height_3d": 8 },
                        { "id": "f_hole", "fg": 145, "height_3d": -12 },
                        { "id": "f_plain", "fg": 146 }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tiles = &result.tilesheets[0].tiles;

        assert_eq!(tiles[0].height_3d, 8);
        assert_eq!(tiles[1].height_3d, -12);
        assert_eq!(tiles[2].height_3d, 0); // default
    }

    #[test]
    fn test_load_multitile_additional_tiles() {
        // Real case: wall autotiling with the full set of 6 subtiles
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": "t_brick_wall",
                            "fg": 2918,
                            "multitile": true,
                            "additional_tiles": [
                                { "id": "center", "fg": 2919 },
                                { "id": "corner", "fg": [ 2924, 2922, 2922, 2923 ] },
                                { "id": "edge", "fg": [ 1164, 1163 ] },
                                { "id": "end_piece", "fg": [ 2918, 2919, 2918, 2919 ] },
                                {
                                    "id": "t_connection",
                                    "animated": true,
                                    "fg": [
                                        { "weight": 8, "sprite": [ 1170, 1172, 1171, 1169 ] },
                                        { "weight": 8, "sprite": [ 1186, 1188, 1187, 1185 ] }
                                    ]
                                },
                                { "id": "unconnected", "fg": [ 2235, 2235 ] }
                            ]
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        assert_eq!(tile_entry.multitile, true);
        assert_eq!(tile_entry.additional_tiles.len(), 6);

        let ids: Vec<String> = tile_entry
            .additional_tiles
            .iter()
            .map(|t| t.id.to_string())
            .collect();
        assert_eq!(
            ids,
            vec![
                "center",
                "corner",
                "edge",
                "end_piece",
                "t_connection",
                "unconnected"
            ]
        );

        assert_matches!(tile_entry.additional_tiles[0].fg.clone(), Some(TileConfigSpriteRef::Single(s)) if s == 2919);
        assert_matches!(tile_entry.additional_tiles[1].fg.clone(), Some(TileConfigSpriteRef::PreRotated(v)) if v.len() == 4);
        assert_matches!(tile_entry.additional_tiles[2].fg.clone(), Some(TileConfigSpriteRef::PreRotated(v)) if v.len() == 2);

        // weighted variations with rotations inside a subtile
        let t_connection = &tile_entry.additional_tiles[4];
        assert_eq!(t_connection.animated, true);
        let fg = t_connection.fg.clone().unwrap();
        assert_matches!(&fg, TileConfigSpriteRef::Weighted(v) if v.len() == 2);
        if let TileConfigSpriteRef::Weighted(v) = fg {
            assert_eq!(v[0].weight, 8);
            assert_matches!(v[0].sprite.clone(), MeabyVec::Vec(rot) if rot.len() == 4);
        }
    }

    #[test]
    fn test_load_additional_tiles_open_and_broken() {
        // Real case: UltimateCataclysm vehicle parts ("vp_saddle_motor") use
        // "broken" (and doors "open") as subtile ids
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": "vp_saddle_motor",
                            "fg": [ 8887, 8886, 8888, 8889 ],
                            "multitile": true,
                            "additional_tiles": [
                                { "id": "broken", "fg": 14052, "bg": [ 8887, 8886, 8888, 8889 ] },
                                { "id": "open", "fg": 14053 }
                            ]
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        assert_eq!(tile_entry.additional_tiles.len(), 2);
        assert_eq!(tile_entry.additional_tiles[0].id, AdditionalTileId::Broken);
        assert_matches!(tile_entry.additional_tiles[0].bg.clone(), Some(TileConfigSpriteRef::PreRotated(v)) if v.len() == 4);
        assert_eq!(tile_entry.additional_tiles[1].id, AdditionalTileId::Open);
    }

    #[test]
    fn test_load_rotates_to_eight_sprite_edge() {
        // Real case: inside/outside-aware windows and doors ("rotates_to" multitiles)
        // use 8 pre-selected sprites for edge/end_piece subtiles
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": [ "t_window", "t_window_domestic" ],
                            "fg": 100,
                            "multitile": true,
                            "additional_tiles": [
                                {
                                    "id": "edge",
                                    "fg": [ 101, 102, 103, 104, 105, 106, 107, 108 ]
                                },
                                {
                                    "id": "end_piece",
                                    "fg": [ 101, 102, 103, 104, 105, 106, 107, 108 ]
                                },
                                { "id": "unconnected", "fg": [ 100, 100 ] }
                            ]
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        assert_eq!(tile_entry.additional_tiles.len(), 3);
        assert_matches!(tile_entry.additional_tiles[0].fg.clone(), Some(TileConfigSpriteRef::PreRotated(v)) if v.len() == 8);
        assert_matches!(tile_entry.additional_tiles[1].fg.clone(), Some(TileConfigSpriteRef::PreRotated(v)) if v.len() == 8);
        assert_matches!(tile_entry.additional_tiles[2].fg.clone(), Some(TileConfigSpriteRef::PreRotated(v)) if v.len() == 2);
    }

    #[test]
    fn test_load_tilesheet_properties() {
        // Real case: oversized sheets (Altica characters: 32x36 with y-offset -8),
        // color-keying and retracted offsets (only used in Altica currently)
        let data = tiles_new_json(json! {
            [
                {
                    "file": "character.png",
                    "//": "range 1 to 239",
                    "sprite_width": 32,
                    "sprite_height": 36,
                    "sprite_offset_x": 0,
                    "sprite_offset_y": -8,
                    "sprite_offset_x_retracted": -16,
                    "sprite_offset_y_retracted": -32,
                    "pixelscale": 1.5,
                    "transparency": { "R": 0, "G": 0, "B": 0 },
                    "tiles": [
                        { "id": "player_female", "fg": 1, "bg": 3 }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let sheet = result.tilesheets.first().unwrap();

        assert_eq!(sheet.file, "character.png");
        assert_eq!(sheet.sprite_width, Some(32));
        assert_eq!(sheet.sprite_height, Some(36));
        assert_eq!(sheet.sprite_offset_x, 0);
        assert_eq!(sheet.sprite_offset_y, -8);
        assert_eq!(sheet.sprite_offset_x_retracted, Some(-16));
        assert_eq!(sheet.sprite_offset_y_retracted, Some(-32));
        assert_eq!(sheet.pixelscale, 1.5);

        let transparency = sheet.transparency.clone().unwrap();
        assert_eq!(transparency.r, 0);
        assert_eq!(transparency.g, 0);
        assert_eq!(transparency.b, 0);

        assert!(sheet.comments.contains_key("//"));
    }

    #[test]
    fn test_load_tilesheet_without_optional_properties() {
        // Real case: Ultica_iso "cursors.png" has NO "//" comment and no sheet properties.
        // The "//" comment and all sprite_* properties are optional in the game.
        let data = tiles_new_json(json! {
            [
                {
                    "file": "cursors.png",
                    "tiles": [
                        { "id": "highlight_item", "fg": 1 }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let sheet = result.tilesheets.first().unwrap();

        assert_eq!(sheet.file, "cursors.png");
        assert_eq!(sheet.sprite_width, None);
        assert_eq!(sheet.sprite_height, None);
        assert_eq!(sheet.sprite_offset_x, 0);
        assert_eq!(sheet.sprite_offset_y, 0);
        assert_eq!(sheet.sprite_offset_x_retracted, None);
        assert_eq!(sheet.sprite_offset_y_retracted, None);
        assert_eq!(sheet.pixelscale, 1.); // game default
        assert!(sheet.transparency.is_none());
        assert!(sheet.ascii.is_empty());
        assert!(sheet.comments.is_empty());
    }

    #[test]
    fn test_load_ascii_section() {
        // Real case: fallback.png sheets in nearly every tileset: 16 color groups of
        // 256 ascii chars each, empty "tiles" array
        let data = tiles_new_json(json! {
            [
                {
                    "file": "fallback.png",
                    "tiles": [],
                    "ascii": [
                        { "offset": 0, "bold": false, "color": "BLACK" },
                        { "offset": 256, "bold": true, "color": "WHITE" },
                        { "offset": 1024, "bold": false, "color": "RED" }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let sheet = result.tilesheets.first().unwrap();

        assert!(sheet.tiles.is_empty());
        assert_eq!(sheet.ascii.len(), 3);
        assert_eq!(sheet.ascii[0].offset, 0);
        assert_eq!(sheet.ascii[0].bold, false);
        assert_eq!(sheet.ascii[0].color, "BLACK");
        assert_eq!(sheet.ascii[1].offset, 256);
        assert_eq!(sheet.ascii[1].bold, true);
        assert_eq!(sheet.ascii[1].color, "WHITE");
        assert_eq!(sheet.ascii[2].color, "RED");
    }

    #[test]
    fn test_load_comment_keys() {
        // Tile entries carry arbitrary comment keys which must not break loading
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": "test_item",
                            "fg": 1,
                            "//": "comment on the tile entry",
                            "//fg": "comment on the fg property",
                            "//helper": "some tooling note"
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        assert_eq!(tile_entry.comments.len(), 3);
        assert!(tile_entry.comments.contains_key("//"));
        assert!(tile_entry.comments.contains_key("//fg"));
        assert!(tile_entry.comments.contains_key("//helper"));
    }

    #[test]
    fn test_load_overlay_ordering() {
        // Mutation/bionic overlay draw order; id may be a string or an array
        let mut data = tile_info_json();
        data.insert("tiles-new".into(), json!([]));
        data.insert(
            "overlay_ordering".into(),
            json! {
                [
                    { "id": "WINGS_BAT", "order": 1000 },
                    { "id": [ "PLANTSKIN", "BARK" ], "order": 3500 }
                ]
            },
        );

        let result = load_from_json(Value::Object(data));

        assert_eq!(result.overlay_ordering.len(), 2);
        assert_matches!(result.overlay_ordering[0].id.clone(), MeabyVec::Single(id) if id == "WINGS_BAT");
        assert_eq!(result.overlay_ordering[0].order, 1000);
        assert_matches!(result.overlay_ordering[1].id.clone(), MeabyVec::Vec(v) if v == vec!["PLANTSKIN", "BARK"]);
        assert_eq!(result.overlay_ordering[1].order, 3500);
    }

    #[test]
    fn test_load_kitchen_sink_entry() {
        // Every tile entry feature combined into a single entry (§6.10 of
        // docs/tile_config_structure.md)
        let data = tiles_new_json(json! {
            [
                {
                    "file": "test.png",
                    "//": "range 1 to 7455",
                    "tiles": [
                        {
                            "id": [ "mon_dog", "mon_dog_sitting" ],
                            "bg": [ 632, 633, 634, 635 ],
                            "fg": [
                                { "weight": 1, "sprite": [ 701, 702 ] },
                                { "weight": 1, "sprite": [ 703, 704 ] }
                            ],
                            "rotates": true,
                            "multitile": false,
                            "animated": false,
                            "height_3d": 0,
                            "light_anchor": "ground"
                        }
                    ]
                }
            ]
        });

        let result = load_from_json(data);
        let tile_entry = result.tilesheets[0].tiles.first().unwrap();

        assert_matches!(tile_entry.id.clone(), MeabyVec::Vec(v) if v.len() == 2);
        assert_matches!(tile_entry.fg.clone().unwrap(), TileConfigSpriteRef::Weighted(v) if v.len() == 2);
        assert_matches!(tile_entry.bg.clone().unwrap(), TileConfigSpriteRef::PreRotated(v) if v.len() == 4);
        assert_eq!(tile_entry.rotates, Some(true));
        assert_eq!(tile_entry.multitile, false);
        assert_eq!(tile_entry.animated, false);
        assert_eq!(tile_entry.height_3d, 0);
        assert_eq!(tile_entry.light_anchor.as_deref(), Some("ground"));
    }
}
