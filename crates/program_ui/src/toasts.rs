use crate::UiState;
use eframe::emath;
use egui::Ui;
use egui_toast::{Toast, ToastKind, ToastOptions, Toasts};
use program_core::toast::ToastType;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
pub enum PersistentToastId {
    CDDADataLoading = 0,
}

pub(crate) fn init_persistent_toasts() -> HashMap<PersistentToastId, PersistentToast> {
    let mut persistent_toasts = HashMap::new();
    persistent_toasts.insert(
        PersistentToastId::CDDADataLoading,
        PersistentToast::new("Loading CDDA Data", false),
    );
    persistent_toasts
}

pub(crate) fn construct_toasts_instance(ui_state: &UiState) -> Toasts {
    let mut toasts = Toasts::new()
        .anchor(emath::align::Align2::RIGHT_TOP, [0.0, 75.0])
        .order(egui::layers::Order::Tooltip);

    for (id, toast) in &ui_state.persistent_toasts {
        toasts = toasts.custom_contents(*id as u32, display_loading_toast(Arc::clone(&toast.show)));
    }

    toasts
}

fn display_loading_toast(
    show: Arc<AtomicBool>,
) -> impl Fn(&mut Ui, &mut Toast) -> egui::Response + Send + Sync + 'static {
    move |ui, toast| {
        if !show.load(Ordering::Relaxed) {
            toast.close();
        }
        egui::Frame::window(ui.style())
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(toast.text.clone());
                })
            })
            .response
    }
}

#[derive(Debug)]
pub(crate) struct PersistentToast {
    text: String,
    show: Arc<AtomicBool>,
}

impl PersistentToast {
    pub fn new(text: &str, show: bool) -> Self {
        Self {
            text: text.to_string(),
            show: Arc::new(AtomicBool::new(show)),
        }
    }
}

pub(crate) fn show_persistent_toast(
    ui_state: &mut UiState,
    toasts: &mut Toasts,
    id: PersistentToastId,
) {
    let toast = match ui_state.persistent_toasts.get(&id) {
        Some(t) => t,
        None => return,
    };

    toasts.add(
        Toast::new()
            .kind(ToastKind::Custom(id as u32))
            .text(toast.text.clone())
            .options(ToastOptions::default().show_progress(false)),
    );

    toast.show.store(true, Ordering::Relaxed);
}

pub(crate) fn hide_persistent_toast(ui_state: &mut UiState, id: PersistentToastId) {
    let toast = match ui_state.persistent_toasts.get(&id) {
        Some(t) => t,
        None => return,
    };

    toast.show.store(false, Ordering::Relaxed);
}

pub(crate) fn handle_toasts(ui_state: &mut UiState, toasts: &mut Toasts) {
    if !ui_state.cdda_data_loaded
        && !ui_state.should_show_welcome_window
        && !ui_state
            .persistent_toasts
            .get(&PersistentToastId::CDDADataLoading)
            .expect("To Exist")
            .show
            .load(Ordering::Relaxed)
    {
        show_persistent_toast(ui_state, toasts, PersistentToastId::CDDADataLoading);
    }

    while let Some(message) = ui_state.toast_queue.pop_front() {
        let kind = match message.ty {
            ToastType::Success => ToastKind::Success,
            ToastType::Error => ToastKind::Error,
            ToastType::Info => ToastKind::Info,
        };

        toasts.add(
            Toast::new()
                .kind(kind)
                .options(ToastOptions::default().duration_in_seconds(5.))
                .text(message.message),
        );
    }
}
