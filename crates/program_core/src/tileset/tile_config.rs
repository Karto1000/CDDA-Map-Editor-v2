use crate::tileset::tilesheet::TilesheetCDDAId;
use cdda_lib::types::MeabyVec;
use indexmap::IndexMap;
use serde::de::Visitor;
use serde::{Deserialize, Deserializer, Serialize, de};
use serde_json::Value;
use strum::Display;

pub const TILE_CONFIG_FILE_NAME: &str = "tile_config.json";

pub type SpriteIndex = i32;

const fn neg_one() -> f32 {
    -1.
}

const fn one() -> f32 {
    1.
}

fn default_ascii_color() -> String {
    "DEFAULT".to_string()
}

#[derive(Debug, Deserialize)]
pub struct TileInfo {
    pub width: u32,
    pub height: u32,

    #[serde(default = "one")]
    pub pixelscale: f32,

    #[serde(default)]
    pub zlevel_height: i32,

    #[serde(default)]
    pub iso: bool,

    #[serde(default = "neg_one")]
    pub retract_dist_min: f32,

    #[serde(default)]
    pub retract_dist_max: f32,
}

/// Color-key: this RGB becomes transparent when the sheet is loaded (`SDL_SetColorKey`).
#[derive(Debug, Clone, Deserialize)]
pub struct Transparency {
    #[serde(rename = "R")]
    pub r: i32,
    #[serde(rename = "G")]
    pub g: i32,
    #[serde(rename = "B")]
    pub b: i32,
}

/// One block of 256 ASCII-character fallback sprites in one terminal color,
/// starting at `offset` inside the sheet. Generated ids are binary
/// (`"ASCII_" + sym + FG + BG`), so they are not represented here.
#[derive(Debug, Deserialize)]
pub struct AsciiGroup {
    pub offset: i32,
    #[serde(default)]
    pub bold: bool,
    #[serde(default = "default_ascii_color")]
    pub color: String,
}

#[derive(Debug, Deserialize)]
pub struct Tilesheet {
    pub file: String,

    // Default to the corresponding tile_info values when missing
    #[serde(default)]
    pub sprite_width: Option<u32>,
    #[serde(default)]
    pub sprite_height: Option<u32>,

    // Draw offset for every sprite of this sheet (px)
    #[serde(default)]
    pub sprite_offset_x: i32,
    #[serde(default)]
    pub sprite_offset_y: i32,

    // Defaults to sprite_offset_x/y
    #[serde(default)]
    pub sprite_offset_x_retracted: Option<i32>,
    #[serde(default)]
    pub sprite_offset_y_retracted: Option<i32>,

    #[serde(default = "one")]
    pub pixelscale: f32,

    #[serde(default)]
    pub transparency: Option<Transparency>,

    #[serde(default)]
    pub ascii: Vec<AsciiGroup>,

    pub tiles: Vec<TileEntry>,

    #[serde(flatten)]
    pub comments: IndexMap<String, Value>,
}

#[derive(Debug, Deserialize)]
pub struct TileEntry {
    pub id: MeabyVec<TilesheetCDDAId>,

    #[serde(default)]
    pub fg: Option<TileConfigSpriteRef>,

    #[serde(default)]
    pub bg: Option<TileConfigSpriteRef>,

    pub rotates: Option<bool>, // WARNING: default = value of `multitile`, not false

    #[serde(default)]
    pub multitile: bool,

    #[serde(default)]
    pub additional_tiles: Vec<AdditionalTile>,

    #[serde(default)]
    pub animated: bool, // default false

    #[serde(default)]
    pub height_3d: i32,

    #[serde(default)]
    pub light_anchor: Option<String>,

    #[serde(flatten)]
    pub comments: IndexMap<String, Value>,
}

#[derive(Debug, Clone, Deserialize, Hash, Eq, PartialEq, Display)]
#[strum(serialize_all = "snake_case")]
pub enum AdditionalTileId {
    // TODO: Is this what is meant with intersection?
    #[serde(alias = "center", alias = "intersection")]
    Center,

    #[serde(rename = "corner")]
    Corner,

    #[serde(rename = "t_connection")]
    TConnection,

