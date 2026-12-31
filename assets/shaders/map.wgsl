struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
}

struct InstanceInput {
    @location(2) tile_pos: vec2<f32>,      // world position in pixels
    @location(3) sprite_uv: vec2<f32>,     // offset into tilesheet (UV)
    @location(4) sprite_size: vec2<f32>,   // size of sprite in tilesheet (UV)}
}

struct Uniforms {
    cell_size: u32,
    panel_size: vec2<f32>,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@group(0) @binding(1)
var tilesheet: texture_2d<f32>;

@group(0) @binding(2)
var tilesheet_sampler: sampler;

@vertex
fn vs_main(vertex: VertexInput, instance: InstanceInput) -> VertexOutput {
    var out: VertexOutput;

    let world_pos = instance.tile_pos + vertex.position * f32(uniforms.cell_size);
    let clip_x = (world_pos.x / uniforms.panel_size.x) * 2. - 1.;
    let clip_y = 1. - (world_pos.y / uniforms.panel_size.y) * 2.;

    out.clip_position = vec4<f32>(clip_x, clip_y, 0.0, 1.0);

    //       (0.1, 0)           + (0-1, 0-1)
    out.uv = instance.sprite_uv + vertex.uv * instance.sprite_size;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(tilesheet, tilesheet_sampler, in.uv);
}