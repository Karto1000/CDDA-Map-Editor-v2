//! Formats layer: reading, writing, decoding and watching files.
//!
//! Depends on `program_core` (never the other way around) and produces domain
//! values. Nothing here knows about egui or wgpu.
#![warn(clippy::all, rust_2018_idioms)]

pub mod cdda_json;
pub mod format;
pub mod importer;
pub mod saved_data;
pub mod project_file;
pub mod tileset;
pub mod watch;
