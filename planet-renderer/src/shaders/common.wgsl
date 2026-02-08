// Common WGSL Utilities
// Shared functions and constants for all shaders

const PI: f32 = 3.14159265359;

// Convert lat/lon (degrees) to 3D cartesian coordinates (Y-up, Z-front)
fn latlon_to_xyz(lat: f32, lon: f32, radius: f32) -> vec3<f32> {
    let lat_rad = lat * PI / 180.0;
    let lon_rad = lon * PI / 180.0;

    // Standard Spherical Mapping
    // Y is Up (North)
    // Z is Front (Greenwich at Lat 0, Lon 0)
    // X is Right (East)
    
    let y = radius * sin(lat_rad);
    let r_xz = radius * cos(lat_rad);
    
    let x = r_xz * sin(lon_rad);
    let z = r_xz * cos(lon_rad);

    return vec3<f32>(x, y, z);
}

struct RotatedPoint {
    p: vec3<f32>,
    phi: f32, // Latitude in radians
    lambda: f32, // Longitude in radians
};

fn get_rotated_point(lat_deg: f32, lon_deg: f32) -> RotatedPoint {
    let p_xyz = latlon_to_xyz(lat_deg, lon_deg, 1.0);
    let p = (uniforms.rotation_matrix * vec4<f32>(p_xyz, 1.0)).xyz;
    
    // Map rotated 3D point back to Lat/Lon
    let phi = asin(clamp(p.y, -1.0, 1.0));
    let lambda = atan2(p.x, p.z);
    
    return RotatedPoint(p, phi, lambda);
}

// Apply perspective tilt transformation
fn apply_perspective(x: f32, y: f32, z: f32, tilt: f32) -> vec3<f32> {
    if (tilt > 0.01) {
        let perspective_factor = 1.0 / (1.0 + tilt * y * 0.5);
        return vec3<f32>(x * perspective_factor, y * perspective_factor, z * perspective_factor);
    }
    return vec3<f32>(x, y, z);
}

// Rotation helpers
fn rotate_x(v: vec3<f32>, angle: f32) -> vec3<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec3<f32>(
        v.x,
        v.y * c - v.z * s,
        v.y * s + v.z * c
    );
}

fn rotate_y(v: vec3<f32>, angle: f32) -> vec3<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec3<f32>(
        v.x * c + v.z * s,
        v.y,
        -v.x * s + v.z * c
    );
}

// Modulo that handles negative values correctly
fn modulo(x: f32, y: f32) -> f32 {
    return x - y * floor(x/y);
}
