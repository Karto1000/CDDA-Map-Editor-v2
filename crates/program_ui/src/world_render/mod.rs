pub(crate) mod grid;
pub(crate) mod map;

use crate::UiState;
use crate::world_render::grid::GridPipeline;
use crate::world_render::map::MapPipeline;
use eframe::CreationContext;
use eframe::wgpu::util::DeviceExt;
use egui::Ui;
use egui_wgpu::CallbackTrait;
use image::GenericImageView;
use rayon::iter::IntoParallelIterator;
use rayon::iter::ParallelIterator;
use std::fmt::Display;
use std::io::Read;

pub struct ShaderResources {
    pub grid_pipeline: GridPipeline,
    pub map_pipeline: MapPipeline,
}

pub(crate) fn init_pipelines(cc: &CreationContext, ui_state: &UiState) -> Option<()> {
    let wgpu_render_state = cc.wgpu_render_state.as_ref()?;
    let device = &wgpu_render_state.device;

    let grid_pipeline = grid::create_grid_shader(&wgpu_render_state, device);
    let map_pipeline = MapPipeline::new(device, wgpu_render_state.target_format.into());

    wgpu_render_state
        .renderer
        .write()
        .callback_resources
        .insert(ShaderResources {
            grid_pipeline,
            map_pipeline,
        });

    Some(())
}

pub(crate) fn render_world(ui: &mut Ui) {
    // grid::render(ui);
    map::render(ui);
}
