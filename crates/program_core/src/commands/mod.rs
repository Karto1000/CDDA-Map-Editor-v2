use crate::app_data::SelectableTileset;
use crate::tileset::tilesheet::Tileset;
use crate::toast::ToastMessage;
use crossbeam_channel::Sender;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum Command {
    LoadCDDAData(PathBuf),
    SelectTileset(SelectableTileset),
}

#[derive(Debug)]
pub enum Event {
    CDDADataLoaded {
        path: PathBuf,
    },
    TilesetChanged(Arc<Tileset>),
    HideWelcomeWindow,
    TilesetsLoaded(Vec<String>),
    ShowToast(ToastMessage),
}

#[inline]
pub fn send_command(command_tx: &Sender<Command>, command: Command) {
    command_tx.send(command).expect("Not Possible");
}

#[inline]
pub fn send_event(event_tx: &Sender<Event>, event: Event) {
    event_tx.send(event).expect("Not Possible");
}
