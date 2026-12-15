struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>
}

struct Uniforms {
    grid_background_color: vec4<f32>,
    grid_line_color: vec4<f32>,
    panel_size: vec2<f32>,
    cell_size: u32,
    // --
    _padding: u32
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = vec4<f32>(in.position, 0.0, 1.0);
    out.uv = in.uv;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let panel_position: vec2<u32> = vec2<u32>(in.uv.xy * uniforms.panel_size);

    var color: vec4<f32> = uniforms.grid_background_color;
    if (panel_position.x % uniforms.cell_size == 0 || panel_position.y % uniforms.cell_size == 0) {
        color = uniforms.grid_line_color;
    }

    return color;
}