    #[serde(rename = "edge")]
    Edge,

    #[serde(alias = "end_piece", alias = "end")]
    EndPiece,

    #[serde(rename = "unconnected")]
    Unconnected,

    #[serde(rename = "broken")]
    Broken,

    #[serde(rename = "open")]
    Open,
}

/// Multitile variant of a `TileEntry` (subtile), referenced in-game as `<id>_<id of subtile>`
#[derive(Debug, Deserialize)]
pub struct AdditionalTile {
    // center, corner, edge, end_piece, t_connection, unconnected, open, broken,
    // or free-form ids (broken versions of items etc.)
    pub id: AdditionalTileId,

    #[serde(default)]
    pub fg: Option<TileConfigSpriteRef>,

    #[serde(default)]
    pub bg: Option<TileConfigSpriteRef>,

    pub rotates: Option<bool>, // TODO: the loader always forces subtile rotation to true

    #[serde(default)]
    pub animated: bool,

    #[serde(default)]
    pub height_3d: Option<i32>, // TODO: inherits the parent entry's value when absent

    #[serde(default)]
    pub light_anchor: Option<String>, // TODO: inherits the parent entry's when absent

    #[serde(flatten)]
    pub comments: IndexMap<String, Value>,
}

#[derive(Debug, Eq, PartialEq, Clone, Serialize, Deserialize)]
pub struct SpriteWeighted<T> {
    pub sprite: T,
    // Sprite weights cannot be negative
    pub weight: u32,
}

impl<T> SpriteWeighted<T> {
    pub fn new(data: impl Into<T>, weight: u32) -> Self {
        Self {
            sprite: data.into(),
            weight,
        }
    }

    pub fn one(data: impl Into<T>) -> Self {
        Self {
            sprite: data.into(),
            weight: 1,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum TileConfigSpriteRef {
    PreRotated(Vec<SpriteIndex>), // [a,b,c,d]  = pre-rotated variants (N,E,S,W; 2 = N/S, E/W),
    Weighted(Vec<SpriteWeighted<MeabyVec<SpriteIndex>>>), // [{weight, sprite}] = weighted random variations
    Single(SpriteIndex), // single sprite index; TODO: -1 is ignored
}

/// Draw order of character overlays (mutations/bionics), 0-9999, higher = on top
#[derive(Debug, Deserialize)]
pub struct OverlayOrdering {
    pub id: MeabyVec<String>,
    pub order: i32,
}

fn deserialize_last_tile_info<'de, D>(deserializer: D) -> Result<TileInfo, D::Error>
where
    D: Deserializer<'de>,
{
    let mut entries: Vec<TileInfo> = Vec::deserialize(deserializer)?;
    entries
        .pop()
        .ok_or_else(|| de::Error::custom("`tile_info` must contain at least one entry"))
}

/// The struct which contains the deserialized data of any given `tile_config.json` file
#[derive(Debug, Deserialize)]
pub struct TileConfig {
    /// When CDDA reads the TileInfo it always overrides the values
    ///
    /// ```
    /// for( const JsonObject curr_info : config.get_array( "tile_info" ) ) {
    ///     ts.tile_height = curr_info.get_int( "height" );
    ///     ts.tile_width = curr_info.get_int( "width" );
    ///     ts.zlevel_height = curr_info.get_int( "zlevel_height", 0 );
    ///     ts.tile_isometric = curr_info.get_bool( "iso", false );
    ///     ts.tile_pixelscale = curr_info.get_float( "pixelscale", 1.0f );
    ///     ts.prevent_occlusion_min_dist = curr_info.get_float( "retract_dist_min", -1.0f );
    ///     ts.prevent_occlusion_max_dist = curr_info.get_float( "retract_dist_max", 0.0f );
    /// }
    /// ```
    ///
    /// So we can just use the last tile info entry that exists instead of having a vec right here

    #[serde(deserialize_with = "deserialize_last_tile_info")]
    pub tile_info: TileInfo,

    #[serde(default)]
    #[serde(rename = "tiles-new")]
    pub tilesheets: Vec<Tilesheet>,

    #[serde(default)]
    pub overlay_ordering: Vec<OverlayOrdering>,
}
