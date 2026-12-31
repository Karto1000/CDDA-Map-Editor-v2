use crate::{UiState, colors};
use eframe::CreationContext;
use eframe::epaint::PaintCallbackInfo;
use eframe::wgpu::util::DeviceExt;
use eframe::wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor, BindingType, Buffer,
    BufferAddress, BufferBindingType, CommandBuffer, CommandEncoder, Device, FragmentState,
    PipelineLayoutDescriptor, Queue, RenderPass, RenderPipeline, RenderPipelineDescriptor,
    ShaderModuleDescriptor, ShaderSource, ShaderStages, Texture, TextureDimension, TextureFormat,
    VertexBufferLayout, VertexState, VertexStepMode, vertex_attr_array,
};
use egui::{Sense, Ui};
use egui_wgpu::wgpu::util::BufferInitDescriptor;
use egui_wgpu::wgpu::{BindGroupLayoutEntry, MultisampleState, PrimitiveState};
use egui_wgpu::{CallbackResources, CallbackTrait, RenderState, ScreenDescriptor, wgpu};
use glam::{Vec2, Vec4};
use image::{DynamicImage, GenericImageView};
use log::{error, info};
use program_core::asset_path;
use program_core::tileset::tilesheet::Tileset;
use rayon::iter::IntoParallelIterator;
use rayon::iter::ParallelIterator;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::io::Read;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use thiserror::Error;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
}

#[repr(C, align(16))]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    grid_background_color: Vec4,
    grid_line_color: Vec4,
    panel_size: Vec2,
    cell_size: u32,
    // --
    _padding: u32,
}

const QUAD_VERTICES: &[Vertex] = &[
    Vertex {
        position: [-1., 1.],
        uv: [0.0, 0.0],
    }, // 0: Top-left
    Vertex {
        position: [-1., -1.],
        uv: [0.0, 1.0],
    }, // 1: Bottom-left
    Vertex {
        position: [1., -1.],
        uv: [1.0, 1.0],
    }, // 2: Bottom-right
    Vertex {
        position: [1., 1.],
        uv: [1.0, 0.0],
    }, // 3: Top-right
];

const QUAD_INDICES: &[u16] = &[
    0, 1, 2, // Triangle 1
    0, 2, 3, // Triangle 2
];

pub struct ShaderResources {
    pub pipeline: RenderPipeline,
    pub bind_group: BindGroup,
    pub vertex_buffer: Buffer,
    pub index_buffer: Buffer,
    pub uniform_buffer: Buffer,
    pub textures: HashMap<TilesetImage, Texture>,
}

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct TilesetImage {
    /// The name of the image
    name: String,
    /// Which part of the image it is if it was split due to size constraints
    part: u32,
}

impl Display for TilesetImage {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(format!("{}#{}", self.name, self.part).as_str())
    }
}

#[derive(Debug, Error)]
pub enum UploadTexturesError {
    #[error(transparent)]
    IoError(#[from] std::io::Error),

    #[error(transparent)]
    ImageError(#[from] image::ImageError),
}

pub fn upload_textures(
    wgpu_render_state: &RenderState,
    cdda_path: &Path,
    loaded_tileset: Arc<Tileset>,
) -> Result<HashMap<TilesetImage, Texture>, UploadTexturesError> {
    info!("Uploading tilesheet textures to the GPU");

    let limits = wgpu_render_state.device.limits();

    let texture_images = loaded_tileset.get_textures(cdda_path);
    let now = Instant::now();

    let images: HashMap<TilesetImage, DynamicImage> = texture_images.into_par_iter()
        .map(|mut texture_image| {
            let mut buf: Vec<u8> = Vec::new();
            texture_image.file.read_to_end(&mut buf)?;

            let img = image::load_from_memory(buf.as_slice())?;
            let (w, h) = img.dimensions();

            let max_size = limits.max_texture_dimension_2d;

            // We need to check if the width or height is bigger than the allowed dimensions,
            // and if it is, we need to split the image
            if w > max_size && h > max_size {
                info!(
                "Tilesheet image ({}) width and height too big and exceeds device limits (w: {} > {}, h: {} > {}); Dividing image into parts",
                texture_image.name, w, max_size, h, max_size
            );

                // Both w and h exceed the dimensions
                let parts_w = w.div_ceil(max_size);
                let parts_h = h.div_ceil(max_size);

                let mut vec = Vec::with_capacity(parts_w as usize * parts_h as usize);
                for part_h in 0..parts_h {
                    for part_w in 0..parts_w {
                        let cropped_image =
                            img.crop_imm(part_w * max_size, part_h * max_size, max_size, max_size);
                        vec.push((
                            TilesetImage {
                                name: texture_image.name.clone(),
                                part: part_h * parts_w + part_w,
                            },
                            cropped_image,
                        ));
                    }
                }
                Ok(vec)
            } else if w > max_size {
                info!(
                "Tilesheet image ({}) width too big and exceeds device limits ({} > {}); Dividing image into parts",
                texture_image.name, w, max_size
            );

                // Only w is too big
                let parts = w.div_ceil(max_size);

                let mut vec = Vec::with_capacity(parts as usize);
                for part in 0..parts {
                    let cropped_image = img.crop_imm(part * max_size, 0, max_size, h);
                    vec.push((
                        TilesetImage {
                            name: texture_image.name.clone(),
                            part,
                        },
                        cropped_image,
                    ));
                }
                Ok(vec)
            } else if h > max_size {
                info!(
                "Tilesheet image ({}) height too big and exceeds device limits ({} > {}); Dividing image into parts",
                texture_image.name, h, max_size
            );

                // Only h is too big
                let parts = h.div_ceil(max_size);

                let mut vec = Vec::with_capacity(parts as usize);
                for part in 0..parts {
                    let cropped_image = img.crop_imm(0, part * max_size, w, max_size);
                    vec.push((
                        TilesetImage {
                            name: texture_image.name.clone(),
                            part,
                        },
                        cropped_image,
                    ));
                }
                Ok(vec)
            } else {
               return  Ok(vec![(
                    TilesetImage {
                        name: texture_image.name.clone(),
                        part: 0,
                    },
                    img,
               )]);
            }
        })
        .collect::<Result<Vec<_>, UploadTexturesError>>()?
        .into_iter()
        .flatten()
        .collect();

    info!("{:?}", now.elapsed());

    let mut textures: HashMap<TilesetImage, Texture> = HashMap::new();

    let now = Instant::now();
    for (label, image) in images {
        info!("Uploading image {} to GPU Memory", label);

        let (w, h) = image.dimensions();

        let extent = wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        };
        let tex = wgpu_render_state
            .device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some(label.to_string().as_str()),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[TextureFormat::Rgba8UnormSrgb],
            });

