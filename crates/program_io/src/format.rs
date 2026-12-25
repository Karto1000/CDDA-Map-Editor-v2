//! The save/load traits every format in this crate implements.
//!
//! Kept async because importing walks directory trees (`async_walkdir`) and is
//! always driven from a task spawned by `program_app::tasks`.
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaveError {
    #[error(transparent)]
    IoError(#[from] std::io::Error),

    #[error(transparent)]
    JsonError(#[from] serde_json::Error),
}

#[derive(Debug, Error)]
pub enum LoadError {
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
    fn save(&self, data: &T) -> impl Future<Output = Result<(), SaveError>> + Send;
}

pub trait Load<T> {
    fn load(&mut self) -> Result<T, LoadError>;
}
