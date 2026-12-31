use crate::UiState;
use crate::world_render::ShaderResources;
use eframe::epaint::PaintCallbackInfo;
use eframe::wgpu;
use eframe::wgpu::util::{BufferInitDescriptor, DeviceExt};
use eframe::wgpu::{
    AddressMode, BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource, BindingType, Buffer,
    BufferAddress, BufferBindingType, ColorTargetState, CommandBuffer, CommandEncoder, Device,
    FilterMode, FragmentState, MultisampleState, PipelineLayoutDescriptor, PrimitiveState, Queue,
    RenderPass, RenderPipeline, RenderPipelineDescriptor, ShaderModuleDescriptor, ShaderSource,
    ShaderStages, Texture, TextureDimension, TextureFormat, VertexBufferLayout, VertexState,
    VertexStepMode, vertex_attr_array,
};
use egui::{Sense, Ui};
use egui_wgpu::{CallbackResources, CallbackTrait, RenderState, ScreenDescriptor};
use glam::Vec2;
use image::{DynamicImage, GenericImageView};
use log::{error, info};
use program_core::asset_path;
use program_core::tileset::sprites::Sprite;
use program_core::tileset::tilesheet::TilesheetTextureImage;
use program_core::toast::ToastMessage;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::io::Read;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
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

