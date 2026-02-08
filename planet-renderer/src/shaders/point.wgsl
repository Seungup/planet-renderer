// Point Shader Template
// This file is processed by build.rs to inject common utilities and projections

struct Uniforms {
    rotation_matrix: mat4x4<f32>,
    scale: f32,
    proj_a: f32,
    proj_b: f32,
    proj_c: f32,
    blend_ab: f32,
    blend_abc: f32,
    resolution: vec2<f32>,
    center: vec2<f32>,
    tilt: f32,
    flags: f32, // Bitmask: 1.0 = Cylindrical/Full-Rect
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

struct VertexInput {
    @location(0) position: vec2<f32>, // Lat, Lon
    @location(1) color: vec4<f32>,
    @builtin(instance_index) instance_index: u32,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) v_z: f32, // Passed for fragment culling
};

// {{COMMON}} //
// {{PROJECTIONS}} //

@vertex
fn vs_main(
    in: VertexInput, 
    @builtin(vertex_index) vertex_index: u32
) -> VertexOutput {
    var out: VertexOutput;
    out.color = in.color;

    // Generate quad vertices
    let quad_vertices = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
    );
    let vertex = quad_vertices[vertex_index];
    out.uv = vertex;

    let lat = in.position.x;
    let lon = in.position.y;
    
    // Use project function which handles morphing internally
    let projected = project(lat, lon);
    
    // Explicit Culling Signal
    if (projected.z > 1.0) {
        out.clip_position = vec4<f32>(100.0, 100.0, 0.0, 1.0);
        return out;
    }
    
    // We let points pass through for fragment culling (z < 0)
    
    // Screen scaling
    let aspect = uniforms.resolution.x / uniforms.resolution.y;
    let scale = uniforms.scale / uniforms.resolution.y;
    
    let screen_x = projected.x * uniforms.scale * 2.0 / aspect;
    let screen_y = projected.y * uniforms.scale * 2.0;

    // Normalize Z to [0.001, 0.999] for Safe Depth Buffer
    // Front (z=1) -> 0.001 (Safe Near)
    let z_depth = (1.0 - projected.z) * 0.5 * 0.998 + 0.001;

    // Apply offset in screen space (pixels -> normalized device coordinates)
    // We assume 800x600 logical size for simple scaling if needed, better to use uniforms resolution
    let ndc_offset = vertex * 2.0 / uniforms.resolution; // Assuming 'offset' refers to 'vertex'

    out.clip_position = vec4<f32>(screen_x + ndc_offset.x, screen_y + ndc_offset.y, z_depth, 1.0);
    out.color = in.color; // Assuming 'instance.color' refers to 'in.color'
    out.uv = vertex; // Assuming 'offset' refers to 'vertex'
    out.v_z = projected.z;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // No manual culling! Z-buffer handles it.
    
    // Circular point with anti-aliasing
    let dist = length(in.uv);
    if (dist > 1.0) { discard; }
    let alpha = 1.0 - smoothstep(0.8, 1.0, dist);
    
    return vec4<f32>(in.color.rgb, in.color.a * alpha);
}
