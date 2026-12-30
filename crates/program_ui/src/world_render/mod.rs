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
use log::info;
use program_core::asset_path;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::fs;
use std::path::PathBuf;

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

struct ShaderResources {
    pipeline: RenderPipeline,
    bind_group: BindGroup,
    vertex_buffer: Buffer,
    index_buffer: Buffer,
    uniform_buffer: Buffer,
    textures: HashMap<TilesetImage, Texture>,
}

#[derive(Debug, Hash, Eq, PartialEq)]
struct TilesetImage {
    /// Where the image is on disk
    path: PathBuf,
    /// Which part of the image it is if it was split due to size constraints
    part: u32,
}

impl Display for TilesetImage {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(format!("{}#{}", self.path.display(), self.part).as_str())
    }
}

fn init_textures(
    wgpu_render_state: &RenderState,
    ui_state: &UiState,
) -> HashMap<TilesetImage, Texture> {
    let cdda_path = match &ui_state.cdda_path {
        Some(p) => p,
        None => return HashMap::new(),
    };

    info!("Uploading tilesheet textures to the GPU");

    let limits = wgpu_render_state.device.limits();

    let mut images: HashMap<TilesetImage, DynamicImage> = HashMap::new();

    // if let Some(paths) = ui_state.loaded_tileset.get_texture_paths(cdda_path) {
    //     for path in paths {
    //         let bytes = fs::read(&path).unwrap();
    //         let img = image::load_from_memory(bytes.as_slice()).unwrap();
    //         let (w, h) = img.dimensions();
    //
    //         let max_size = limits.max_texture_dimension_2d;
    //
    //         // We need to check if the width or height is bigger than the allowed dimensions,
    //         // and if it is, we need to split the image
    //         if w > max_size && h > max_size {
    //             info!(
    //                 "Tilesheet image (at {}) width and height too big and exceeds device limits (w: {} > {}, h: {} > {}); Dividing image into parts",
    //                 path.display(),
    //                 w,
    //                 max_size,
    //                 h,
    //                 max_size
    //             );
    //
    //             // Both w and h exceed the dimensions
    //             let parts_w = w.div_ceil(max_size);
    //             let parts_h = h.div_ceil(max_size);
    //
    //             for part_h in 0..parts_h {
    //                 for part_w in 0..parts_w {
    //                     let cropped_image =
    //                         img.crop_imm(part_w * max_size, part_h * max_size, max_size, max_size);
    //                     images.insert(
    //                         TilesetImage {
    //                             path: path.clone(),
    //                             part: part_h * parts_w + part_w,
    //                         },
    //                         cropped_image,
    //                     );
    //                 }
    //             }
    //         } else if w > max_size {
    //             info!(
    //                 "Tilesheet image (at {}) width too big and exceeds device limits ({} > {}); Dividing image into parts",
    //                 path.display(),
    //                 w,
    //                 max_size
    //             );
    //
    //             // Only w is too big
    //             let parts = w.div_ceil(max_size);
    //
    //             for part in 0..parts {
    //                 let cropped_image = img.crop_imm(part * max_size, 0, max_size, h);
    //                 images.insert(
    //                     TilesetImage {
    //                         path: path.clone(),
    //                         part,
    //                     },
    //                     cropped_image,
    //                 );
    //             }
    //         } else if h > max_size {
    //             info!(
    //                 "Tilesheet image (at {}) height too big and exceeds device limits ({} > {}); Dividing image into parts",
    //                 path.display(),
    //                 h,
    //                 max_size
    //             );
    //
    //             // Only h is too big
    //             let parts = h.div_ceil(max_size);
    //
    //             for part in 0..parts {
    //                 let cropped_image = img.crop_imm(0, part * max_size, w, max_size);
    //                 images.insert(
    //                     TilesetImage {
    //                         path: path.clone(),
    //                         part,
    //                     },
    //                     cropped_image,
    //                 );
    //             }
    //         } else {
    //             images.insert(
    //                 TilesetImage {
    //                     path: path.clone(),
    //                     part: 0,
    //                 },
    //                 img,
    //             );
    //         }
    //     }
    // }
    //
    let mut textures: HashMap<TilesetImage, Texture> = HashMap::new();
    //
    // for (label, image) in images {
    //     info!("Uploading image {} to GPU Memory", label);
    //
    //     let (w, h) = image.dimensions();
    //
    //     let extent = wgpu::Extent3d {
    //         width: w,
    //         height: h,
    //         depth_or_array_layers: 1,
    //     };
    //     let tex = wgpu_render_state
    //         .device
    //         .create_texture(&wgpu::TextureDescriptor {
    //             label: Some(label.to_string().as_str()),
    //             size: extent,
    //             mip_level_count: 1,
    //             sample_count: 1,
    //             dimension: TextureDimension::D2,
    //             format: TextureFormat::Rgba8UnormSrgb,
    //             usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    //             view_formats: &[TextureFormat::Rgba8UnormSrgb],
    //         });
    //
    //     wgpu_render_state.queue.write_texture(
    //         tex.as_image_copy(),
    //         &image.to_rgba8(),
    //         wgpu::TexelCopyBufferLayout {
    //             offset: 0,
    //             bytes_per_row: Some(4 * w),
    //             rows_per_image: Some(h),
    //         },
    //         extent,
    //     );
    //
    //     textures.insert(label, tex);
    // }

    textures
}

pub(crate) fn init_shader(cc: &CreationContext, ui_state: &UiState) -> Option<()> {
    let wgpu_render_state = cc.wgpu_render_state.as_ref()?;
    let device = &wgpu_render_state.device;

    let textures = init_textures(&wgpu_render_state, ui_state);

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
