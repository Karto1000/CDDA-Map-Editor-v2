use crate::__tileset::data::{AdditionalTileType, FALLBACK_TILE_MAPPING};
use crate::__tileset::{FgBgIds, GetSprite, SingleSprite, Sprite};
use crate::cdda_data::store::CDDAData;
use crate::map::PlacedCDDAObject;
use crate::util::{CardinalDirection, Rotation};
use anyhow::{Error, anyhow};
use cdda_lib::types::{CDDAIdentifier, MeabyVec, MeabyWeighted, Weighted};
use data::{AdditionalTile, Tile};
use derive_more::{Add, Deref, Div, From, Mul, Sub};
use log::{debug, info, warn};
use paste::paste;
use rand::distr::Distribution;
use serde::de::value::BoolDeserializer;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::json;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::ops::Add;

pub mod data;
pub mod fallback;

#[derive(Deref, Debug, Clone, Serialize, Deserialize, From, Copy, Add, Sub, Div, Mul)]
pub struct SpriteIndex(pub u32);

impl Add<u32> for SpriteIndex {
    type Output = Self;

    fn add(self, rhs: u32) -> Self::Output {
        SpriteIndex(self.0 + rhs)
    }
}

#[derive(Deref, Debug, Clone, Serialize, Deserialize, From, Copy, Add, Sub, Div, Mul)]
pub struct FallbackSpriteIndex(pub u32);

impl Add<u32> for FallbackSpriteIndex {
    type Output = Self;

    fn add(self, rhs: u32) -> Self::Output {
        FallbackSpriteIndex(self.0 + rhs)
    }
}

pub type FinalIds = Option<Vec<Weighted<Rotates>>>;

#[derive(Debug, Clone)]
pub struct Rotated<T> {
    pub data: T,
    pub rotation: Rotation,
}

impl<T> Rotated<T> {
    pub fn none(data: T) -> Self {
        Self {
            data,
            rotation: Rotation::Deg0,
        }
    }

    pub fn new(data: T, rotation: Rotation) -> Self {
        Self { data, rotation }
    }
}

#[derive(Debug, Clone)]
pub enum Rotates {
    Auto(SpriteIndex),
    Pre2((SpriteIndex, SpriteIndex)),
    Pre4((SpriteIndex, SpriteIndex, SpriteIndex, SpriteIndex)),
}

impl Rotates {
    pub fn get(&self, direction: &CardinalDirection) -> &SpriteIndex {
        match self {
            Rotates::Auto(a) => a,
            Rotates::Pre2(p) => match direction {
                CardinalDirection::North => &p.0,
                CardinalDirection::East => &p.1,
                CardinalDirection::South => unreachable!(),
                CardinalDirection::West => unreachable!(),
            },
            Rotates::Pre4(p) => match direction {
                CardinalDirection::North => &p.0,
                CardinalDirection::East => &p.1,
                CardinalDirection::South => &p.2,
                CardinalDirection::West => &p.3,
            },
        }
    }

    /// Turn a Predefined rotation into a concrete rotation based on the should_rotate flag and the
    /// self state
    pub fn get_index_with_rotation(
        &self,
        mapped_sprite_rotation: Rotation,
        rotation_offset: Rotation,
        should_rotate: bool,
    ) -> (SpriteIndex, Rotation) {
        match self {
            Rotates::Auto(i) => match should_rotate {
                false => (i.clone(), Rotation::Deg0),
                true => (i.clone(), rotation_offset + mapped_sprite_rotation),
            },
            Rotates::Pre2((a, b)) => {
                let chosen_index = match mapped_sprite_rotation + rotation_offset {
                    // TODO: I don't know if these are actually the same or if this is different
                    Rotation::Deg0 | Rotation::Deg180 => a,
                    Rotation::Deg90 | Rotation::Deg270 => b,
                };

                (chosen_index.clone(), Rotation::Deg0)
            },
            Rotates::Pre4((a, b, c, d)) => {
                let chosen_index = match mapped_sprite_rotation + rotation_offset {
                    Rotation::Deg0 => a,
                    Rotation::Deg90 => b,
                    Rotation::Deg180 => c,
                    Rotation::Deg270 => d,
                };

                (chosen_index.clone(), Rotation::Deg0)
            },
        }
    }
}

impl TryFrom<Vec<SpriteIndex>> for Rotates {
    type Error = Error;

