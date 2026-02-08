// Line Shader Template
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
    @location(1) other: vec2<f32>,    // Other end of segment
    @location(2) style: f32,         // 0: Grid, 1: Country, 2: Outline
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) style: f32,
    @location(1) v_z: f32, // Passed for fragment culling
};

// {{COMMON}}

// {{PROJECTIONS}}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.style = in.style;
    
    let lat = in.position.x;
    let lon = in.position.y;
    let other_lat = in.other.x;
    let other_lon = in.other.y;
    
    // Antimeridian culling: if the two endpoints span > 180 degrees, cull
    let lon_diff = abs(lon - other_lon);
    if (lon_diff > 180.0) {
        out.position = vec4<f32>(100.0, 100.0, 0.0, 1.0);
        return out;
    }
    
    // Use project function which handles morphing    // Use project function
    let projected = project(lat, lon);
    let other_projected = project(other_lat, other_lon);
    
    // Explicit Culling Signal: Projections return z > 1.0 to request culling (e.g. Equal Earth wrapping)
    if (projected.z > 1.0 || other_projected.z > 1.0) {
        out.position = vec4<f32>(100.0, 100.0, 0.0, 1.0);
        return out;
    }
    
    // We NO LONGER clip based on Orthographic BACKFACES (z < 0) here.
    // We let them pass through so the fragment shader can discard them per-pixel.
    
    // For Mercator/Equal Earth/flat maps: cull if projected x positions wrap around
    // If the distance between two points is huge (e.g. > 1.0 in projected space), 
    // it likely means we wrapped around the edge.
    // Culling based on Rotated Longitude (Seam Crossing)
    // This catches wrapping lines in ALL projections that map the sphere to a 2D plane (Bonne, Mercator, etc.)
    // By checking the 'lambda' from get_rotated_point, we detect if the line crosses the back-center seam.
    let pt = get_rotated_point(lat, lon);
    let other_pt = get_rotated_point(other_lat, other_lon);
    
    let rot_lon_diff = abs(pt.lambda - other_pt.lambda);
    if (rot_lon_diff > 3.14159) {
        out.position = vec4<f32>(100.0, 100.0, 0.0, 1.0);
        return out;
    }
    
    // Screen scaling
    let aspect = uniforms.resolution.x / uniforms.resolution.y;
    let scale = uniforms.scale / uniforms.resolution.y;
    
    // Convert to Clip Space (-1.0 to 1.0)
    // We want 'scale' to represent the radius in pixels vertical.
    // ClipY = (ProjectedY * Scale) / (ResolutionY / 2) = ProjectedY * (Scale/ResY) * 2 = ProjectedY * scale * 2
    // ClipX = (ProjectedX * Scale) / (ResolutionX / 2) = ProjectedX * (Scale/ResY/Aspect) * 2 = ProjectedX * scale * 2 / aspect
    
    let screen_x = projected.x * scale * 2.0 / aspect;
    let screen_y = projected.y * scale * 2.0;
    
    // Normalize Z to [0.001, 0.999] for Safe Depth Buffer
    // Front (z=1) -> 0.001 (Safe Near)
    let z_depth = (1.0 - projected.z) * 0.5 * 0.998 + 0.001;

    // Output position with proper depth
    out.position = vec4<f32>(screen_x, screen_y, z_depth, 1.0);
    
    out.v_z = projected.z; // Keep raw Z for other logic if needed, but not for culling
    
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // No manual culling needed! Z-buffer handles it.
    
    if (abs(in.style - 2.0) < 0.1) {
        // Outline: Crisp white
        return vec4<f32>(0.9, 0.9, 1.0, 1.0);
    } else if (abs(in.style - 1.0) < 0.1) {
        // Country boundaries: Steel blue
        return vec4<f32>(0.4, 0.5, 0.7, 1.0);
    } else {
        // Grid lines: Subtle grey-blue
        return vec4<f32>(0.2, 0.3, 0.4, 0.6);
    }
}
