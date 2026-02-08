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

// {{COMMON}} //
// {{PROJECTIONS}} //
// const PI: f32 = 3.14159265359; // Already in COMMON

struct VertexInput {
    @location(0) position: vec2<f32>, // Lat, Lon
    @location(1) p2: vec2<f32>,       // Neighbor 1 Lat, Lon
    @location(2) p3: vec2<f32>,       // Neighbor 2 Lat, Lon
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    
    let lon = input.position.x;
    let lat = input.position.y;
    
    // Check neighbors for wrapping culling
    var r1 = get_rotated_point(lat, lon);
    var r2 = get_rotated_point(input.p2.y, input.p2.x);
    var r3 = get_rotated_point(input.p3.y, input.p3.x);
    
    // Auto-stitch seam (Zipper Fix):
    // Instead of culling, we shift vertices that wrap around to be on the same side.
    // This fills the gap with a stretched triangle (better than a hole).
    
    let PI = 3.14159265359;
    let threshold = 3.0; // Slightly less than PI to detect wrap

    // Use neighbor coherence to decide if we (r1) are the outlier.
    let d12 = r2.lambda - r1.lambda;
    let d13 = r3.lambda - r1.lambda;
    
    // If both neighbors are far in the SAME direction, I (r1) am the outlier.
    // Shift myself to join them.

    // EXCEPTION: Cylindrical and Full-Rect Projections
    // We check the flags uniform passed from Rust (Bit 0 = Cylindrical)
    let p = uniforms.proj_c;
    let is_cylindrical = (uniforms.flags > 0.5); // Check if bit 0 (value 1.0) is set

    // For Cylindrical/Full-Rect Projections:
    // We WANT the zipper to close the seam, but we DON'T want it to "stick out" past PI.
    // So we apply zipper, then CLAMP lambda to [-PI, PI].
    
    // Also skip if near pole to avoid singularity artifacts.
    // However, for Cylindrical, we clamp Y anyway, so we can go higher.
    // Mercator goes to ~1.57. Let's allow zipper up to 1.6 to cover it.
    if (abs(r1.phi) < 1.6) {
         if (d12 > threshold && d13 > threshold) {
            // Neighbors are East (+PI). I am West (-PI). Shift East.
            r1.lambda += 2.0 * PI;
        } else if (d12 < -threshold && d13 < -threshold) {
            // Neighbors are West (-PI). I am East (+PI). Shift West.
            r1.lambda -= 2.0 * PI;
        }
    }

    if (is_cylindrical) {
        // Clamp to edge to prevent "sticking out", creating a solid quad feel
        r1.lambda = clamp(r1.lambda, -PI, PI);
    }

    // 1. Project vertex using the (potentially adjusted) r1
    let projected = project_r(r1);
    
    // 2. Cull back-faces (Orthographic)
    if (projected.z > 1.0) {
        output.position = vec4<f32>(0.0, 0.0, 2.0, 1.0); // Clip
        return output;
    }
    
    // 3. Screen Transform
    let aspect = uniforms.resolution.x / uniforms.resolution.y;
    let scale = uniforms.scale / uniforms.resolution.y;
    
    let screen_x = projected.x * scale * 2.0 / aspect;
    let screen_y = projected.y * scale * 2.0;
    
    // Normalize Z to [0.001, 0.999] for Safe Depth Buffer
    let z_depth = (1.0 - projected.z) * 0.5 * 0.998 + 0.001;
    
    output.position = vec4<f32>(screen_x, screen_y, z_depth, 1.0);
    
    // 4. Calculate Normal (Sphere Normal)
    let p_sphere = latlon_to_xyz(lat, lon, 1.0);
    // Rotate normal by globe rotation
    let rotated_normal = (uniforms.rotation_matrix * vec4<f32>(p_sphere, 0.0)).xyz;
    output.normal = normalize(rotated_normal);
    
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // Current "Flatness"
    let start_type = mix(uniforms.proj_a, uniforms.proj_b, uniforms.blend_ab);
    let current_type = mix(start_type, uniforms.proj_c, uniforms.blend_abc);
    let flatness = saturate(current_type); 

    // 1. Normal Handling
    // Globe: Spherical Normal (input.normal)
    // Flat: Flat Normal (0, 0, 1)
    // Interpolate
    let flat_normal = vec3<f32>(0.0, 0.0, 1.0);
    // Note: input.normal is world-space. Light direction is also world/view space.
    // For flat map, we want normal facing Z (camera).
    let normal = normalize(mix(input.normal, flat_normal, flatness));

    // 2. Lighting
    let light_dir = normalize(vec3<f32>(-0.5, 0.5, 1.0));
    let view_dir = vec3<f32>(0.0, 0.0, 1.0);

    let diffuse = max(dot(normal, light_dir), 0.0);
    
    // Fresnel attenuation for flat maps
    let fresnel_strength = mix(1.0, 0.2, flatness);
    let fresnel = pow(1.0 - max(dot(normal, view_dir), 0.0), 3.0) * fresnel_strength;

    // 3. Color
    let color_deep = vec3<f32>(0.02, 0.04, 0.08);
    let color_lit = vec3<f32>(0.06, 0.10, 0.25);
    let color_atmos = vec3<f32>(0.1, 0.4, 0.8);

    var final_color = mix(color_deep, color_lit, diffuse * 0.8);
    final_color = mix(final_color, color_atmos, fresnel * 0.6);
    
    // Inner glow
    final_color = final_color + vec3<f32>(0.0, 0.0, 0.05);

    // Alpha 1.0 (Opaque mesh drawn on top of black clear-color)
    return vec4<f32>(final_color, 1.0);
}

// Wrapper to project using a RotatedPoint (replicates project() logic)
fn project_r(pt: RotatedPoint) -> vec3<f32> {
    if (uniforms.blend_abc > 0.0 || uniforms.blend_ab > 0.0) {
        return project_morph(pt);
    }
    return get_pos_by_type(uniforms.proj_c, pt);
}