    fn try_from(value: Vec<SpriteIndex>) -> Result<Self, Self::Error> {
        match (value.get(0), value.get(1), value.get(2), value.get(3)) {
            (Some(auto), None, None, None) => Ok(Rotates::Auto(auto.clone())),
            (Some(first), Some(second), None, None) => {
                Ok(Rotates::Pre2((first.clone(), second.clone())))
            },
            (Some(first), Some(second), Some(third), Some(fourth)) => Ok(Rotates::Pre4((
                first.clone(),
                second.clone(),
                third.clone(),
                fourth.clone(),
            ))),
            (_, _, _, _) => Err(anyhow!(
                "Invalid vec supplied for rotation for sprite indices {:?}",
                value
            )),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Tilesheet {
    pub id_map: HashMap<CDDAIdentifier, Sprite>,
    pub fallback_map: HashMap<String, FallbackSpriteIndex>,
}

impl GetSprite for Tilesheet {
    fn get_fallback(&self, id: &PlacedCDDAObject, json_data: &CDDAData) -> &FallbackSpriteIndex {
        &FallbackSpriteIndex(0)
        // match json_data.terrain.get(&id.cdda_object_id.id) {
        //     None => {},
        //     Some(t) => {
        //         // TODO: _LIGHT and _DARK should be handled, but right now i don't fully understand how they work
        //
        //         let color = t
        //             .color
        //             .clone()
        //             .unwrap_or(MeabyVec::Single("WHITE".to_string()))
        //             .into_single()
        //             .unwrap_or("WHITE".to_string())
        //             .to_uppercase()
        //             .replace("LIGHT_", "")
        //             .replace("DARK_", "");
        //
        //         let fallback_id = format!("{}_{}", t.symbol.unwrap_or('?'), color);
        //
        //         match self.fallback_map.get(&fallback_id).clone() {
        //             None => {
        //                 debug!("No fallback for {} found", fallback_id);
        //             },
        //             Some(_) => {},
        //         }
        //
        //         return &self
        //             .fallback_map
        //             .get(&fallback_id)
        //             .unwrap_or(&FALLBACK_TILE_MAPPING.first().unwrap().1);
        //     },
        // }
        //
        // match json_data.furniture.get(&id.cdda_object_id.id) {
        //     None => {},
        //     Some(t) => {
        //         // TODO: _LIGHT and _DARK should be handled, but right now i don't fully understand how they work
        //
        //         let color = t
        //             .color
        //             .clone()
        //             .unwrap_or(MeabyVec::Single("WHITE".to_string()))
        //             .into_single()
        //             .unwrap_or("WHITE".to_string())
        //             .to_uppercase()
        //             .replace("LIGHT_", "")
        //             .replace("DARK_", "");
        //
        //         let fallback_id = format!("{}_{}", t.symbol.unwrap_or('?'), color);
        //
        //         match self.fallback_map.get(&fallback_id).clone() {
        //             None => {
        //                 debug!("No fallback for {} found", fallback_id);
        //             },
        //             Some(_) => {},
        //         }
        //
        //         return &self
        //             .fallback_map
        //             .get(&fallback_id)
        //             .unwrap_or(&FALLBACK_TILE_MAPPING.first().unwrap().1);
        //     },
        // }
        //
        // &FALLBACK_TILE_MAPPING.first().unwrap().1
    }

    fn get_sprite(&self, id: &PlacedCDDAObject, json_data: &CDDAData) -> Option<&Sprite> {
        // match self.id_map.get(&id.cdda_object_id.full()) {
        //     None => {
        //         debug!(
        //             "Could not find {} in tilesheet ids, trying to use looks_like property",
        //             id.cdda_object_id.full(),
        //         );
        //
        //         let sliced_postfix = id.slice_right();
        //         debug!(
        //             "Slicing postfix and trying to get sprite again, new id {}",
        //             &sliced_postfix.cdda_object_id
        //         );
        //
        //         match sliced_postfix.cdda_object_id.postfix {
        //             None => {
        //                 // We want to get the sprites one more time after the entire postfix has been sliced
        //                 if id.cdda_object_id.postfix.is_some() {
        //                     return self.get_sprite(&sliced_postfix, json_data);
        //                 }
        //             },
        //             Some(_) => {
        //                 return self.get_sprite(&sliced_postfix, json_data);
        //             },
        //         }
        //
        //         self.get_looks_like_sprite(&sliced_postfix.cdda_object_id.id, &json_data)
        //     },
        //     Some(s) => {
        //         debug!("Found sprite with id {}", id.cdda_object_id.full());
        //         Some(s)
        //     },
        // }
        None
    }
}

impl Tilesheet {
    fn get_looks_like_sprite(&self, id: &CDDAIdentifier, json_data: &CDDAData) -> Option<&Sprite> {
        // Id of a similar item that this item looks like. The tileset loader will try to load the
        // tile for that item if this item doesn't have a tile. Looks_like entries are implicitly
        // chained, so if 'throne' has looks_like 'big_chair' and 'big_chair' has looks_like 'chair',
        // a throne will be displayed using the chair tile if tiles for throne and big_chair do not exist.
        // If a tileset can't find a tile for any item in the looks_like chain, it will default to the ascii symbol.

        macro_rules! get_looks_like_sprite {
            (
                $path: ident.$name: ident
            ) => {
                // The tiles with this property do not have a corresponding entry in the tilesheet which
                // means that we have to check this here dynamically
                match $path.$name.get(&id) {
                    None => {},
                    Some(s) => {
                        return match &s.looks_like {
                            None => None,
                            Some(ident) => {
                                // Stop stackoverflow when object "looks_like" itself
                                if ident == id {
                                    return self.id_map.get(ident);
                                }

                                // Check for a reference chain where an entry "a" looks like an entry "b" property
                                // and the entry "b" looks like the entry "a"

                                // TODO: Meaby try and detect every chain with any number of looks_like
                                // entries chained together
                                match $path.$name.get(&ident) {
                                    None => {},
                                    Some(v) => {
                                        if v.looks_like == Some(id.clone()) {
                                            return self.id_map.get(ident);
                                        }
                                    },
                                }

                                // "Looks like entries are implicitly chained"
                                match self.id_map.get(ident) {
                                    None => {
                                        self.get_looks_like_sprite(ident, json_data)
                                    },
                                    Some(s) => Some(s),
                                }
                            },
                        };
                    },
                };
            };
        }

        get_looks_like_sprite!(json_data.terrain);
        get_looks_like_sprite!(json_data.furniture);
        get_looks_like_sprite!(json_data.vehicle_parts);

        None
    }
}
