use crate::tileset::tile_config::TileConfigSpriteRef;
use crate::util::{CardinalDirection, Rotation};
use anyhow::{Error, anyhow};
use cdda_lib::types::Weighted;
use derive_more::{Add, Deref, Div, Mul, Sub};
use serde::{Deserialize, Serialize};
use std::ops::Add;

#[derive(Clone, Debug, Copy, Deserialize, Serialize)]
pub enum SpriteLayer {
    Bg = 0,
    Fg = 1,
}

#[derive(Debug, Clone, Serialize)]
pub struct FgBgIds<FG, BG> {
    pub fg: FG,
    pub bg: BG,
}

impl<FG, BG> FgBgIds<FG, BG> {
    pub fn new(fg: FG, bg: BG) -> Self {
        Self { fg, bg }
    }
}

impl<Ids> FgBgIds<Ids, Ids> {
    pub fn of_sprite_layer(&self, layer: SpriteLayer) -> &Ids {
        match layer {
            SpriteLayer::Bg => &self.bg,
            SpriteLayer::Fg => &self.fg,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SingleSprite {
    pub ids: FgBgIds<Option<TileConfigSpriteRef>, Option<TileConfigSpriteRef>>,
    pub rotates: bool,
    pub animated: bool,
}

#[derive(Debug, Clone)]
pub enum Sprite {
    Single(SingleSprite),
    Multitile {
        fallback: SingleSprite,
        edge: Option<SingleSprite>,
        corner: Option<SingleSprite>,
        center: Option<SingleSprite>,
        t_connection: Option<SingleSprite>,
        end_piece: Option<SingleSprite>,
        unconnected: Option<SingleSprite>,
        broken: Option<SingleSprite>,
        open: Option<SingleSprite>,
    },
}
