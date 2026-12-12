//! A decoded tilesheet: RGBA8 pixels plus the atlas layout.
//!
//! This is the boundary between `program_io` (which decodes PNGs) and
//! `program_render` (which only ever sees these bytes + indices). It carries no
//! GPU types, which is what lets the renderer be tested headless.
use glam::UVec2;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct DecodedTilesheet {
    pub width: u32,
    pub height: u32,
    /// Row major RGBA8.
    pub pixels: Arc<[u8]>,
    pub tile_size: UVec2,
    pub tiles_per_row: u32,
}

impl DecodedTilesheet {
    pub fn new(
        width: u32,
        height: u32,
        pixels: Vec<u8>,
        tile_size: UVec2,
    ) -> Self {
        let tiles_per_row = if tile_size.x == 0 {
            0
        } else {
            width / tile_size.x
        };

        Self {
            width,
            height,
            pixels: Arc::from(pixels),
            tile_size,
            tiles_per_row,
        }
    }

    pub fn tile_count(&self) -> u32 {
        if self.tile_size.x == 0
            || self.tile_size.y == 0
            || self.tiles_per_row == 0
        {
            return 0;
        }

        (self.width / self.tile_size.x) * (self.height / self.tile_size.y)
    }

    /// Top left pixel offset + size of one sprite index in the atlas.
    pub fn sprite_rect(&self, index: u32) -> Option<(u32, u32, u32, u32)> {
        if self.tiles_per_row == 0 {
            return None;
        }

        let column = index % self.tiles_per_row;
        let row = index / self.tiles_per_row;
        let x = column * self.tile_size.x;
        let y = row * self.tile_size.y;

        if x >= self.width || y >= self.height {
            return None;
        }

        Some((x, y, self.tile_size.x, self.tile_size.y))
    }

    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }
}
