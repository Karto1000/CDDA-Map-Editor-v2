use lazy_static::lazy_static;
use log::info;
use program_core::app_data::AppData;
use program_core::cdda_data::store::CDDAData;
use program_core::map::PlacedCDDAObject;
use program_core::test_data_path;
use program_core::tileset::tilesheet::{Tileset, TilesheetCDDAId};
use program_io::cdda_json::load_cdda_json_data;
use program_io::format::Load;
use program_io::tileset::reader::TileConfigReader;
use std::fs::File;
use std::ops::Deref;
use std::path::Path;
use std::sync::LazyLock;

lazy_static! {
    static ref TEST_CDDA_DATA: LazyLock<CDDAData> = LazyLock::new(|| {
        dotenv::dotenv().unwrap();
        env_logger::init();

        info!("Loading CDDA data");

        let cdda_path = Path::new(env!("WORKSPACE_ROOT"))
            .join(std::env::var("CDDA_INSTALL_PATH").expect("CDDA_INSTALL_PATH not set"));
        let cdda_json_path = std::env::var("CDDA_JSON_PATH").unwrap_or("data\\json\\".to_string());

        let json_data = load_cdda_json_data(cdda_path, cdda_json_path).unwrap();

        info!("Successfully Loaded CDDA data");

        json_data
    });
}

#[test]
fn test() {
    dotenv::dotenv().unwrap();
    env_logger::init();

    let mut config_file = File::open(test_data_path!(
        "tilesets/MSX++UnDeadPeopleEdition_v2/tile_config.json"
    ))
    .unwrap();

    let tile_config = TileConfigReader::new(&mut config_file).load().unwrap();

    let mut test_app_data = AppData::default();
    test_app_data.saved_data.config.cdda_path =
        Some(r"".into());

    let tileset = Tileset::new("MSX++UnDeadPeopleEdition_v2", tile_config);
    dbg!(tileset.get_texture_paths(&test_app_data));
    tileset.get_sprite(&TilesheetCDDAId("t_grass".into()));
}