        wgpu_render_state.queue.write_texture(
            tex.as_image_copy(),
            &image.to_rgba8(),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * w),
                rows_per_image: Some(h),
            },
            extent,
        );

        textures.insert(label, tex);
    }
    info!("{:?}", now.elapsed());

    Ok(textures)
}

pub(crate) fn init_shader(cc: &CreationContext, ui_state: &UiState) -> Option<()> {
    let wgpu_render_state = cc.wgpu_render_state.as_ref()?;
    let device = &wgpu_render_state.device;

    let textures = match &ui_state.cdda_path {
        Some(p) => upload_textures(&wgpu_render_state, p, Arc::clone(&ui_state.loaded_tileset))
            .unwrap_or_else(|e| {
                error!("{}", e);
                HashMap::new()
            }),
        None => HashMap::new(),
    };

    let grid_shader = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("grid shader"),
        source: ShaderSource::Wgsl(include_str!(asset_path!("shaders/grid.wgsl")).into()),
    });

    let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: Some("grid bind group layout"),
        entries: &[BindGroupLayoutEntry {
            binding: 0,
            visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });

    let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some("grid pipeline layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        immediate_size: 0,
    });

    let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
        label: Some("grid vertex buffer"),
        contents: bytemuck::cast_slice(QUAD_VERTICES),
        usage: wgpu::BufferUsages::VERTEX,
    });

    let index_buffer = device.create_buffer_init(&BufferInitDescriptor {
        label: Some("grid index buffer"),
        contents: bytemuck::cast_slice(QUAD_INDICES),
        usage: wgpu::BufferUsages::INDEX,
    });

    let uniform_buffer = device.create_buffer_init(&BufferInitDescriptor {
        label: Some("grid uniform buffer"),
        contents: &[0; size_of::<Uniforms>()],
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });

    let bind_group = device.create_bind_group(&BindGroupDescriptor {
        label: Some("grid bind group"),
        layout: &bind_group_layout,
        entries: &[BindGroupEntry {
            binding: 0,
            resource: uniform_buffer.as_entire_binding(),
        }],
    });

    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("grid pipeline"),
        layout: Some(&pipeline_layout),
        vertex: VertexState {
            module: &grid_shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(VertexBufferLayout {
                array_stride: size_of::<Vertex>() as BufferAddress,
                step_mode: VertexStepMode::Vertex,
                attributes: &vertex_attr_array![0 => Float32x2, 1 => Float32x2],
            })],
        },
        fragment: Some(FragmentState {
            module: &grid_shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu_render_state.target_format.into())],
        }),
        primitive: PrimitiveState::default(),
        depth_stencil: None,
        multisample: MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });

    wgpu_render_state
        .renderer
        .write()
        .callback_resources
        .insert(ShaderResources {
            pipeline,
            bind_group,
            vertex_buffer,
            index_buffer,
            uniform_buffer,
            textures,
        });

    Some(())
}

struct GridCallback {
    uniforms: Uniforms,
}

impl CallbackTrait for GridCallback {
    fn prepare(
        &self,
        _device: &Device,
        queue: &Queue,
        _screen_descriptor: &ScreenDescriptor,
        _egui_encoder: &mut CommandEncoder,
        callback_resources: &mut CallbackResources,
    ) -> Vec<CommandBuffer> {
        let resources: &ShaderResources = callback_resources.get::<ShaderResources>().unwrap();

        queue.write_buffer(
            &resources.uniform_buffer,
            0,
            bytemuck::bytes_of(&self.uniforms),
        );

        Vec::new()
    }

    fn paint(
        &self,
        info: PaintCallbackInfo,
        render_pass: &mut RenderPass<'static>,
        callback_resources: &CallbackResources,
    ) {
        let resources: &ShaderResources = callback_resources.get::<ShaderResources>().unwrap();

        render_pass.set_pipeline(&resources.pipeline);
        render_pass.set_bind_group(0, &resources.bind_group, &[]);
        render_pass.set_vertex_buffer(0, resources.vertex_buffer.slice(..));
        render_pass.set_index_buffer(resources.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        render_pass.draw_indexed(0..QUAD_INDICES.len() as u32, 0, 0..1);
    }
}

pub(crate) fn render_world(ui: &mut Ui) {
    let available_size = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(available_size, Sense::click_and_drag());

    ui.painter().add(egui_wgpu::Callback::new_paint_callback(
        rect,
        GridCallback {
            uniforms: Uniforms {
                grid_background_color: colors::DARKER.to_normalized_gamma_f32().into(),
                grid_line_color: colors::LIGHT.to_normalized_gamma_f32().into(),
                panel_size: Vec2::new(available_size.x, available_size.y),
                cell_size: 32,
                _padding: 0,
            },
        },
    ));
}
