use std::path::PathBuf;
use crate::cdda_data::store::CDDAData;

#[derive(Debug, Clone)]
pub enum Command {
    LoadCDDAData(PathBuf),
}

#[derive(Debug)]
pub enum Event {
    CDDADataLoaded(CDDAData),
    ErrorOccurred(anyhow::Error),
}