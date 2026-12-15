use eframe::CreationContext;
use eframe::epaint::PaintCallbackInfo;
use eframe::wgpu::{
    BindGroup, BindGroupLayoutDescriptor, Buffer, FragmentState, PipelineLayoutDescriptor,
    RenderPass, RenderPipeline, RenderPipelineDescriptor, ShaderModuleDescriptor, ShaderSource,
    VertexState,
};
use egui::{PaintCallback, Sense, Ui};
use egui_wgpu::wgpu::{MultisampleState, PrimitiveState};
use egui_wgpu::{CallbackResources, CallbackTrait};
use program_core::asset_path;

struct ShaderResources {
    pipeline: RenderPipeline,
    // bind_group: BindGroup,
    // uniform_buffer: Buffer
}

pub(crate) fn init_shader(cc: &CreationContext) -> Option<()> {
    let wgpu_render_state = cc.wgpu_render_state.as_ref()?;
    let device = &wgpu_render_state.device;

    let grid_shader = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("grid"),
        source: ShaderSource::Wgsl(include_str!(asset_path!("shaders/grid.wgsl")).into()),
    });

    let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: Some("grid"),
        entries: &[],
    });

    let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some("grid"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        immediate_size: 0,
    });

    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("grid"),
        layout: None,
        vertex: VertexState {
            module: &grid_shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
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
        .insert(ShaderResources { pipeline });

    Some(())
}

struct GridCallback {}

impl CallbackTrait for GridCallback {
    fn paint(
        &self,
        info: PaintCallbackInfo,
        render_pass: &mut RenderPass<'static>,
        callback_resources: &CallbackResources,
    ) {
        let resources: &ShaderResources = callback_resources.get::<ShaderResources>().unwrap();

        render_pass.set_pipeline(&resources.pipeline);
        // render_pass.set_bind_group(0, &self.bind_group, &[]);
        render_pass.draw(0..3, 0..1);
    }
}

pub(crate) fn render_world(ui: &mut Ui) {
    let available_size = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(available_size, Sense::click_and_drag());

    ui.painter().add(egui_wgpu::Callback::new_paint_callback(
        rect,
        GridCallback {},
    ));
}