pub(crate) fn upload_textures_to_gpu(
    texture_images: Vec<TilesheetTextureImage>,
    wgpu_render_state: &RenderState,
) -> Result<HashMap<TilesetImage, Texture>, UploadTexturesError> {
    info!("Uploading tilesheet textures to the GPU");

    let limits = wgpu_render_state.device.limits();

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
                return Ok(vec![(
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

    let mut textures: HashMap<TilesetImage, Texture> = HashMap::new();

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

    Ok(textures)
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct InstanceData {
    position: Vec2,    // WORLD SPACE (pixels)
    sprite_uv: Vec2,   // UV SPACE (0..1 normalized)
    sprite_size: Vec2, // UV SPACE (0..1 normalized)
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct VertexData {
    position: Vec2,
    uv: Vec2,
}

#[repr(C, align(16))]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    cell_size: u32,
    _padding: f32,
    panel_size: Vec2,
}

const _: () = assert!(core::mem::offset_of!(Uniforms, panel_size) == 8);

const TILE_QUAD_VERTICES: &[VertexData] = &[
    VertexData {
        position: Vec2::ZERO,
        uv: Vec2::ZERO,
    }, // 0: Top-left
    VertexData {
        position: Vec2::new(0., 1.),
        uv: Vec2::new(0., 1.),
    }, // 1: Bottom-left
    VertexData {
        position: Vec2::new(1., 1.),
        uv: Vec2::new(1., 1.),
    }, // 2: Bottom-right
    VertexData {
        position: Vec2::new(1., 0.),
        uv: Vec2::new(1., 0.),
    }, // 3: Top-right
];

const TILE_QUAD_INDICES: &[u16] = &[
    0, 1, 2, // Triangle 1
    0, 2, 3, // Triangle 2
];

pub(crate) struct MapPipeline {
    pub textures: HashMap<TilesetImage, Texture>,
    pub pipeline: RenderPipeline,

    pub bind_groups: HashMap<TilesetImage, BindGroup>,
    pub instance_buffers: HashMap<TilesetImage, Buffer>,
    pub sampler: wgpu::Sampler,
    pub bind_group_layout: BindGroupLayout,

    pub vertex_buffer: Buffer,
    pub index_buffer: Buffer,
    pub uniform_buffer: Buffer,

    pub instance_data: HashMap<TilesetImage, Vec<InstanceData>>,
}

impl MapPipeline {
    pub(crate) fn new(device: &Device, target_format: ColorTargetState) -> MapPipeline {
        let map_shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("map shader"),
            source: ShaderSource::Wgsl(include_str!(asset_path!("shaders/map.wgsl")).into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("map bind group layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // The tilesheet texture
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                // The tilesheet texture sampler
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("map pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("grid vertex buffer"),
            contents: bytemuck::cast_slice(TILE_QUAD_VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("grid index buffer"),
            contents: bytemuck::cast_slice(TILE_QUAD_INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });

        let uniform_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("map uniform buffer"),
            contents: &[0; size_of::<Uniforms>()],
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("map tilesheet sampler"),
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Nearest,
            min_filter: FilterMode::Nearest,
            ..Default::default()
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("map pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &map_shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[
                    Some(VertexBufferLayout {
                        array_stride: size_of::<VertexData>() as BufferAddress,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &vertex_attr_array![0 => Float32x2, 1 => Float32x2],
                    }),
                    Some(VertexBufferLayout {
                        array_stride: size_of::<InstanceData>() as BufferAddress,
                        step_mode: VertexStepMode::Instance,
                        attributes: &vertex_attr_array![2 => Float32x2, 3 => Float32x2, 4 => Float32x2],
                    }),
                ],
            },
            fragment: Some(FragmentState {
                module: &map_shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(target_format)],
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        MapPipeline {
            textures: Default::default(),
            sampler,
            bind_group_layout,
            pipeline,
            bind_groups: Default::default(),
            vertex_buffer,
            index_buffer,
            uniform_buffer,
            instance_buffers: Default::default(),
            instance_data: Default::default(),
        }
    }

    pub(crate) fn set_textures(
        &mut self,
        device: &Device,
        textures: HashMap<TilesetImage, Texture>,
    ) {
        let (bind_groups, instance_buffers, instance_data) =
            self.create_data_from_textures(device, &textures);

        self.bind_groups = bind_groups;
        self.instance_buffers = instance_buffers;
        self.instance_data = instance_data;
        self.textures = textures;
    }

    fn create_data_from_textures(
        &self,
        device: &Device,
        textures: &HashMap<TilesetImage, Texture>,
    ) -> (
        HashMap<TilesetImage, BindGroup>,
        HashMap<TilesetImage, Buffer>,
        HashMap<TilesetImage, Vec<InstanceData>>,
    ) {
        let mut bind_groups = HashMap::new();
        let mut instance_buffers = HashMap::new();
        let mut instance_data = HashMap::new();

        for (tileset_image, texture) in textures.iter() {
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

            let bind_group = device.create_bind_group(&BindGroupDescriptor {
                label: Some(format!("{} map bind group", tileset_image).as_str()),
                layout: &self.bind_group_layout,
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: self.uniform_buffer.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 1,
                        resource: BindingResource::TextureView(&view),
                    },
                    BindGroupEntry {
                        binding: 2,
                        resource: BindingResource::Sampler(&self.sampler),
                    },
                ],
            });

            let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(format!("{} map buffer descriptor", tileset_image).as_str()),
                size: (10000 * size_of::<InstanceData>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });

            bind_groups.insert(tileset_image.clone(), bind_group);
            instance_buffers.insert(tileset_image.clone(), instance_buffer);
            instance_data.insert(tileset_image.clone(), vec![
                InstanceData {
                    position: Vec2::ZERO,
                    sprite_uv: Vec2::new(10. / 160., 0.0),
                    sprite_size: Vec2::new(10. / 160., 10. / 2560.),
                }
            ]);
        }

        (bind_groups, instance_buffers, instance_data)
    }
}

struct MapCallback {
    uniforms: Uniforms,
}

impl CallbackTrait for MapCallback {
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
            &resources.map_pipeline.uniform_buffer,
            0,
            bytemuck::bytes_of(&self.uniforms),
        );

        // TODO: Only update this when we change the instance data
        for (tileset_image, instance_data) in resources.map_pipeline.instance_data.iter() {
            queue.write_buffer(
                &resources.map_pipeline.instance_buffers[tileset_image],
                0,
                bytemuck::cast_slice(instance_data),
            );
        }

        Vec::new()
    }

    fn paint(
        &self,
        info: PaintCallbackInfo,
        render_pass: &mut RenderPass<'static>,
        callback_resources: &CallbackResources,
    ) {
        let resources: &ShaderResources = callback_resources.get::<ShaderResources>().unwrap();

        render_pass.set_pipeline(&resources.map_pipeline.pipeline);
        render_pass.set_vertex_buffer(0, resources.map_pipeline.vertex_buffer.slice(..));
        render_pass.set_index_buffer(
            resources.map_pipeline.index_buffer.slice(..),
            wgpu::IndexFormat::Uint16,
        );

        for (tileset_image, _) in resources.map_pipeline.textures.iter() {
            let bind_group = &resources.map_pipeline.bind_groups[tileset_image];
            let instance_buffer = &resources.map_pipeline.instance_buffers[tileset_image];
            let instance_data = &resources.map_pipeline.instance_data[tileset_image];

            render_pass.set_bind_group(0, bind_group, &[]);
            render_pass.set_vertex_buffer(1, instance_buffer.slice(..));
            render_pass.draw_indexed(
                0..TILE_QUAD_INDICES.len() as u32,
                0,
                0..instance_data.len() as u32,
            );
        }
    }
}

pub(crate) fn render(ui: &mut Ui) {
    let available_size = ui.available_size();
    let (rect, _) = ui.allocate_exact_size(available_size, Sense::click_and_drag());

    ui.painter().add(egui_wgpu::Callback::new_paint_callback(
        rect,
        MapCallback {
            uniforms: Uniforms {
                cell_size: 32,
                panel_size: Vec2::new(available_size.x, available_size.y),
                _padding: 0.,
            },
        },
    ));
}
