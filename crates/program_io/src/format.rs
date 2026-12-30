//! The save/load traits every format in this crate implements.
//!
//! Kept async because importing walks directory trees (`async_walkdir`) and is
//! always driven from a task spawned by `program_app::tasks`.
use serde::Serialize;
use thiserror::Error;


#[derive(Debug, Error)]
pub enum FormatError {
    #[error(transparent)]
    IoError(#[from] std::io::Error),

    #[error(transparent)]
    JsonError(#[from] serde_json::Error),

    #[error(transparent)]
    SimdJsonError(#[from] simd_json::Error),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

pub trait Save<T: Serialize + ?Sized> {
    fn save(&self, data: &T) -> Result<(), FormatError>;
}

pub trait Load<T> {
    fn load(&mut self) -> Result<T, FormatError>;
}
