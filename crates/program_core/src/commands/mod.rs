use std::path::PathBuf;
use crate::cdda_data::store::CDDAData;
use crate::toast::{ToastMessage, ToastType};

#[derive(Debug, Clone)]
pub enum Command {
    LoadCDDAData(PathBuf),
}

#[derive(Debug)]
pub enum Event {
    CDDADataLoaded,
    HideWelcomeWindow,
    ShowToast(ToastMessage),
}