use crate::format::Load;
use crate::tileset::reader::TileConfigReader;
use glam::UVec2;
use image::ImageReader;
use log::info;
use program_core::app_data::SelectableTileset;
use program_core::asset_path;
use program_core::tileset::tile_config::{TILE_CONFIG_FILE_NAME, TileConfig};
use program_core::tileset::tilesheet::{TilesetDirectoryDescriptor, TilesheetTextureImage};
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::PathBuf;

#[derive(Debug)]
pub struct FallbackTilesetDirectory;

const FALLBACK_TILESHEET_CONFIG: Cursor<&'static [u8]> = Cursor::new(include_bytes!(asset_path!(
    "fallback_tileset/tile_config.json"
)));
pub const FALLBACK_TILESHEET_IMAGE: Cursor<&'static [u8]> =
    Cursor::new(include_bytes!(asset_path!("fallback_tileset/fallback.png")));

impl TilesetDirectoryDescriptor for FallbackTilesetDirectory {
    fn get_size_of_texture(&self, _filename: &str) -> Result<UVec2, anyhow::Error> {
        let size = ImageReader::new(FALLBACK_TILESHEET_IMAGE)
            .with_guessed_format()
            .expect("To be a 8bit PNG")
            .into_dimensions()
            .expect("Image to have a format");

        Ok(UVec2::new(size.0, size.1))
    }

    fn get_tile_config(&self) -> Result<TileConfig, anyhow::Error> {
        Ok(simd_json::from_reader(FALLBACK_TILESHEET_CONFIG).expect("Not to fail"))
    }

    fn get_textures(
        &self,
        _tile_config: &TileConfig,
    ) -> Result<Vec<TilesheetTextureImage>, anyhow::Error> {
        Ok(vec![TilesheetTextureImage {
            file: Box::new(FALLBACK_TILESHEET_IMAGE) as Box<dyn Read + Send>,
            name: SelectableTileset::Ascii.to_string(),
        }])
    }
}

#[derive(Debug)]
pub struct TilesetDirectory {
    directory: PathBuf,
}

impl TilesetDirectory {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }
}

impl TilesetDirectoryDescriptor for TilesetDirectory {
    fn get_size_of_texture(&self, filename: &str) -> Result<UVec2, anyhow::Error> {
        let image = image::open(self.directory.join(filename))?;
        Ok(UVec2::new(image.width(), image.height()))
    }

    fn get_tile_config(&self) -> Result<TileConfig, anyhow::Error> {
        let path = self.directory.join(TILE_CONFIG_FILE_NAME);
        let mut file = File::open(path.clone())?;

        info!("Reading selected tileset at {:?}", path);
        let mut reader = TileConfigReader::new(&mut file);
        Ok(reader.load()?)
    }

    fn get_textures(
        &self,
        tile_config: &TileConfig,
    ) -> Result<Vec<TilesheetTextureImage>, anyhow::Error> {
        let mut files: Vec<TilesheetTextureImage> = Vec::new();

        for tilesheet in tile_config.tilesheets.iter() {
            let path = self.directory.join(tilesheet.file.clone());
            let file = File::open(path)?;

            files.push(TilesheetTextureImage {
                file: Box::new(file),
                name: tilesheet.file.clone(),
            });
        }

        Ok(files)
    }
}
