use crate::app_data::ZLevel;
use crate::map::MAX_MAP_DATA_SIZE;
use crate::map::Overmap;
use cdda_lib::types::Weighted;
use glam::UVec2;
use indexmap::IndexMap;
use rand::Rng;
use rand::distr::weighted::WeightedIndex;
use rand::prelude::Distribution as RandDistribution;
use serde::de::Error as SerdeError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;
use std::ops::Add;
use thiserror::Error;

pub fn bresenham_line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let mut points = Vec::new();

    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    let (mut x, mut y) = (x0, y0);

    loop {
        points.push((x, y));
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }

    points
}

#[macro_export]
macro_rules! asset_path {
    ($path: literal) => {
        concat!(env!("WORKSPACE_ROOT"), "assets/", $path)
    };
}

#[macro_export]
macro_rules! test_data_path {
    ($path: literal) => {
        concat!(env!("WORKSPACE_ROOT"), "test_data/", $path)
    };
}

#[macro_export]
macro_rules! impl_merge_with_precedence {
    // First parameter: Struct name, second: normal fields, third: Option fields
    ($struct_name:ident, $( $field:ident ),*; $( $opt_field:ident ),*) => {
        impl $struct_name {
            pub fn merge_with_precedence(base: &Self, override_: &Self) -> Self {
                Self {
                    // Handle non-Option fields: Just copy the value from override_
                    $(
                        $field: override_.$field.clone(),
                    )*

                    // Handle Option<T> fields: Use the value from override_ if Some, else keep base value
                    $(
                        $opt_field: override_.$opt_field.clone().or_else(|| base.$opt_field.clone()),
                    )*
                }
            }
        }
    };
}

// https://stackoverflow.com/a/49806368
#[macro_export]
macro_rules! skip_err {
    ($res:expr) => {
        match $res {
            Ok(val) => val,
            Err(e) => {
                warn!("Error for value: {:?}, Err: {:?}; Skipping", $res, e);
                continue;
            },
        }
    };
}

#[macro_export]
macro_rules! skip_none {
    ($res:expr) => {
        match $res {
            Some(val) => val,
            None => {
                warn!("Missing value for {:?}; Skipping", $res);
                continue;
            },
        }
    };
}

#[macro_export]
macro_rules! impl_serialize_for_error {
    (
        $ident: ident
    ) => {
        impl serde::Serialize for $ident {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                serializer.serialize_str(&self.to_string())
            }
        }
    };
}

#[derive(Debug, Error, Serialize)]
pub enum GetCurrentProjectError {
    #[error("No project has been opened")]
    NoProjectOpen,
    #[error("Invalid project name {0}")]
    ProjectNotFound(String),
}

#[derive(Debug, Error, Serialize)]
pub enum CDDADataError {
    #[error("No CDDA Data was loaded")]
    NotLoaded,
}

pub fn get_size(maps: &HashMap<ZLevel, Overmap>) -> UVec2 {
    let mut max_x = 0u32;
    let mut max_y = 0u32;

    // Find the maximum x and y coordinates across all maps
    for map_data in maps.values() {
        for pos in map_data.maps.keys() {
            max_x = max_x.max(pos.x);
            max_y = max_y.max(pos.y);
        }
    }

    // Add 1 since coordinates are 0-based
    UVec2::new(
        (max_x + 1) * MAX_MAP_DATA_SIZE.x,
        (max_y + 1) * MAX_MAP_DATA_SIZE.y,
    )
}

pub trait GetRandom<T> {
    fn get_random(&self, rng: &mut dyn Rng) -> &T;
}

impl<T> GetRandom<T> for Vec<Weighted<T>> {
    fn get_random(&self, rng: &mut dyn Rng) -> &T {
        let mut weights = vec![];
        self.iter().for_each(|v| weights.push(v.weight));

        let weighted_index = WeightedIndex::new(weights).expect("No Error");
        let chosen_index = weighted_index.sample(rng);

        &self.get(chosen_index).unwrap().data
    }
}

impl<T> GetRandom<T> for IndexMap<T, i32> {
    fn get_random(&self, rng: &mut dyn Rng) -> &T {
        let mut weights = vec![];

        let mut vec = self.iter().collect::<Vec<(&T, &i32)>>();
        vec.iter().for_each(|(_, w)| weights.push(**w));

        let weighted_index = WeightedIndex::new(weights).expect("No Error");

        let chosen_index = weighted_index.sample(rng);
        let item = vec.remove(chosen_index);

        &item.0
    }
}

#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub enum Rotation {
    #[default]
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}

impl Serialize for Rotation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.clone().deg().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Rotation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let deg = u32::deserialize(deserializer)? % 360;

        match deg {
            0 => Ok(Rotation::Deg0),
            90 => Ok(Rotation::Deg90),
            180 => Ok(Rotation::Deg180),
            270 => Ok(Rotation::Deg270),
            _ => Err(SerdeError::custom(format!(
                "Invalid rotation value {}",
                deg
            ))),
        }
    }
}

impl Add<Rotation> for Rotation {
    type Output = Rotation;

    fn add(self, rhs: Rotation) -> Self::Output {
        let value = self.deg() + rhs.deg();
        Self::from(value)
    }
}

impl From<i32> for Rotation {
    fn from(value: i32) -> Self {
        let value = value % 360;

        match value {
            0..90 => Self::Deg0,
            90..180 => Self::Deg90,
            180..270 => Self::Deg180,
            270..360 => Self::Deg270,
            _ => unreachable!(),
        }
    }
}

impl Rotation {
    pub fn deg(&self) -> i32 {
        match self {
            Rotation::Deg0 => 0,
            Rotation::Deg90 => 90,
            Rotation::Deg180 => 180,
            Rotation::Deg270 => 270,
        }
    }
}

impl From<CardinalDirection> for Rotation {
    fn from(value: CardinalDirection) -> Self {
        match value {
            CardinalDirection::North => Self::Deg0,
            CardinalDirection::East => Self::Deg90,
            CardinalDirection::South => Self::Deg180,
            CardinalDirection::West => Self::Deg270,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum CardinalDirection {
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}
